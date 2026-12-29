//! Ungoogled Chromium install layout: stage a verified archive, swap it in on
//! the next launch, and roll back if the new browser binary does not start.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use zip::ZipArchive;

use crate::checksum::verify_file;
use crate::util::write_json;

const MAX_UNCOMPRESSED: u64 = 1_200_000_000;
const MAX_ENTRIES: usize = 8_000;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    #[default]
    Idle,
    Applying,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PendingEngine {
    pub version: String,
    pub sha256: String,
    pub staged_dirname: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct EngineState {
    #[serde(default)]
    pub current_version: Option<String>,
    #[serde(default)]
    pub previous_version: Option<String>,
    #[serde(default)]
    pub pending: Option<PendingEngine>,
    #[serde(default)]
    pub phase: Phase,
    #[serde(default)]
    pub last_failure: Option<String>,
    #[serde(default)]
    pub last_good_version: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ApplyOutcome {
    NoPending,
    Busy,
    Applied {
        version: String,
    },
    RolledBack {
        failed_version: String,
        restored: Option<String>,
    },
    Failed {
        detail: String,
    },
}

pub fn state_path(engine_root: &Path) -> PathBuf {
    engine_root.join("state.json")
}

pub struct EngineGuard {
    path: PathBuf,
}

impl Drop for EngineGuard {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.path);
    }
}

/// Serialize engine download, extract, and swap so two launcher threads cannot
/// write the same archive or staging directory.
pub fn lock_engine(engine_root: &Path) -> Result<EngineGuard, String> {
    fs::create_dir_all(engine_root).map_err(|err| err.to_string())?;
    let path = engine_root.join("engine.lock");
    let started = Instant::now();
    loop {
        match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(mut file) => {
                writeln!(file, "{}", std::process::id()).map_err(|err| err.to_string())?;
                file.sync_all().map_err(|err| err.to_string())?;
                return Ok(EngineGuard { path });
            }
            Err(err) if err.kind() == io::ErrorKind::AlreadyExists => {
                if lock_is_stale(&path) {
                    let _ = fs::remove_file(&path);
                    continue;
                }
                if started.elapsed() > Duration::from_secs(900) {
                    return Err("timed out waiting for the engine update lock".into());
                }
                thread::sleep(Duration::from_millis(40));
            }
            Err(err) => return Err(err.to_string()),
        }
    }
}

fn lock_is_stale(path: &Path) -> bool {
    // The holder creates the file before the PID is written. An empty or
    // unreadable lock is still live until it sits unchanged for a few seconds.
    for _ in 0..8 {
        match fs::read_to_string(path) {
            Ok(text) => {
                if let Ok(pid) = text.trim().parse::<u32>() {
                    return !pid_is_running(pid);
                }
            }
            Err(_) => return false,
        }
        thread::sleep(Duration::from_millis(15));
    }
    lock_age(path).map(|age| age > Duration::from_secs(5)).unwrap_or(false)
}

fn lock_age(path: &Path) -> Option<Duration> {
    let modified = fs::metadata(path).ok()?.modified().ok()?;
    SystemTime::now().duration_since(modified).ok()
}

fn pid_is_running(pid: u32) -> bool {
    #[cfg(target_os = "linux")]
    {
        Path::new(&format!("/proc/{pid}")).exists()
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = pid;
        true
    }
}

pub fn load_state(engine_root: &Path) -> Result<EngineState, String> {
    let path = state_path(engine_root);
    if !path.exists() {
        return Ok(EngineState::default());
    }
    let text = fs::read_to_string(&path).map_err(|err| err.to_string())?;
    serde_json::from_str(&text).map_err(|err| format!("engine state is not valid JSON: {err}"))
}

pub fn save_state(engine_root: &Path, state: &EngineState) -> Result<(), String> {
    fs::create_dir_all(engine_root).map_err(|err| err.to_string())?;
    write_json(&state_path(engine_root), state)
}

