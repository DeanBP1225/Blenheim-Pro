//! Linux desktop integration: per-user install paths, `.desktop` files,
//! hicolor icons, Chromium policy files, and saved installer choices.
//! Nothing here assumes a home LAN, a particular account name, or root.

use std::fs;
use std::path::{Path, PathBuf};

use crate::install::InstallerFile;
use crate::VERSION;

pub const STARTUP_WM_CLASS: &str = "BlenheimPro";
pub const DESKTOP_FILE_NAME: &str = "blenheim-pro.desktop";
pub const ICON_NAME: &str = "blenheim-pro";
pub const BINARY_NAME: &str = "BlenheimPro";
pub const SETUP_NAME: &str = "BlenheimProSetup";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LinuxDirs {
    pub home: PathBuf,
    pub data_home: PathBuf,
    pub config_home: PathBuf,
}

impl LinuxDirs {
    pub fn from_env() -> Self {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| home.join(".local").join("share"));
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| home.join(".config"));
        Self {
            home,
            data_home,
            config_home,
        }
    }

    pub fn install_root(&self) -> PathBuf {
        self.data_home.join("BlenheimPro")
    }

    pub fn binary(&self) -> PathBuf {
        self.install_root().join(BINARY_NAME)
    }

    pub fn setup(&self) -> PathBuf {
        self.install_root().join(SETUP_NAME)
    }

    pub fn data_root(&self) -> PathBuf {
        self.config_home.join("BlenheimPro")
    }

    pub fn installer_ini(&self) -> PathBuf {
        self.data_root().join("installer.ini")
    }

    pub fn applications_dir(&self) -> PathBuf {
        self.data_home.join("applications")
    }

    pub fn desktop_file(&self) -> PathBuf {
        self.applications_dir().join(DESKTOP_FILE_NAME)
    }

    pub fn desktop_shortcut(&self) -> PathBuf {
        self.home.join("Desktop").join(DESKTOP_FILE_NAME)
    }

    pub fn bin_link(&self) -> PathBuf {
        self.home.join(".local").join("bin").join("blenheim-pro")
    }

    pub fn icon_path(&self, size: u32) -> PathBuf {
        self.data_home
            .join("icons")
            .join("hicolor")
            .join(format!("{size}x{size}"))
            .join("apps")
            .join(format!("{ICON_NAME}.png"))
    }

    pub fn scalable_icon(&self) -> PathBuf {
        self.data_home
            .join("icons")
            .join("hicolor")
            .join("scalable")
            .join("apps")
            .join(format!("{ICON_NAME}.svg"))
    }

    pub fn chromium_policy_dir(&self) -> PathBuf {
        self.config_home
            .join("chromium")
            .join("policies")
            .join("managed")
    }
}

pub fn desktop_entry(exec: &Path, icon: &str, working_dir: &Path) -> String {
    let exec = desktop_exec(exec);
    let work = working_dir.display();
    format!(
        "[Desktop Entry]\n\
         Version=1.0\n\
         Type=Application\n\
         Name=Blenheim Pro\n\
         GenericName=Web Browser\n\
         Comment=Privacy-first browser. Zero Google. Zero Microsoft.\n\
         Exec={exec} %U\n\
         Icon={icon}\n\
         Terminal=false\n\
         Categories=Network;WebBrowser;\n\
         MimeType=text/html;text/xml;application/xhtml+xml;application/pdf;image/svg+xml;image/webp;x-scheme-handler/http;x-scheme-handler/https;x-scheme-handler/ftp;\n\
         StartupNotify=true\n\
         StartupWMClass={STARTUP_WM_CLASS}\n\
         Path={work}\n"
    )
}

fn desktop_exec(path: &Path) -> String {
    let text = path.display().to_string();
    if text.contains(' ') {
        format!("\"{text}\"")
    } else {
        text
    }
}

pub fn write_desktop_file(path: &Path, exec: &Path, icon: &str, working_dir: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    fs::write(path, desktop_entry(exec, icon, working_dir)).map_err(|err| err.to_string())?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o755));
    }
    Ok(())
}

