//! Engine staging and Blenheim Pro beta-channel update plumbing.
//! A newer engine is downloaded and verified, then left staged until the next
//! launch so an open browsing session is not interrupted.

use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::checksum::verify_file;
use crate::engine::{self, ApplyOutcome, EngineState};
use crate::fetch::Fetcher;
use crate::paths::Layout;
use crate::releases::{
    engine_release_api, parse_app_manifest, select_engine_asset, AppManifest,
};
use crate::settings::Settings;
use crate::util::write_json;
use crate::version::is_newer;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EngineCheck {
    UpToDate { version: String },
    Staged { version: String },
    Failed { detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppCheck {
    NotConfigured,
    UpToDate,
    Available {
        version: String,
        staged: bool,
        notes: String,
    },
    ChannelMismatch {
        manifest_channel: String,
    },
    Failed {
        detail: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateReport {
    pub engine: EngineCheck,
    pub app: AppCheck,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct AppUpdateState {
    pub current_version: String,
    pub channel: String,
    pub pending_version: Option<String>,
    pub pending_sha256: Option<String>,
    pub pending_file: Option<String>,
    pub notes: Option<String>,
    pub last_error: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RunningVersion {
    pub version: String,
    pub channel: String,
    pub previous_version: Option<String>,
}

pub fn record_app_version(
    path: &Path,
    version: &str,
    channel: &str,
) -> Result<RunningVersion, String> {
    let previous = if path.exists() {
        let text = fs::read_to_string(path).map_err(|err| err.to_string())?;
        serde_json::from_str::<RunningVersion>(&text)
            .ok()
            .filter(|recorded| recorded.version != version)
            .map(|recorded| recorded.version)
    } else {
        None
    };
    let recorded = RunningVersion {
        version: version.to_string(),
        channel: channel.to_string(),
        previous_version: previous,
    };
    write_json(path, &recorded)?;
    Ok(recorded)
}

pub fn check_for_updates(
    layout: &Layout,
    settings: &Settings,
    fetcher: &dyn Fetcher,
) -> UpdateReport {
    UpdateReport {
        engine: check_engine(layout, fetcher),
        app: check_app(layout, settings, fetcher),
    }
}

fn check_engine(layout: &Layout, fetcher: &dyn Fetcher) -> EngineCheck {
    let _guard = match engine::lock_engine(&layout.engine_root()) {
        Ok(guard) => guard,
        Err(err) => return EngineCheck::Failed { detail: err },
    };
    check_engine_locked(layout, fetcher)
}

fn check_engine_locked(layout: &Layout, fetcher: &dyn Fetcher) -> EngineCheck {
    let state = engine::load_state(&layout.engine_root()).unwrap_or_default();
    let release = match fetcher.get_text(engine_release_api()) {
        Ok(body) => body,
        Err(err) => return EngineCheck::Failed { detail: err },
    };
    let asset = match select_engine_asset(&release) {
        Ok(asset) => asset,
        Err(err) => return EngineCheck::Failed { detail: err },
    };
    let have_binary = engine::current_chrome(&layout.engine_root()).is_some();
    if let Some(current) = &state.current_version {
        if have_binary && !is_newer(&asset.version, current) {
            return EngineCheck::UpToDate {
                version: current.clone(),
            };
        }
    }
    if let Some(pending) = &state.pending {
        if pending.version == asset.version
            && engine::find_chrome(&layout.engine_root().join("staging").join(&pending.staged_dirname))
                .is_some()
        {
            return EngineCheck::Staged {
                version: pending.version.clone(),
            };
        }
    }
    match download_and_stage(layout, &asset.version, &asset.url, &asset.sha256, fetcher) {
        Ok(()) => EngineCheck::Staged {
            version: asset.version,
        },
        Err(err) => EngineCheck::Failed { detail: err },
    }
}

pub fn download_and_stage(
    layout: &Layout,
    version: &str,
    url: &str,
    sha256: &str,
    fetcher: &dyn Fetcher,
) -> Result<(), String> {
    let safe = engine::safe_version_dir(version)?;
    let dest = layout.updates_root().join(format!(
        "engine-{safe}-{}.{}",
        std::process::id(),
        archive_suffix(url)
    ));
    fetcher.get_to(url, &dest)?;
    if let Err(err) = verify_file(&dest, sha256) {
        let _ = fs::remove_file(&dest);
        return Err(err);
    }
    let staged = engine::stage_archive(&layout.engine_root(), &safe, sha256, &dest);
    let _ = fs::remove_file(&dest);
    staged
}

fn archive_suffix(url: &str) -> &'static str {
    let lower = url.to_ascii_lowercase();
    if lower.ends_with(".tar.xz") {
        "tar.xz"
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        "tar.gz"
    } else {
        "zip"
    }
}

fn check_app(layout: &Layout, settings: &Settings, fetcher: &dyn Fetcher) -> AppCheck {
    let url = settings.app_update_manifest_url.trim();
    if url.is_empty() {
        return check_github_app(settings.github_repo(), env!("CARGO_PKG_VERSION"), fetcher);
    }
    let body = match fetcher.get_text(url) {
        Ok(body) => body,
        Err(err) => return AppCheck::Failed { detail: err },
    };
    let manifest = match parse_app_manifest(&body) {
        Ok(manifest) => manifest,
        Err(err) => return AppCheck::Failed { detail: err },
    };
    if !manifest
        .channel
        .eq_ignore_ascii_case(&settings.update_channel)
    {
        return AppCheck::ChannelMismatch {
            manifest_channel: manifest.channel,
        };
    }
    if !is_newer(&manifest.version, env!("CARGO_PKG_VERSION")) {
        return AppCheck::UpToDate;
    }
    match stage_app_update(layout, &manifest, fetcher) {
        Ok(staged) => AppCheck::Available {
            version: manifest.version,
            staged,
            notes: manifest.notes,
        },
        Err(err) => AppCheck::Failed { detail: err },
    }
}

fn stage_app_update(
    layout: &Layout,
    manifest: &AppManifest,
    fetcher: &dyn Fetcher,
) -> Result<bool, String> {
    let Some(url) = &manifest.download_url else {
        let state = AppUpdateState {
            current_version: env!("CARGO_PKG_VERSION").into(),
            channel: manifest.channel.clone(),
            pending_version: Some(manifest.version.clone()),
            pending_sha256: None,
            pending_file: None,
            notes: Some(manifest.notes.clone()),
            last_error: None,
        };
        write_json(&layout.app_update_path(), &state)?;
        return Ok(false);
    };
    let sha = manifest
        .sha256
        .clone()
        .ok_or_else(|| "app update URL requires a sha256".to_string())?;
    let file_name = format!("BlenheimPro-{}.zip", manifest.version);
    let dest = layout.updates_root().join(&file_name);
    fetcher.get_to(url, &dest)?;
    if let Err(err) = verify_file(&dest, &sha) {
        let _ = fs::remove_file(&dest);
        return Err(err);
    }
    let state = AppUpdateState {
        current_version: env!("CARGO_PKG_VERSION").into(),
        channel: manifest.channel.clone(),
        pending_version: Some(manifest.version.clone()),
        pending_sha256: Some(sha),
        pending_file: Some(file_name),
        notes: Some(manifest.notes.clone()),
        last_error: None,
    };
    write_json(&layout.app_update_path(), &state)?;
    Ok(true)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UpdateJob {
    pub phase: String,
    pub received: u64,
    pub total: u64,
    pub message: String,
}

impl UpdateJob {
    pub fn idle() -> Self {
        Self {
            phase: "idle".into(),
            received: 0,
            total: 0,
            message: String::new(),
        }
    }
}

pub fn cache_github_release(
    layout: &Layout,
    repo: &str,
    fetcher: &dyn Fetcher,
) -> Result<(), String> {
    let release = load_setup_release(repo, env!("CARGO_PKG_VERSION"), fetcher)?;
    let view = github_release_view(env!("CARGO_PKG_VERSION"), &release);
    write_json(&layout.updates_root().join("github-latest.json"), &view)
}

pub fn load_setup_release(repo: &str, current: &str, fetcher: &dyn Fetcher) -> Result<crate::releases::SetupRelease, String> {
    let mut last_err = "GitHub repository must look like owner/name".to_string();
    for candidate in crate::rebrand::github_repo_candidates(repo) {
        let mut reached = false;
        if let Ok(url) = crate::releases::github_releases_api(&candidate) {
            if let Ok(body) = fetcher.get_text(&url) {
                reached = true;
                if let Ok(release) = crate::releases::select_best_setup_release(&body, current) {
                    return Ok(release);
                }
            }
        }
        match crate::releases::github_latest_api(&candidate) {
            Ok(url) => match fetcher.get_text(&url) {
                Ok(body) => {
                    reached = true;
                    match crate::releases::parse_setup_release(&body) {
                        Ok(release) => return Ok(release),
                        Err(err) => last_err = err,
                    }
                }
                Err(err) => last_err = err,
            },
            Err(err) => last_err = err,
        }
        if reached {
            return Err(last_err);
        }
    }
    Err(last_err)
}

pub fn github_release_view(current: &str, release: &crate::releases::SetupRelease) -> Value {
    json!({
        "current_version": current,
        "latest_version": release.version,
        "update_available": crate::version::is_newer(&release.version, current),
        "release_notes": release.notes,
        "asset_name": release.asset_name,
        "asset_size": release.asset_size,
        "download_url": release.download_url,
        "html_url": release.html_url
    })
}

pub fn install_setup_release(
    updates_root: &Path,
    release: &crate::releases::SetupRelease,
    checksum_text: Option<&str>,
    asset_bytes_ready: &Path,
) -> Result<PathBuf, String> {
    if let Some(text) = checksum_text {
        let expected = crate::releases::sha256_from_sums(text, &release.asset_name)
            .ok_or_else(|| "checksum file does not list the setup asset".to_string())?;
        if let Err(err) = verify_file(asset_bytes_ready, &expected) {
            let _ = fs::remove_file(asset_bytes_ready);
            return Err(err);
        }
    }
    let lower = release.asset_name.to_ascii_lowercase();
    if lower.ends_with(".exe") {
        return Ok(asset_bytes_ready.to_path_buf());
    }
    let unpacked = updates_root.join("setup-unpacked");
    let _ = fs::remove_dir_all(&unpacked);
    engine::extract_archive(asset_bytes_ready, &unpacked)?;
    find_setup_binary(&unpacked).ok_or_else(|| {
        if cfg!(windows) {
            "the update zip did not contain BlenheimProSetup.exe".into()
        } else {
            "the update archive did not contain BlenheimProSetup".into()
        }
    })
}

fn find_setup_binary(root: &Path) -> Option<PathBuf> {
    let mut found = None;
    fn walk(dir: &Path, found: &mut Option<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                walk(&path, found);
            } else if path
                .file_name()
                .and_then(|name| name.to_str())
                .map(|name| {
                    let lower = name.to_ascii_lowercase();
                    lower == "blenheimprosetup"
                        || lower == "blenheimprosetup.exe"
                        || (lower.starts_with("blenheimprosetup") && lower.ends_with(".exe"))
                        || lower == "doogleprosetup"
                        || lower == "doogleprosetup.exe"
                        || lower == "install.sh"
                })
                .unwrap_or(false)
            {
                let prefer = path
                    .file_name()
                    .and_then(|name| name.to_str())
                    .map(|name| name.to_ascii_lowercase() != "install.sh")
                    .unwrap_or(true);
                if found.is_none() || prefer {
                    *found = Some(path);
                }
            }
        }
    }
    walk(root, &mut found);
    found
}

pub fn launch_setup(exe: &Path) -> Result<(), String> {
    let mut command = std::process::Command::new(exe);
    command.arg("--upgrade");
    if !cfg!(windows) {
        command.arg("--silent");
    }
    crate::process::hide_console_window(&mut command);
    command.spawn().map(|_| ()).map_err(|err| err.to_string())
}

pub fn render_linux_apply_script(install_dir: &Path, setup: &Path) -> String {
    format!(
        "#!/bin/sh\n\
         # Blenheim Pro Linux self-update. The launcher has already verified the SHA-256.\n\
         set -eu\n\
         sleep 2\n\
         \"{setup}\" --upgrade --silent\n\
         \"{install}/BlenheimPro\" >/dev/null 2>&1 &\n",
        setup = setup.display(),
        install = install_dir.display()
    )
}

pub fn render_windows_apply_script(install_dir: &Path, staged_zip: &Path) -> String {
    let install = install_dir.display();
    let staged = staged_zip.display();
    format!(
        "@echo off\r\n\
         rem Blenheim Pro beta self-update. The launcher has already verified the SHA-256.\r\n\
         timeout /t 2 /nobreak >nul\r\n\
         tar -xf \"{staged}\" -C \"{install}\"\r\n\
         if errorlevel 1 exit /b 1\r\n\
         start \"\" \"{install}\\BlenheimPro.exe\"\r\n"
    )
}

pub fn check_github_app(repo: &str, current: &str, fetcher: &dyn Fetcher) -> AppCheck {
    match load_setup_release(repo, current, fetcher) {
        Ok(release) if is_newer(&release.version, current) => AppCheck::Available {
            version: release.version,
            staged: false,
            notes: release.notes,
        },
        Ok(_) => AppCheck::UpToDate,
        Err(err) if github_release_has_no_platform_asset(&err) => AppCheck::UpToDate,
        Err(err) => AppCheck::Failed { detail: err },
    }
}

pub fn github_release_has_no_platform_asset(err: &str) -> bool {
    let lower = err.to_ascii_lowercase();
    lower.contains("no blenheim pro installer")
        || lower.contains("no installer asset")
        || lower.contains("release feed has no")
}

pub fn format_github_app_report(app: &AppCheck) -> String {
    match app {
        AppCheck::Available { version, notes, .. } => {
            format!("Blenheim Pro {version} is available. {notes}")
        }
        AppCheck::Failed { detail } => format!("Blenheim Pro update check failed: {detail}"),
        AppCheck::ChannelMismatch { manifest_channel } => {
            format!("The manifest is for the {manifest_channel} channel, so it was left alone.")
        }
        AppCheck::NotConfigured | AppCheck::UpToDate => "Blenheim Pro is up to date.".into(),
    }
}

pub fn prepare_engine(
    layout: &Layout,
    fetcher: &dyn Fetcher,
    in_use: bool,
    probe: &dyn Fn(&Path) -> Result<(), String>,
) -> Result<EngineState, String> {
    let _guard = engine::lock_engine(&layout.engine_root())?;
    let outcome = engine::apply_pending(&layout.engine_root(), in_use, probe)?;
    if let Some(chrome) = engine::current_chrome(&layout.engine_root()) {
        if !in_use {
            let _ = crate::peicon::repair_shrunk_resources(&chrome);
        }
        let _ = outcome;
        return engine::load_state(&layout.engine_root());
    }
    if matches!(outcome, ApplyOutcome::Busy) {
        return Err("the browser is still using the engine, so the update stayed staged".into());
    }
    let engine_check = check_engine_locked(layout, fetcher);
    match engine_check {
        EngineCheck::Staged { .. } => {
            let applied = engine::apply_pending(&layout.engine_root(), false, probe)?;
            match applied {
                ApplyOutcome::Applied { .. } => engine::load_state(&layout.engine_root()),
                ApplyOutcome::NoPending => Err("the engine download did not stay staged".into()),
                ApplyOutcome::RolledBack { failed_version, .. } => {
                    let detail = engine::load_state(&layout.engine_root())
                        .ok()
                        .and_then(|state| state.last_failure)
                        .unwrap_or_else(|| "the new engine did not start".into());
                    Err(format!(
                        "engine {failed_version} failed to start and was rolled back: {detail}"
                    ))
                }
                ApplyOutcome::Busy => Err("engine files are in use".into()),
                ApplyOutcome::Failed { detail } => Err(detail),
            }
        }
        EngineCheck::UpToDate { version } => Err(format!(
            "Ungoogled Chromium {version} is recorded but the browser binary is missing"
        )),
        EngineCheck::Failed { detail } => Err(detail),
    }
}

pub fn format_update_report(report: &UpdateReport) -> String {
    let engine = match &report.engine {
        EngineCheck::UpToDate { version } => format!("Ungoogled Chromium {version} is up to date."),
        EngineCheck::Staged { version } => format!(
            "Ungoogled Chromium {version} is staged. It replaces the current engine the next time Blenheim Pro starts, and rolls back if that build does not start."
        ),
        EngineCheck::Failed { detail } => format!("Chromium update check failed: {detail}"),
    };
    let app = match &report.app {
        AppCheck::NotConfigured | AppCheck::UpToDate => "Blenheim Pro is up to date.".into(),
        AppCheck::Available {
            version,
            staged,
            notes,
        } => {
            let staged = if *staged {
                "The zip was downloaded and the SHA-256 matched. Run the generated apply script after closing Blenheim Pro."
            } else {
                "No download URL was included."
            };
            format!("Blenheim Pro {version} is available. {staged} {notes}")
        }
        AppCheck::ChannelMismatch { manifest_channel } => {
            format!("The manifest is for the {manifest_channel} channel, so it was left alone.")
        }
        AppCheck::Failed { detail } => format!("Blenheim Pro update check failed: {detail}"),
    };
    format!("{engine}\n{app}")
}

pub fn update_report_json(report: &UpdateReport) -> Value {
    json!({
        "engine": match &report.engine {
            EngineCheck::UpToDate { version } => json!({"state": "up_to_date", "version": version}),
            EngineCheck::Staged { version } => json!({"state": "staged", "version": version}),
            EngineCheck::Failed { detail } => json!({"state": "failed", "detail": detail}),
        },
        "app": match &report.app {
            AppCheck::NotConfigured | AppCheck::UpToDate => json!({"state": "up_to_date"}),
            AppCheck::Available { version, staged, notes } => json!({"state": "available", "version": version, "staged": staged, "notes": notes}),
            AppCheck::ChannelMismatch { manifest_channel } => json!({"state": "channel_mismatch", "channel": manifest_channel}),
            AppCheck::Failed { detail } => json!({"state": "failed", "detail": detail}),
        }
    })
}

pub fn load_app_update(path: &Path) -> Option<AppUpdateState> {
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn staged_app_zip(layout: &Layout) -> Option<PathBuf> {
    let state = load_app_update(&layout.app_update_path())?;
    let name = state.pending_file?;
    let path = layout.updates_root().join(name);
    path.is_file().then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetch::ScriptedFetcher;
    use std::io::Write;
    use zip::write::FileOptions;
    use zip::CompressionMethod;
    use zip::ZipWriter;

    struct SlowFetcher {
        inner: ScriptedFetcher,
    }

    impl Fetcher for SlowFetcher {
        fn get_text(&self, url: &str) -> Result<String, String> {
            self.inner.get_text(url)
        }
        fn get_to(&self, url: &str, dest: &Path) -> Result<(), String> {
            std::thread::sleep(std::time::Duration::from_millis(80));
            self.inner.get_to(url, dest)
        }
        fn probe_http(&self, url: &str) -> bool {
            self.inner.probe_http(url)
        }
    }

    fn engine_zip(dir: &Path) -> (Vec<u8>, String) {
        let zip_path = dir.join("make.zip");
        let file = fs::File::create(&zip_path).unwrap();
        let mut writer = ZipWriter::new(file);
        let options = FileOptions::default().compression_method(CompressionMethod::Stored);
        writer.start_file("chrome.exe", options).unwrap();
        writer.write_all(b"engine").unwrap();
        writer.finish().unwrap();
        let bytes = fs::read(&zip_path).unwrap();
        let sha = crate::checksum::sha256_hex(&bytes);
        (bytes, sha)
    }

    fn engine_fixture(dir: &Path) -> (Vec<u8>, String, String, String) {
        if cfg!(windows) {
            let (bytes, sha) = engine_zip(dir);
            (
                bytes,
                sha,
                "https://example.invalid/ungoogled-chromium_2.0.0_windows_x64.zip".into(),
                "ungoogled-chromium_2.0.0_windows_x64.zip".into(),
            )
        } else {
            let payload = dir.join("linux-payload");
            fs::create_dir_all(&payload).unwrap();
            fs::write(payload.join("chrome"), b"engine").unwrap();
            let tar_path = dir.join("make.tar.xz");
            let status = std::process::Command::new("tar")
                .args([
                    "-cJf",
                    tar_path.to_str().unwrap(),
                    "-C",
                    payload.to_str().unwrap(),
                    "chrome",
                ])
                .status()
                .unwrap();
            assert!(status.success());
            let bytes = fs::read(&tar_path).unwrap();
            let sha = crate::checksum::sha256_hex(&bytes);
            (
                bytes,
                sha,
                "https://example.invalid/ungoogled-chromium-2.0.0-x86_64_linux.tar.xz".into(),
                "ungoogled-chromium-2.0.0-x86_64_linux.tar.xz".into(),
            )
        }
    }

    #[test]
    fn stages_a_newer_verified_engine_and_leaves_an_older_one_alone() {
        let dir = crate::util::test_dir("updates");
        let layout = Layout::new(&dir);
        layout.ensure().unwrap();
        let (bytes, sha, url, asset_name) = engine_fixture(&dir);
        let release = format!(
            r#"{{"tag_name":"2.0.0","assets":[{{"name":"{asset_name}","browser_download_url":"{url}","digest":"sha256:{sha}"}}]}}"#
        );
        let mut fetcher = ScriptedFetcher::default();
        fetcher
            .texts
            .insert(crate::releases::engine_release_api().into(), release.clone());
        fetcher.files.insert(url.clone(), bytes.clone());
        let repo = crate::settings::DEFAULT_GITHUB_REPO;
        let current_release = format!(
            r#"{{"tag_name":"v{}","assets":[{{"name":"BlenheimPro-{}-Linux-Installer.tar.gz","size":2,"browser_download_url":"https://example.invalid/linux.tar.gz"}},{{"name":"BlenheimPro-{}-Windows-Installer.zip","size":2,"browser_download_url":"https://example.invalid/win.zip"}}]}}"#,
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_VERSION"),
            env!("CARGO_PKG_VERSION")
        );
        fetcher.texts.insert(
            crate::releases::github_releases_api(repo).unwrap(),
            format!("[{current_release}]"),
        );
        fetcher.texts.insert(
            crate::releases::github_latest_api(repo).unwrap(),
            current_release,
        );
        let mut settings = Settings::default();
        let report = check_for_updates(&layout, &settings, &fetcher);
        assert_eq!(
            report.engine,
            EngineCheck::Staged {
                version: "2.0.0".into()
            }
        );
        assert_eq!(report.app, AppCheck::UpToDate);
        assert!(engine::load_state(&layout.engine_root())
            .unwrap()
            .pending
            .is_some());
        let hits = fetcher.hits.lock().unwrap().clone();
        assert!(hits.iter().any(|hit| hit == &url));

        fs::create_dir_all(layout.engine_root().join("current")).unwrap();
        fs::write(
            layout.engine_root().join("current").join("chrome.exe"),
            b"installed",
        )
        .unwrap();
        engine::save_state(
            &layout.engine_root(),
            &EngineState {
                current_version: Some("9.0.0".into()),
                ..engine::load_state(&layout.engine_root()).unwrap()
            },
        )
        .unwrap();
        fetcher.hits.lock().unwrap().clear();
        fetcher
            .texts
            .insert(crate::releases::engine_release_api().into(), release);
        let report = check_for_updates(&layout, &settings, &fetcher);
        assert_eq!(
            report.engine,
            EngineCheck::UpToDate {
                version: "9.0.0".into()
            }
        );
        assert!(!fetcher.hits.lock().unwrap().iter().any(|hit| hit == &url));

        settings.app_update_manifest_url = "https://example.invalid/manifest.json".into();
        settings.update_channel = "beta".into();
        fetcher.texts.insert(
            settings.app_update_manifest_url.clone(),
            r#"{"channel":"stable","version":"9.0.0","notes":"no"}"#.into(),
        );
        let mismatch = check_for_updates(&layout, &settings, &fetcher);
        assert!(matches!(mismatch.app, AppCheck::ChannelMismatch { .. }));

        let app_bytes = b"blenheim-zip";
        let app_sha = crate::checksum::sha256_hex(app_bytes);
        fetcher.texts.insert(
            settings.app_update_manifest_url.clone(),
            format!(
                r#"{{"channel":"beta","version":"1.3.0","notes":"Beta fix","windows_x64":{{"url":"https://example.invalid/app.zip","sha256":"{app_sha}"}}}}"#
            ),
        );
        fetcher
            .files
            .insert("https://example.invalid/app.zip".into(), app_bytes.to_vec());
        let available = check_for_updates(&layout, &settings, &fetcher);
        match available.app {
            AppCheck::Available {
                ref version,
                staged,
                ..
            } => {
                assert_eq!(version, "1.3.0");
                assert!(staged);
            }
            other => panic!("unexpected {other:?}"),
        }
        let script = render_windows_apply_script(
            Path::new("C:\\BlenheimPro"),
            Path::new("C:\\BlenheimPro\\updates\\BlenheimPro-1.1.0.zip"),
        );
        assert!(script.contains("timeout /t 2"));
        assert!(script.contains("BlenheimPro-1.1.0.zip"));
        assert!(script.contains("BlenheimPro.exe"));
        let linux_script = render_linux_apply_script(
            Path::new("/home/dave/.local/share/BlenheimPro"),
            Path::new("/home/dave/.config/BlenheimPro/updates/BlenheimProSetup"),
        );
        assert!(linux_script.contains("--upgrade --silent"));
        assert!(linux_script.contains("BlenheimPro"));
        assert!(!linux_script.contains("192.168."));
        let text = format_update_report(&available);
        assert!(text.contains("staged") || text.contains("1.3.0"));
        assert!(!text.contains("Dean"));
        assert!(!text.to_ascii_lowercase().contains("manifest"));
    }

    #[test]
    fn github_cli_check_treats_an_older_or_other_platform_release_as_current() {
        let mut fetcher = ScriptedFetcher::default();
        let repo = crate::settings::DEFAULT_GITHUB_REPO;
        let latest = crate::releases::github_latest_api(repo).unwrap();
        let feed = crate::releases::github_releases_api(repo).unwrap();
        fetcher.texts.insert(
            feed,
            r#"[{"tag_name":"v1.0.7","prerelease":false,"assets":[{"name":"BlenheimPro-Installer-1.0.7-windows-x64.zip","size":2,"browser_download_url":"https://example.invalid/win.zip"}]}]"#
                .into(),
        );
        fetcher.texts.insert(
            latest,
            r#"{"tag_name":"v1.0.7","assets":[{"name":"BlenheimPro-Installer-1.0.7-windows-x64.zip","size":2,"browser_download_url":"https://example.invalid/win.zip"}]}"#
                .into(),
        );
        let app = check_github_app(repo, "1.0.8", &fetcher);
        assert_eq!(app, AppCheck::UpToDate);
        let text = format_github_app_report(&app);
        assert!(text.contains("up to date"));
        assert!(!text.contains("Dean"));
        assert!(!text.to_ascii_lowercase().contains("manifest"));
    }

    #[test]
    fn does_not_stage_the_engine_version_that_is_already_current() {
        let dir = crate::util::test_dir("engine-current");
        let layout = Layout::new(&dir);
        layout.ensure().unwrap();
        let (bytes, sha, url, asset_name) = engine_fixture(&dir);
        let release = format!(
            r#"{{"tag_name":"2.0.0","assets":[{{"name":"{asset_name}","browser_download_url":"{url}","digest":"sha256:{sha}"}}]}}"#
        );
        let chrome_name = if cfg!(windows) { "chrome.exe" } else { "chrome" };
        fs::create_dir_all(layout.engine_root().join("current")).unwrap();
        fs::write(
            layout.engine_root().join("current").join(chrome_name),
            b"installed",
        )
        .unwrap();
        engine::save_state(
            &layout.engine_root(),
            &EngineState {
                current_version: Some("2.0.0".into()),
                ..EngineState::default()
            },
        )
        .unwrap();
        let mut fetcher = ScriptedFetcher::default();
        fetcher
            .texts
            .insert(crate::releases::engine_release_api().into(), release);
        fetcher.files.insert(url.clone(), bytes);
        let report = check_for_updates(&layout, &Settings::default(), &fetcher);
        assert_eq!(
            report.engine,
            EngineCheck::UpToDate {
                version: "2.0.0".into()
            }
        );
        assert!(engine::load_state(&layout.engine_root())
            .unwrap()
            .pending
            .is_none());
        assert!(!fetcher.hits.lock().unwrap().iter().any(|hit| hit == &url));
    }

    #[test]
    fn concurrent_prepare_and_update_check_share_one_engine_download() {
        let dir = crate::util::test_dir("engine-race");
        let layout = Layout::new(&dir);
        layout.ensure().unwrap();
        let (bytes, sha, url, asset_name) = engine_fixture(&dir);
        let release = format!(
            r#"{{"tag_name":"2.0.0","assets":[{{"name":"{asset_name}","browser_download_url":"{url}","digest":"sha256:{sha}"}}]}}"#
        );
        let fetcher = std::sync::Arc::new(SlowFetcher {
            inner: {
                let mut inner = ScriptedFetcher::default();
                inner
                    .texts
                    .insert(crate::releases::engine_release_api().into(), release);
                inner.files.insert(url.clone(), bytes);
                inner
            },
        });
        let layout_a = layout.clone();
        let layout_b = layout.clone();
        let fetch_a = std::sync::Arc::clone(&fetcher);
        let fetch_b = std::sync::Arc::clone(&fetcher);
        let first = std::thread::spawn(move || {
            prepare_engine(&layout_a, fetch_a.as_ref(), false, &|_| Ok(()))
        });
        let second = std::thread::spawn(move || {
            check_for_updates(&layout_b, &Settings::default(), fetch_b.as_ref())
        });
        let prepared = first.join().unwrap();
        let report = second.join().unwrap();
        assert!(prepared.is_ok(), "{prepared:?}");
        assert!(engine::current_chrome(&layout.engine_root()).is_some());
        let state = engine::load_state(&layout.engine_root()).unwrap();
        assert_eq!(state.current_version.as_deref(), Some("2.0.0"));
        if let Some(pending) = state.pending {
            assert_ne!(pending.version, "2.0.0");
        }
        assert!(
            matches!(
                report.engine,
                EngineCheck::UpToDate { .. } | EngineCheck::Staged { .. }
            ),
            "{:?}",
            report.engine
        );
        let downloads = fetcher
            .inner
            .hits
            .lock()
            .unwrap()
            .iter()
            .filter(|hit| *hit == &url)
            .count();
        assert_eq!(downloads, 1, "engine archive should download once");
    }

    #[test]
    fn version_file_remembers_the_previous_build() {
        let dir = crate::util::test_dir("app-version");
        let path = dir.join("app-version.json");
        fs::write(
            &path,
            r#"{"version":"0.9.0","channel":"beta","previous_version":null}"#,
        )
        .unwrap();
        let recorded = record_app_version(&path, "1.0.0", "beta").unwrap();
        assert_eq!(recorded.previous_version.as_deref(), Some("0.9.0"));
        assert_eq!(recorded.version, "1.0.0");
    }

    #[cfg(unix)]
    #[test]
    fn linux_installer_hash_is_required_before_setup_runs() {
        let dir = crate::util::test_dir("linux-setup-hash");
        let payload = dir.join("payload");
        fs::create_dir_all(&payload).unwrap();
        fs::write(payload.join("BlenheimProSetup"), b"#!/bin/sh\nexit 0\n").unwrap();
        let archive = dir.join("BlenheimPro-Installer-1.0.8-linux-x86_64.tar.gz");
        let status = std::process::Command::new("tar")
            .args([
                "-czf",
                archive.to_str().unwrap(),
                "-C",
                payload.to_str().unwrap(),
                "BlenheimProSetup",
            ])
            .status()
            .unwrap();
        assert!(status.success());
        let sha = crate::checksum::sha256_file(&archive).unwrap();
        let sums = format!("{sha}  BlenheimPro-Installer-1.0.8-linux-x86_64.tar.gz\n");
        let release = crate::releases::SetupRelease {
            tag: "v1.0.8".into(),
            version: "1.0.8".into(),
            notes: String::new(),
            html_url: String::new(),
            asset_name: "BlenheimPro-Installer-1.0.8-linux-x86_64.tar.gz".into(),
            asset_size: 1,
            download_url: "https://example.invalid/linux.tar.gz".into(),
            checksum_name: Some("SHA256SUMS.txt".into()),
            checksum_url: Some("https://example.invalid/SHA256SUMS.txt".into()),
        };
        let setup = install_setup_release(&dir, &release, Some(&sums), &archive).unwrap();
        assert!(setup.ends_with("BlenheimProSetup"));
        let bad = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa  BlenheimPro-Installer-1.0.8-linux-x86_64.tar.gz\n";
        let err = install_setup_release(&dir, &release, Some(bad), &archive).unwrap_err();
        assert!(err.contains("SHA-256"));
    }

    #[test]
    fn bad_checksum_does_not_stage() {
        let dir = crate::util::test_dir("bad-engine");
        let layout = Layout::new(&dir);
        layout.ensure().unwrap();
        let mut fetcher = ScriptedFetcher::default();
        let url = if cfg!(windows) {
            "https://example.invalid/e.zip"
        } else {
            "https://example.invalid/e.tar.xz"
        };
        fetcher.files.insert(url.into(), b"nope".to_vec());
        let err = download_and_stage(
            &layout,
            "1.0.0",
            url,
            &crate::checksum::sha256_hex(b"other"),
            &fetcher,
        )
        .unwrap_err();
        assert!(err.contains("SHA-256"));
        assert!(engine::load_state(&layout.engine_root())
            .unwrap()
            .pending
            .is_none());
    }

    #[test]
    fn updater_tries_the_blenheim_repo_and_falls_back_to_the_old_name() {
        let current = format!(
            r#"{{"tag_name":"v1.2.0","assets":[{{"name":"BlenheimPro-1.2.0-Linux-Installer.tar.gz","size":2,"browser_download_url":"https://example.invalid/linux.tar.gz"}},{{"name":"BlenheimPro-1.2.0-Windows-Installer.zip","size":2,"browser_download_url":"https://example.invalid/win.zip"}}]}}"#
        );
        let mut primary = ScriptedFetcher::default();
        primary.texts.insert(
            crate::releases::github_releases_api(crate::rebrand::GITHUB_REPO).unwrap(),
            format!("[{current}]"),
        );
        primary.texts.insert(
            crate::releases::github_latest_api(crate::rebrand::GITHUB_REPO).unwrap(),
            current.clone(),
        );
        let found = load_setup_release(crate::rebrand::GITHUB_REPO, "1.1.3", &primary).unwrap();
        assert_eq!(found.version, "1.2.0");

        let mut fallback = ScriptedFetcher::default();
        fallback.texts.insert(
            crate::releases::github_releases_api(crate::rebrand::GITHUB_REPO_LEGACY).unwrap(),
            format!("[{current}]"),
        );
        fallback.texts.insert(
            crate::releases::github_latest_api(crate::rebrand::GITHUB_REPO_LEGACY).unwrap(),
            current,
        );
        let legacy = load_setup_release(crate::rebrand::GITHUB_REPO_LEGACY, "1.1.3", &fallback).unwrap();
        assert_eq!(legacy.version, "1.2.0");
        let hits = fallback.hits.lock().unwrap().clone();
        assert!(hits.iter().any(|hit| hit.contains("DeanBP1225/Blenheim-Pro")));
        assert!(hits.iter().any(|hit| hit.contains("DeanBP1225/Doogle-Pro")));
    }
}