pub fn safe_version_dir(version: &str) -> Result<String, String> {
    if version.is_empty()
        || version.len() > 80
        || version.contains('/')
        || version.contains('\\')
        || version.contains("..")
        || !version
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' || ch == '_')
    {
        return Err(format!("unsafe engine version {version}"));
    }
    Ok(version.to_string())
}

pub fn find_chrome(root: &Path) -> Option<PathBuf> {
    fn walk(dir: &Path, depth: u32, found: &mut Option<(u32, PathBuf)>) {
        if depth > 5 {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
            if path.is_file() && (name == "chrome.exe" || name == "chrome") {
                let better = found
                    .as_ref()
                    .map(|(existing, _)| depth < *existing)
                    .unwrap_or(true);
                if better {
                    *found = Some((depth, path));
                }
            } else if path.is_dir() {
                walk(&path, depth + 1, found);
            }
        }
    }
    let mut found = None;
    walk(root, 0, &mut found);
    found.map(|(_, path)| path)
}

pub fn chromium_label(version: Option<&str>) -> String {
    match version.map(str::trim).filter(|value| !value.is_empty()) {
        Some(version) => {
            let core = version.split('-').next().unwrap_or(version);
            format!("Chromium {core}")
        }
        None => "Chromium not installed yet".into(),
    }
}

pub fn current_chrome(engine_root: &Path) -> Option<PathBuf> {
    find_chrome(&engine_root.join("current"))
}

pub fn extract_zip(zip_path: &Path, dest: &Path) -> Result<(), String> {
    let file = File::open(zip_path).map_err(|err| err.to_string())?;
    let mut archive = ZipArchive::new(file).map_err(|err| format!("could not read zip: {err}"))?;
    if archive.len() > MAX_ENTRIES {
        return Err("zip has too many files".into());
    }
    fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    let mut total = 0u64;
    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| format!("zip entry {index}: {err}"))?;
        let Some(relative) = entry.enclosed_name().map(|path| path.to_path_buf()) else {
            return Err(format!(
                "zip entry {} is not a safe relative path",
                entry.name()
            ));
        };
        total = total.saturating_add(entry.size());
        if total > MAX_UNCOMPRESSED {
            return Err("zip expands past the size limit".into());
        }
        let out = dest.join(&relative);
        if entry.is_dir() || entry.name().ends_with('/') {
            fs::create_dir_all(&out).map_err(|err| err.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        let mut outfile = File::create(&out).map_err(|err| err.to_string())?;
        io::copy(&mut entry, &mut outfile).map_err(|err| err.to_string())?;
        mark_executable(&out);
    }
    Ok(())
}

fn mark_executable(path: &Path) {
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let name = path
            .file_name()
            .map(|name| name.to_string_lossy().to_ascii_lowercase())
            .unwrap_or_default();
        if name == "chrome.exe"
            || name == "chrome"
            || name == "chrome-sandbox"
            || name == "chrome_crashpad_handler"
            || name.ends_with(".so")
        {
            let mode = if name == "chrome-sandbox" { 0o4755 } else { 0o755 };
            let _ = fs::set_permissions(path, fs::Permissions::from_mode(mode));
        }
    }
    #[cfg(not(unix))]
    {
        let _ = path;
    }
}