pub fn install_icons(dirs: &LinuxDirs, png_by_size: &[(u32, &[u8])], svg: &[u8]) -> Result<(), String> {
    for (size, bytes) in png_by_size {
        let path = dirs.icon_path(*size);
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        fs::write(&path, bytes).map_err(|err| err.to_string())?;
    }
    let svg_path = dirs.scalable_icon();
    if let Some(parent) = svg_path.parent() {
        fs::create_dir_all(parent).map_err(|err| err.to_string())?;
    }
    fs::write(svg_path, svg).map_err(|err| err.to_string())?;
    Ok(())
}

static LAST_NOTIFICATION_ID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

pub fn notify(summary: &str, body: &str) {
    notify_with_timeout(summary, body, 8000);
}

pub fn notify_progress(summary: &str, body: &str) {
    notify_with_timeout(summary, body, 120_000);
}

pub fn close_progress() {
    let id = LAST_NOTIFICATION_ID.swap(0, std::sync::atomic::Ordering::Relaxed);
    if id == 0 {
        return;
    }
    let id_text = id.to_string();
    let _ = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.Notifications",
            "--object-path",
            "/org/freedesktop/Notifications",
            "--method",
            "org.freedesktop.Notifications.CloseNotification",
            &id_text,
        ])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
}

fn notify_with_timeout(summary: &str, body: &str, timeout_ms: i32) {
    let icon = ICON_NAME;
    let replace = LAST_NOTIFICATION_ID.load(std::sync::atomic::Ordering::Relaxed);
    let timeout = timeout_ms.to_string();
    let mut command = std::process::Command::new("notify-send");
    command.args([
        "--app-name=Blenheim Pro",
        "--icon",
        icon,
        "--print-id",
        "--expire-time",
        &timeout,
    ]);
    let replace_arg = format!("--replace-id={replace}");
    if replace > 0 {
        command.arg(&replace_arg);
    }
    let output = command
        .args([summary, body])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    if let Ok(output) = output {
        if output.status.success() {
            if let Ok(id) = String::from_utf8_lossy(&output.stdout).trim().parse::<u32>() {
                LAST_NOTIFICATION_ID.store(id, std::sync::atomic::Ordering::Relaxed);
            }
            return;
        }
    }
    let replace_id = replace.to_string();
    let expire = timeout_ms.to_string();
    let output = std::process::Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.Notifications",
            "--object-path",
            "/org/freedesktop/Notifications",
            "--method",
            "org.freedesktop.Notifications.Notify",
            "Blenheim Pro",
            &replace_id,
            icon,
            summary,
            body,
            "[]",
            "{}",
            &expire,
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output();
    if let Ok(output) = output {
        if let Some(id) = parse_gdbus_notification_id(&String::from_utf8_lossy(&output.stdout)) {
            LAST_NOTIFICATION_ID.store(id, std::sync::atomic::Ordering::Relaxed);
        }
    }
}

fn parse_gdbus_notification_id(text: &str) -> Option<u32> {
    let rest = text.split("uint32").nth(1).unwrap_or(text);
    let digits: String = rest
        .chars()
        .skip_while(|ch| !ch.is_ascii_digit())
        .take_while(|ch| ch.is_ascii_digit())
        .collect();
    digits.parse().ok()
}