pub fn extract_archive(archive_path: &Path, dest: &Path) -> Result<(), String> {
    let name = archive_path
        .file_name()
        .and_then(|name| name.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if name.ends_with(".zip") {
        extract_zip(archive_path, dest)
    } else if name.ends_with(".tar.xz") || name.ends_with(".txz") {
        extract_tar(archive_path, dest, "-xJf")
    } else if name.ends_with(".tar.gz") || name.ends_with(".tgz") {
        extract_tar(archive_path, dest, "-xzf")
    } else {
        Err(format!("unsupported engine archive {}", archive_path.display()))
    }
}

fn extract_tar(archive_path: &Path, dest: &Path, flag: &str) -> Result<(), String> {
    let listing = std::process::Command::new("tar")
        .args(["-tf", &archive_path.display().to_string()])
        .output()
        .map_err(|err| format!("tar is required to unpack the Linux engine ({err})"))?;
    if !listing.status.success() {
        return Err(format!(
            "could not list archive: {}",
            String::from_utf8_lossy(&listing.stderr).trim()
        ));
    }
    let mut entries = 0usize;
    for line in String::from_utf8_lossy(&listing.stdout).lines() {
        entries += 1;
        if entries > MAX_ENTRIES {
            return Err("archive has too many files".into());
        }
        if !tar_name_is_safe(line) {
            return Err(format!("archive entry {line} is not a safe relative path"));
        }
    }
    fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    let status = std::process::Command::new("tar")
        .args([
            "--no-same-owner",
            flag,
            &archive_path.display().to_string(),
            "-C",
            &dest.display().to_string(),
        ])
        .status()
        .map_err(|err| format!("could not run tar: {err}"))?;
    if !status.success() {
        return Err("tar extract failed".into());
    }
    mark_tree_executables(dest);
    Ok(())
}

fn tar_name_is_safe(name: &str) -> bool {
    let name = name.trim().trim_end_matches('/');
    if name.is_empty() {
        return true;
    }
    if name.starts_with('/') || name.starts_with('\\') {
        return false;
    }
    !name.split(['/', '\\']).any(|part| part == "..")
}

fn mark_tree_executables(root: &Path) {
    fn walk(dir: &Path, depth: u32) {
        if depth > 6 {
            return;
        }
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, depth + 1);
            } else {
                mark_executable(&path);
            }
        }
    }
    walk(root, 0);
}

pub fn stage_zip(
    engine_root: &Path,
    version: &str,
    sha256: &str,
    zip_path: &Path,
) -> Result<(), String> {
    stage_archive(engine_root, version, sha256, zip_path)
}

pub fn stage_archive(
    engine_root: &Path,
    version: &str,
    sha256: &str,
    archive_path: &Path,
) -> Result<(), String> {
    let version = safe_version_dir(version)?;
    verify_file(archive_path, sha256)?;
    fs::create_dir_all(engine_root.join("staging")).map_err(|err| err.to_string())?;
    let partial = engine_root
        .join("staging")
        .join(format!("{version}.partial"));
    if partial.exists() {
        fs::remove_dir_all(&partial).map_err(|err| err.to_string())?;
    }
    if let Err(err) = extract_archive(archive_path, &partial) {
        let _ = fs::remove_dir_all(&partial);
        return Err(err);
    }
    if let Some(chrome) = find_chrome(&partial) {
        let _ = crate::peicon::patch_exe_icon(&chrome, &crate::icon::build_ico());
    } else {
        let _ = fs::remove_dir_all(&partial);
        return Err("archive does not contain the Chromium browser binary".into());
    }
    let final_dir = engine_root.join("staging").join(&version);
    if final_dir.exists() {
        fs::remove_dir_all(&final_dir).map_err(|err| err.to_string())?;
    }
    fs::rename(&partial, &final_dir).map_err(|err| err.to_string())?;
    let mut state = load_state(engine_root)?;
    state.pending = Some(PendingEngine {
        version: version.clone(),
        sha256: sha256.to_ascii_lowercase(),
        staged_dirname: version,
    });
    if state.phase != Phase::Applying {
        state.phase = Phase::Idle;
    }
    save_state(engine_root, &state)
}

/// Apply a staged engine when the browser is not running.
/// `probe` receives the `chrome.exe` path and fails if that build should not stay installed.
pub fn apply_pending(
    engine_root: &Path,
    in_use: bool,
    probe: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<ApplyOutcome, String> {
    let state = load_state(engine_root)?;
    if in_use && (state.pending.is_some() || state.phase == Phase::Applying) {
        return Ok(ApplyOutcome::Busy);
    }
    if state.phase == Phase::Applying {
        recover_engine(engine_root, probe)?;
    }
    let mut state = load_state(engine_root)?;
    if let (Some(current), Some(pending)) = (&state.current_version, &state.pending) {
        let installed = current_chrome(engine_root).is_some();
        if installed && !crate::version::is_newer(&pending.version, current) {
            state.pending = None;
            save_state(engine_root, &state)?;
            return Ok(ApplyOutcome::NoPending);
        }
    }
    let Some(pending) = state.pending.clone() else {
        return Ok(ApplyOutcome::NoPending);
    };
    let staging = engine_root.join("staging").join(&pending.staged_dirname);
    if find_chrome(&staging).is_none() {
        return Ok(ApplyOutcome::Failed {
            detail: "staged engine is missing the Chromium browser binary".into(),
        });
    }
    let mut applying = state.clone();
    applying.phase = Phase::Applying;
    save_state(engine_root, &applying)?;

    let previous_dir = engine_root.join("previous");
    if previous_dir.exists() {
        if let Err(err) = fs::remove_dir_all(&previous_dir) {
            let mut idle = load_state(engine_root)?;
            idle.phase = Phase::Idle;
            idle.last_failure = Some(err.to_string());
            save_state(engine_root, &idle)?;
            return Ok(ApplyOutcome::Failed {
                detail: format!("could not clear the previous engine: {err}"),
            });
        }
    }
    let current_dir = engine_root.join("current");
    let replaced_version = applying.current_version.clone();
    if current_dir.exists() {
        if let Err(err) = fs::rename(&current_dir, &previous_dir) {
            let mut idle = load_state(engine_root)?;
            idle.phase = Phase::Idle;
            idle.last_failure = Some(format!("engine files are in use: {err}"));
            save_state(engine_root, &idle)?;
            return Ok(ApplyOutcome::Busy);
        }
    }
    if let Err(err) = fs::rename(&staging, &current_dir) {
        if previous_dir.exists() {
            let _ = fs::rename(&previous_dir, &current_dir);
        }
        let mut idle = load_state(engine_root)?;
        idle.phase = Phase::Idle;
        idle.last_failure = Some(err.to_string());
        save_state(engine_root, &idle)?;
        return Ok(ApplyOutcome::Failed {
            detail: format!("could not move the staged engine into place: {err}"),
        });
    }
    let mut swapped = load_state(engine_root)?;
    swapped.previous_version = if previous_dir.exists() {
        replaced_version
    } else {
        None
    };
    swapped.current_version = Some(pending.version.clone());
    swapped.pending = None;
    swapped.phase = Phase::Applying;
    save_state(engine_root, &swapped)?;

    let chrome =
        find_chrome(&current_dir).ok_or_else(|| "the Chromium browser binary disappeared after swap".to_string())?;
    let _ = crate::peicon::repair_shrunk_resources(&chrome);
    match probe(&chrome) {
        Ok(()) => {
            let mut committed = load_state(engine_root)?;
            committed.phase = Phase::Idle;
            committed.last_failure = None;
            committed.last_good_version = committed.current_version.clone();
            save_state(engine_root, &committed)?;
            Ok(ApplyOutcome::Applied {
                version: pending.version,
            })
        }
        Err(err) => rollback(engine_root, &err),
    }
}

pub fn rollback(engine_root: &Path, reason: &str) -> Result<ApplyOutcome, String> {
    let state = load_state(engine_root)?;
    let failed_version = state
        .current_version
        .clone()
        .unwrap_or_else(|| "unknown".into());
    let current_dir = engine_root.join("current");
    let previous_dir = engine_root.join("previous");
    if current_dir.exists() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|duration| duration.as_secs())
            .unwrap_or(0);
        let failed_dir = engine_root
            .join("failed")
            .join(format!("{failed_version}-{stamp}"));
        if let Some(parent) = failed_dir.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        fs::rename(&current_dir, &failed_dir)
            .map_err(|err| format!("rollback could not move the failed engine aside: {err}"))?;
    }
    if previous_dir.exists() {
        fs::rename(&previous_dir, &current_dir)
            .map_err(|err| format!("rollback could not restore the previous engine: {err}"))?;
    }
    let mut restored = state;
    let restored_version = restored.previous_version.clone();
    restored.current_version = restored_version.clone();
    restored.previous_version = None;
    restored.pending = None;
    restored.phase = Phase::Idle;
    restored.last_failure = Some(reason.to_string());
    save_state(engine_root, &restored)?;
    Ok(ApplyOutcome::RolledBack {
        failed_version,
        restored: restored_version,
    })
}