pub fn remove_chromium_policy(dirs: &LinuxDirs) -> Result<(), String> {
    for name in ["blenheim-pro.json", "doogle-pro.json"] {
        let path = dirs.chromium_policy_dir().join(name);
        if path.is_file() {
            fs::remove_file(path).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

pub fn register_default_browser(dirs: &LinuxDirs) {
    let desktop = DESKTOP_FILE_NAME;
    let _ = std::process::Command::new("xdg-settings")
        .args(["set", "default-web-browser", desktop])
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    for mime in [
        "x-scheme-handler/http",
        "x-scheme-handler/https",
        "x-scheme-handler/ftp",
        "text/html",
        "application/xhtml+xml",
        "application/pdf",
        "image/svg+xml",
        "image/webp",
    ] {
        let _ = std::process::Command::new("xdg-mime")
            .args(["default", desktop, mime])
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .status();
    }
    let _ = dirs;
}

pub fn write_chromium_policies(dirs: &LinuxDirs, policy_json: &Path) -> Result<(), String> {
    if !policy_json.is_file() {
        return Ok(());
    }
    let dest_dir = dirs.chromium_policy_dir();
    fs::create_dir_all(&dest_dir).map_err(|err| err.to_string())?;
    fs::copy(policy_json, dest_dir.join("blenheim-pro.json")).map_err(|err| err.to_string())?;
    let _ = fs::remove_file(dest_dir.join("doogle-pro.json"));
    Ok(())
}

pub fn total_physical_bytes() -> Option<u64> {
    let text = fs::read_to_string("/proc/meminfo").ok()?;
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("MemTotal:") else {
            continue;
        };
        let kb: u64 = rest.split_whitespace().next()?.parse().ok()?;
        return Some(kb.saturating_mul(1024));
    }
    None
}

pub fn remembered_linux_version(data_dir: &Path, install_dir: &Path) -> Option<String> {
    if let Some(file) = InstallerFile::load(&data_dir.join("installer.ini")) {
        if !file.installed_version.is_empty() {
            return Some(file.installed_version);
        }
    }
    if install_dir.join(BINARY_NAME).is_file() {
        return Some("1.0.0".into());
    }
    None
}

pub fn previous_install_path(install_root: &Path) -> PathBuf {
    install_root.with_file_name("BlenheimPro.previous")
}

pub fn drop_previous_install(install_root: &Path) {
    let backup = previous_install_path(install_root);
    if backup.is_dir() {
        let _ = fs::remove_dir_all(backup);
    }
}

pub fn backup_install(install_root: &Path) -> Result<PathBuf, String> {
    let backup = previous_install_path(install_root);
    if backup.exists() {
        fs::remove_dir_all(&backup).map_err(|err| err.to_string())?;
    }
    if install_root.is_dir() {
        copy_dir(install_root, &backup)?;
    }
    Ok(backup)
}

pub fn restore_install(install_root: &Path, backup: &Path) -> Result<(), String> {
    if !backup.is_dir() {
        return Err("no previous Linux install to restore".into());
    }
    if install_root.exists() {
        fs::remove_dir_all(install_root).map_err(|err| err.to_string())?;
    }
    copy_dir(backup, install_root)
}

fn copy_dir(source: &Path, dest: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|err| err.to_string())?;
    for entry in fs::read_dir(source).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        let target = dest.join(entry.file_name());
        if entry.path().is_dir() {
            copy_dir(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

pub fn bundled_png_icons() -> Vec<(u32, &'static [u8])> {
    vec![
        (16, include_bytes!("../../../assets/icons/blenheim-icon-16.png")),
        (32, include_bytes!("../../../assets/icons/blenheim-icon-32.png")),
        (48, include_bytes!("../../../assets/icons/blenheim-icon-48.png")),
        (64, include_bytes!("../../../assets/icons/blenheim-icon-64.png")),
        (128, include_bytes!("../../../assets/icons/blenheim-icon-128.png")),
        (256, include_bytes!("../../../assets/icons/blenheim-icon-256.png")),
        (512, include_bytes!("../../../assets/icons/blenheim-icon-512.png")),
    ]
}

pub fn bundled_svg() -> &'static [u8] {
    include_bytes!("../../../assets/blenheim.svg")
}

pub fn current_version() -> &'static str {
    VERSION
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dirs_at(root: &Path) -> LinuxDirs {
        LinuxDirs {
            home: root.join("home").join("dave"),
            data_home: root.join("home").join("dave").join(".local").join("share"),
            config_home: root.join("home").join("dave").join(".config"),
        }
    }

    #[test]
    fn desktop_entry_keeps_the_cavalier_icon_on_the_gnome_dash() {
        let dirs = dirs_at(&crate::util::test_dir("linux-desktop"));
        let entry = desktop_entry(&dirs.binary(), ICON_NAME, &dirs.install_root());
        assert!(entry.contains("Name=Blenheim Pro"));
        assert!(entry.contains("Terminal=false"));
        assert!(entry.contains("StartupWMClass=BlenheimPro"));
        assert!(entry.contains("Icon=blenheim-pro"));
        assert!(entry.contains(&format!("Exec={}", dirs.binary().display())));
        assert!(!entry.contains("Terminal=true"));
        assert!(!entry.contains("192.168."));
        let spaced = desktop_entry(
            Path::new("/home/dave/My Apps/BlenheimPro"),
            ICON_NAME,
            Path::new("/home/dave/My Apps"),
        );
        assert!(spaced.contains("Exec=\"/home/dave/My Apps/BlenheimPro\" %U"));
    }

    #[test]
    fn saved_settings_live_in_the_linux_config_dir() {
        let root = crate::util::test_dir("linux-ini");
        let dirs = dirs_at(&root);
        fs::create_dir_all(dirs.data_root()).unwrap();
        let request = crate::install::InstallRequest {
            root: dirs.install_root(),
            desktop_shortcut: true,
            start_menu_shortcut: true,
            register_programs: true,
            browsers: Vec::new(),
            close_browsers: true,
            reset_wizard: false,
            search_engine: "startpage".into(),
            searxng_url: String::new(),
            searxng_fallback: "duckduckgo".into(),
            vaultwarden_url: String::new(),
            github_repo: crate::settings::DEFAULT_GITHUB_REPO.into(),
            password_builtin: true,
            password_bitwarden: false,
            password_proton: false,
            password_default: "builtin".into(),
            clear_feed: false,
            restore_on_startup: true,
        };
        let saved = InstallerFile::from_request(&request, "1.0.8");
        saved.save(&dirs.installer_ini()).unwrap();
        let loaded = InstallerFile::load(&dirs.installer_ini()).unwrap();
        assert_eq!(loaded.search_engine, "startpage");
        assert_eq!(loaded.installed_version, "1.0.8");
        assert_eq!(
            remembered_linux_version(&dirs.data_root(), &dirs.install_root()).as_deref(),
            Some("1.0.8")
        );
        assert!(dirs.installer_ini().ends_with("installer.ini"));
        assert!(dirs.installer_ini().to_string_lossy().contains(".config"));
        assert!(!dirs.install_root().to_string_lossy().contains("192.168."));
    }

    #[test]
    fn install_backup_rolls_back_the_previous_linux_binaries() {
        let root = crate::util::test_dir("linux-rollback");
        let install = root.join("BlenheimPro");
        fs::create_dir_all(&install).unwrap();
        fs::write(install.join(BINARY_NAME), b"old-linux").unwrap();
        let backup = backup_install(&install).unwrap();
        fs::write(install.join(BINARY_NAME), b"new-linux").unwrap();
        restore_install(&install, &backup).unwrap();
        assert_eq!(fs::read(install.join(BINARY_NAME)).unwrap(), b"old-linux");
        drop_previous_install(&install);
        assert!(!previous_install_path(&install).exists());
    }

    #[test]
    fn gdbus_notification_ids_are_parsed() {
        assert_eq!(parse_gdbus_notification_id("(uint32 42,)"), Some(42));
    }

    #[test]
    fn closing_a_progress_notification_uses_the_stored_id() {
        LAST_NOTIFICATION_ID.store(17, std::sync::atomic::Ordering::Relaxed);
        close_progress();
        assert_eq!(LAST_NOTIFICATION_ID.load(std::sync::atomic::Ordering::Relaxed), 0);
    }

    #[test]
    fn uninstall_removes_only_the_blenheim_policy_file() {
        let root = crate::util::test_dir("linux-policy");
        let dirs = dirs_at(&root);
        let policy_dir = dirs.chromium_policy_dir();
        fs::create_dir_all(&policy_dir).unwrap();
        fs::write(policy_dir.join("blenheim-pro.json"), b"{}").unwrap();
        fs::write(policy_dir.join("other.json"), b"{}").unwrap();
        remove_chromium_policy(&dirs).unwrap();
        assert!(!policy_dir.join("blenheim-pro.json").exists());
        assert!(policy_dir.join("other.json").is_file());
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn meminfo_reports_physical_ram() {
        let bytes = total_physical_bytes().expect("MemTotal");
        assert!(bytes > 512 * 1024 * 1024);
    }
}