pub fn recover_engine(
    engine_root: &Path,
    probe: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<Option<ApplyOutcome>, String> {
    let state = load_state(engine_root)?;
    if state.phase != Phase::Applying {
        return Ok(None);
    }
    let current_dir = engine_root.join("current");
    let previous_dir = engine_root.join("previous");
    if !current_dir.exists() {
        if previous_dir.exists() {
            fs::rename(&previous_dir, &current_dir).map_err(|err| err.to_string())?;
        }
        let mut idle = load_state(engine_root)?;
        idle.phase = Phase::Idle;
        idle.current_version = idle.previous_version.clone();
        idle.previous_version = None;
        idle.last_failure = Some("update interrupted; restored the previous engine".into());
        let failed_version = idle
            .pending
            .as_ref()
            .map(|pending| pending.version.clone())
            .unwrap_or_else(|| "unknown".into());
        let restored = idle.current_version.clone();
        save_state(engine_root, &idle)?;
        return Ok(Some(ApplyOutcome::RolledBack {
            failed_version,
            restored,
        }));
    }
    let chrome = find_chrome(&current_dir);
    if let Some(path) = chrome.as_ref() {
        let _ = crate::peicon::repair_shrunk_resources(path);
    }
    match chrome.as_ref().map(|path| probe(path)) {
        Some(Ok(())) => {
            let mut committed = load_state(engine_root)?;
            committed.phase = Phase::Idle;
            committed.pending = None;
            committed.last_good_version = committed.current_version.clone();
            committed.last_failure = None;
            let version = committed
                .current_version
                .clone()
                .unwrap_or_else(|| "unknown".into());
            save_state(engine_root, &committed)?;
            Ok(Some(ApplyOutcome::Applied { version }))
        }
        Some(Err(err)) => Ok(Some(rollback(engine_root, &err)?)),
        None => Ok(Some(rollback(
            engine_root,
            "the Chromium browser binary is missing after an interrupted update",
        )?)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use zip::write::FileOptions;
    use zip::CompressionMethod;
    use zip::ZipWriter;

    fn zip_with(path: &Path, entries: &[(&str, &[u8])]) {
        let file = File::create(path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = FileOptions::default().compression_method(CompressionMethod::Stored);
        for (name, bytes) in entries {
            writer.start_file(*name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.finish().unwrap();
    }

    #[test]
    fn stage_apply_rollback_and_crash_recovery() {
        let dir = crate::util::test_dir("engine");
        let zip_path = dir.join("engine.zip");
        zip_with(&zip_path, &[("build/chrome.exe", b"new-engine")]);
        let sha = crate::checksum::sha256_file(&zip_path).unwrap();
        stage_zip(&dir, "1.2.0", &sha, &zip_path).unwrap();
        assert!(load_state(&dir).unwrap().pending.is_some());
        assert!(!dir.join("current").exists());

        let bad = dir.join("bad.zip");
        zip_with(&bad, &[("chrome.exe", b"x")]);
        let bad_sha = crate::checksum::sha256_hex(b"nope");
        assert!(stage_zip(&dir, "9.9.9", &bad_sha, &bad).is_err());
        assert_eq!(load_state(&dir).unwrap().pending.unwrap().version, "1.2.0");

        fs::create_dir_all(dir.join("current")).unwrap();
        fs::write(dir.join("current").join("chrome.exe"), b"old-engine").unwrap();
        let mut state = load_state(&dir).unwrap();
        state.current_version = Some("1.0.0".into());
        save_state(&dir, &state).unwrap();

        let busy = apply_pending(&dir, true, &|_| Ok(())).unwrap();
        assert_eq!(busy, ApplyOutcome::Busy);
        assert_eq!(
            fs::read(dir.join("current").join("chrome.exe")).unwrap(),
            b"old-engine"
        );

        let applied = apply_pending(&dir, false, &|path| {
            assert!(path.ends_with("chrome.exe"));
            Ok(())
        })
        .unwrap();
        assert_eq!(
            applied,
            ApplyOutcome::Applied {
                version: "1.2.0".into()
            }
        );
        assert_eq!(
            fs::read(dir.join("current").join("build").join("chrome.exe")).unwrap(),
            b"new-engine"
        );
        assert_eq!(
            fs::read(dir.join("previous").join("chrome.exe")).unwrap(),
            b"old-engine"
        );
        assert!(load_state(&dir).unwrap().pending.is_none());
        assert_eq!(load_state(&dir).unwrap().phase, Phase::Idle);

        let zip2 = dir.join("engine2.zip");
        zip_with(&zip2, &[("chrome.exe", b"broken")]);
        let sha2 = crate::checksum::sha256_file(&zip2).unwrap();
        stage_zip(&dir, "1.3.0", &sha2, &zip2).unwrap();
        let rolled = apply_pending(&dir, false, &|_| Err("probe failed".into())).unwrap();
        match rolled {
            ApplyOutcome::RolledBack {
                failed_version,
                restored,
            } => {
                assert_eq!(failed_version, "1.3.0");
                assert_eq!(restored.as_deref(), Some("1.2.0"));
            }
            other => panic!("expected rollback, got {other:?}"),
        }
        assert_eq!(
            fs::read(dir.join("current").join("build").join("chrome.exe")).unwrap(),
            b"new-engine"
        );
        assert!(load_state(&dir)
            .unwrap()
            .last_failure
            .unwrap()
            .contains("probe"));
        assert_eq!(load_state(&dir).unwrap().phase, Phase::Idle);
    }

    #[test]
    fn interrupted_swap_restores_the_previous_engine_and_keeps_the_pending_update() {
        let dir = crate::util::test_dir("engine-crash");
        fs::create_dir_all(dir.join("previous")).unwrap();
        fs::write(dir.join("previous").join("chrome.exe"), b"old").unwrap();
        fs::create_dir_all(dir.join("staging").join("2.0.0")).unwrap();
        fs::write(dir.join("staging").join("2.0.0").join("chrome.exe"), b"new").unwrap();
        save_state(
            &dir,
            &EngineState {
                current_version: Some("2.0.0".into()),
                previous_version: Some("1.0.0".into()),
                pending: Some(PendingEngine {
                    version: "2.0.0".into(),
                    sha256: "ab".into(),
                    staged_dirname: "2.0.0".into(),
                }),
                phase: Phase::Applying,
                last_failure: None,
                last_good_version: Some("1.0.0".into()),
            },
        )
        .unwrap();
        let outcome = recover_engine(&dir, &|_| Ok(())).unwrap().unwrap();
        match outcome {
            ApplyOutcome::RolledBack { restored, .. } => {
                assert_eq!(restored.as_deref(), Some("1.0.0"));
            }
            other => panic!("unexpected {other:?}"),
        }
        assert_eq!(
            fs::read(dir.join("current").join("chrome.exe")).unwrap(),
            b"old"
        );
        assert!(load_state(&dir).unwrap().pending.is_some());
        assert_eq!(load_state(&dir).unwrap().phase, Phase::Idle);
    }

    #[test]
    fn an_older_staged_engine_does_not_replace_the_current_one() {
        let dir = crate::util::test_dir("engine-downgrade");
        fs::create_dir_all(dir.join("current")).unwrap();
        fs::write(dir.join("current").join("chrome.exe"), b"current").unwrap();
        fs::create_dir_all(dir.join("staging").join("1.0.0")).unwrap();
        fs::write(dir.join("staging").join("1.0.0").join("chrome.exe"), b"old").unwrap();
        save_state(
            &dir,
            &EngineState {
                current_version: Some("2.0.0".into()),
                pending: Some(PendingEngine {
                    version: "1.0.0".into(),
                    sha256: "ab".into(),
                    staged_dirname: "1.0.0".into(),
                }),
                ..EngineState::default()
            },
        )
        .unwrap();
        let outcome = apply_pending(&dir, false, &|_| Ok(())).unwrap();
        assert_eq!(outcome, ApplyOutcome::NoPending);
        assert_eq!(
            fs::read(dir.join("current").join("chrome.exe")).unwrap(),
            b"current"
        );
        assert!(load_state(&dir).unwrap().pending.is_none());
    }

    #[test]
    fn engine_lock_lets_only_one_holder_in_at_a_time() {
        let dir = crate::util::test_dir("engine-lock");
        let first = lock_engine(&dir).unwrap();
        let started = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let flag = std::sync::Arc::clone(&started);
        let waiter_dir = dir.clone();
        let waiter = std::thread::spawn(move || {
            flag.store(true, std::sync::atomic::Ordering::SeqCst);
            lock_engine(&waiter_dir)
        });
        while !started.load(std::sync::atomic::Ordering::SeqCst) {
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        std::thread::sleep(std::time::Duration::from_millis(80));
        assert!(dir.join("engine.lock").is_file());
        drop(first);
        let second = waiter.join().unwrap().unwrap();
        drop(second);
        assert!(!dir.join("engine.lock").exists());
    }

    #[test]
    fn zip_slip_is_rejected() {
        let dir = crate::util::test_dir("zip-slip");
        let zip_path = dir.join("slip.zip");
        zip_with(
            &zip_path,
            &[("../outside.txt", b"nope"), ("chrome.exe", b"ok")],
        );
        let dest = dir.join("out");
        let err = extract_zip(&zip_path, &dest).unwrap_err();
        assert!(err.contains("safe relative path"));
        assert!(!dir.join("outside.txt").exists());
    }

    #[cfg(unix)]
    #[test]
    fn linux_tar_xz_stages_chrome_and_rejects_a_bad_hash() {
        let dir = crate::util::test_dir("engine-linux");
        let payload = dir.join("payload");
        fs::create_dir_all(payload.join("ungoogled-chromium")).unwrap();
        fs::write(payload.join("ungoogled-chromium").join("chrome"), b"linux-engine").unwrap();
        let tar_path = dir.join("engine.tar.xz");
        let status = std::process::Command::new("tar")
            .args([
                "-cJf",
                tar_path.to_str().unwrap(),
                "-C",
                payload.to_str().unwrap(),
                "ungoogled-chromium",
            ])
            .status()
            .unwrap();
        assert!(status.success());
        let sha = crate::checksum::sha256_file(&tar_path).unwrap();
        stage_archive(&dir, "159.0.0-1", &sha, &tar_path).unwrap();
        assert!(load_state(&dir).unwrap().pending.is_some());
        let applied = apply_pending(&dir, false, &|path| {
            assert!(path.ends_with("chrome"));
            Ok(())
        })
        .unwrap();
        assert_eq!(
            applied,
            ApplyOutcome::Applied {
                version: "159.0.0-1".into()
            }
        );
        assert_eq!(
            fs::read(
                dir.join("current")
                    .join("ungoogled-chromium")
                    .join("chrome")
            )
            .unwrap(),
            b"linux-engine"
        );

        let bad = dir.join("bad.tar.xz");
        fs::copy(&tar_path, &bad).unwrap();
        let err = stage_archive(&dir, "159.0.1-1", &crate::checksum::sha256_hex(b"nope"), &bad)
            .unwrap_err();
        assert!(err.contains("SHA-256"));
    }

    #[cfg(unix)]
    #[test]
    fn tar_slip_is_rejected() {
        assert!(!tar_name_is_safe("../outside"));
        assert!(!tar_name_is_safe("/etc/passwd"));
        assert!(tar_name_is_safe("ungoogled-chromium/chrome"));
    }
}
