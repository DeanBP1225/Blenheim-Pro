//! Names used after the Doogle Pro to Blenheim Pro rebrand, plus in-place
//! migration from a 1.0.7/1.0.8 Doogle Pro layout. Old names stay here so an
//! upgrade can find the previous folders, shortcuts, and registry keys.

use std::fs;
use std::path::{Path, PathBuf};

pub const APP_NAME: &str = "Blenheim Pro";
pub const APP_DIR_NAME: &str = "BlenheimPro";
pub const APP_EXE_STEM: &str = "BlenheimPro";
pub const SETUP_EXE_STEM: &str = "BlenheimProSetup";
pub const HTML_PROGID: &str = "BlenheimHTML";
pub const PDF_PROGID: &str = "BlenheimPDF";

pub const LEGACY_APP_NAME: &str = "Doogle Pro";
pub const LEGACY_APP_DIR_NAME: &str = "DooglePro";
pub const LEGACY_APP_EXE_STEM: &str = "DooglePro";
pub const LEGACY_SETUP_EXE_STEM: &str = "DoogleProSetup";
pub const LEGACY_HTML_PROGID: &str = "DoogleHTML";

pub const DEFAULT_APPS_SETTINGS_URL: &str =
    "ms-settings:defaultapps?registeredAppUser=Blenheim%20Pro";

pub const GITHUB_REPO: &str = "DeanBP1225/Doogle-Pro";
pub const GITHUB_REPO_AFTER_RENAME: &str = "DeanBP1225/Blenheim-Pro";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelocateOutcome {
    Absent,
    AlreadyAtDestination,
    Renamed,
    Copied,
    FailedLeftIntact { detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct MigrationReport {
    pub migrated: bool,
    pub used_copy_fallback: bool,
    pub notes: Vec<String>,
}

pub fn github_repo_candidates(configured: &str) -> Vec<String> {
    let configured = configured.trim().trim_matches('/');
    if configured.is_empty()
        || configured.eq_ignore_ascii_case(GITHUB_REPO)
        || configured.eq_ignore_ascii_case(GITHUB_REPO_AFTER_RENAME)
    {
        return vec![
            GITHUB_REPO.to_string(),
            GITHUB_REPO_AFTER_RENAME.to_string(),
        ];
    }
    vec![configured.to_string()]
}

pub fn relocate_tree(from: &Path, to: &Path) -> RelocateOutcome {
    if !from.exists() {
        return if to.exists() {
            RelocateOutcome::AlreadyAtDestination
        } else {
            RelocateOutcome::Absent
        };
    }
    if paths_equal(from, to) {
        return RelocateOutcome::AlreadyAtDestination;
    }
    if to.exists() {
        if to.is_dir() && dir_is_empty(to) {
            if let Err(err) = fs::remove_dir(to) {
                return RelocateOutcome::FailedLeftIntact {
                    detail: err.to_string(),
                };
            }
        } else if to.is_dir() && from.is_dir() {
            return merge_copy_then_remove(from, to);
        } else {
            return RelocateOutcome::FailedLeftIntact {
                detail: format!("{} already exists", to.display()),
            };
        }
    }
    if let Some(parent) = to.parent() {
        if let Err(err) = fs::create_dir_all(parent) {
            return RelocateOutcome::FailedLeftIntact {
                detail: err.to_string(),
            };
        }
    }
    match fs::rename(from, to) {
        Ok(()) => RelocateOutcome::Renamed,
        Err(rename_err) => match copy_tree(from, to) {
            Ok(()) => {
                if let Err(err) = remove_tree(from) {
                    return RelocateOutcome::FailedLeftIntact {
                        detail: format!(
                            "copied to {} but could not remove the old folder: {err}",
                            to.display()
                        ),
                    };
                }
                RelocateOutcome::Copied
            }
            Err(copy_err) => {
                let _ = remove_tree(to);
                RelocateOutcome::FailedLeftIntact {
                    detail: format!("rename failed ({rename_err}); copy failed ({copy_err})"),
                }
            }
        },
    }
}

pub fn migrate_windows_layout(
    local_app_data: &Path,
    roaming_app_data: &Path,
    desktop: &Path,
) -> MigrationReport {
    let mut report = MigrationReport::default();
    relocate_into(
        &roaming_app_data.join(LEGACY_APP_DIR_NAME),
        &roaming_app_data.join(APP_DIR_NAME),
        &mut report,
        "Windows profile",
    );
    relocate_into(
        &local_app_data.join(LEGACY_APP_DIR_NAME),
        &local_app_data.join(APP_DIR_NAME),
        &mut report,
        "Windows install folder",
    );
    rewrite_ini_if_present(&roaming_app_data.join(APP_DIR_NAME).join("installer.ini"));
    move_shortcut(
        &desktop.join(format!("{LEGACY_APP_NAME}.lnk")),
        &desktop.join(format!("{APP_NAME}.lnk")),
        &mut report,
    );
    let start_dir = roaming_app_data
        .join("Microsoft")
        .join("Windows")
        .join("Start Menu")
        .join("Programs");
    move_shortcut(
        &start_dir.join(format!("{LEGACY_APP_NAME}.lnk")),
        &start_dir.join(format!("{APP_NAME}.lnk")),
        &mut report,
    );
    let pinned = roaming_app_data
        .join("Microsoft")
        .join("Internet Explorer")
        .join("Quick Launch")
        .join("User Pinned")
        .join("TaskBar");
    move_shortcut(
        &pinned.join(format!("{LEGACY_APP_NAME}.lnk")),
        &pinned.join(format!("{APP_NAME}.lnk")),
        &mut report,
    );
    report.migrated = report.migrated
        || roaming_app_data.join(APP_DIR_NAME).is_dir()
            && !roaming_app_data.join(LEGACY_APP_DIR_NAME).exists();
    report
}

pub fn migrate_linux_layout(data_home: &Path, config_home: &Path, home: &Path) -> MigrationReport {
    let mut report = MigrationReport::default();
    relocate_into(
        &config_home.join(LEGACY_APP_DIR_NAME),
        &config_home.join(APP_DIR_NAME),
        &mut report,
        "Linux profile",
    );
    relocate_into(
        &data_home.join(LEGACY_APP_DIR_NAME),
        &data_home.join(APP_DIR_NAME),
        &mut report,
        "Linux install folder",
    );
    rewrite_ini_if_present(&config_home.join(APP_DIR_NAME).join("installer.ini"));
    let _ = fs::remove_file(data_home.join("applications").join("doogle-pro.desktop"));
    let _ = fs::remove_file(home.join("Desktop").join("doogle-pro.desktop"));
    let _ = fs::remove_file(home.join(".local").join("bin").join("doogle-pro"));
    for size in [16, 32, 48, 64, 128, 256, 512] {
        let _ = fs::remove_file(
            data_home
                .join("icons")
                .join("hicolor")
                .join(format!("{size}x{size}"))
                .join("apps")
                .join("doogle-pro.png"),
        );
    }
    let _ = fs::remove_file(
        data_home
            .join("icons")
            .join("hicolor")
            .join("scalable")
            .join("apps")
            .join("doogle-pro.svg"),
    );
    report.migrated = report.migrated
        || config_home.join(APP_DIR_NAME).is_dir() && !config_home.join(LEGACY_APP_DIR_NAME).exists();
    report
}

pub fn rewrite_install_dir(install_dir: &Path) -> PathBuf {
    let text = install_dir.to_string_lossy();
    PathBuf::from(text.replace(LEGACY_APP_DIR_NAME, APP_DIR_NAME))
}

pub fn rewrite_installer_ini(text: &str) -> String {
    text.replace(LEGACY_APP_DIR_NAME, APP_DIR_NAME)
        .replace(LEGACY_APP_NAME, APP_NAME)
}

pub fn existing_windows_data_dir(roaming_app_data: &Path) -> PathBuf {
    let current = roaming_app_data.join(APP_DIR_NAME);
    if current.join("installer.ini").is_file() || current.join("settings.json").is_file() {
        return current;
    }
    let legacy = roaming_app_data.join(LEGACY_APP_DIR_NAME);
    if legacy.is_dir() {
        return legacy;
    }
    current
}

pub fn existing_windows_install_dir(local_app_data: &Path) -> PathBuf {
    let current = local_app_data.join(APP_DIR_NAME);
    if current.join(format!("{APP_EXE_STEM}.exe")).is_file() {
        return current;
    }
    let legacy = local_app_data.join(LEGACY_APP_DIR_NAME);
    if legacy.join(format!("{LEGACY_APP_EXE_STEM}.exe")).is_file() {
        return legacy;
    }
    current
}

pub fn migrate_current_user() -> MigrationReport {
    #[cfg(windows)]
    {
        let local = std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let roaming = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let desktop = std::env::var_os("USERPROFILE")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Desktop");
        migrate_windows_layout(&local, &roaming, &desktop)
    }
    #[cfg(not(windows))]
    {
        let home = dirs::home_dir().unwrap_or_else(|| PathBuf::from("."));
        let data_home = std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| home.join(".local").join("share"));
        let config_home = std::env::var_os("XDG_CONFIG_HOME")
            .map(PathBuf::from)
            .filter(|path| !path.as_os_str().is_empty())
            .unwrap_or_else(|| home.join(".config"));
        migrate_linux_layout(&data_home, &config_home, &home)
    }
}

pub fn old_windows_updater_accepts_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let archive = name.ends_with(".zip") || name.ends_with(".exe");
    if !archive {
        return false;
    }
    let installer = name.contains("dooglepro-installer") || name.contains("doogleprosetup");
    installer && (name.contains("windows") || name.ends_with(".exe"))
}

pub fn old_linux_updater_accepts_asset(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    name.contains("dooglepro-installer")
        && name.contains("linux-x86_64")
        && (name.ends_with(".tar.gz") || name.ends_with(".tgz"))
}

pub fn compat_windows_installer_name(version: &str) -> String {
    format!("DooglePro-Installer-{version}-windows-x64.zip")
}

pub fn compat_linux_installer_name(version: &str) -> String {
    format!("DooglePro-Installer-{version}-linux-x86_64.tar.gz")
}

pub fn windows_installer_name(version: &str) -> String {
    format!("BlenheimPro-{version}-Windows-Installer.zip")
}

pub fn windows_portable_name(version: &str) -> String {
    format!("BlenheimPro-{version}-Windows-Portable.zip")
}

pub fn linux_installer_name(version: &str) -> String {
    format!("BlenheimPro-{version}-Linux-Installer.tar.gz")
}

pub fn linux_portable_name(version: &str) -> String {
    format!("BlenheimPro-{version}-Linux-Portable.tar.gz")
}

pub fn legacy_windows_registry_keys() -> Vec<&'static str> {
    vec![
        r"Software\Microsoft\Windows\CurrentVersion\Uninstall\DooglePro",
        r"Software\Clients\StartMenuInternet\DooglePro",
        r"Software\Classes\DoogleHTML",
    ]
}

pub fn legacy_registered_application_value() -> &'static str {
    LEGACY_APP_NAME
}

fn relocate_into(from: &Path, to: &Path, report: &mut MigrationReport, label: &str) {
    match relocate_tree(from, to) {
        RelocateOutcome::Absent | RelocateOutcome::AlreadyAtDestination => {}
        RelocateOutcome::Renamed => {
            report.migrated = true;
            report.notes.push(format!("Moved the {label}"));
        }
        RelocateOutcome::Copied => {
            report.migrated = true;
            report.used_copy_fallback = true;
            report.notes.push(format!("Copied the {label}"));
        }
        RelocateOutcome::FailedLeftIntact { detail } => {
            report
                .notes
                .push(format!("Left the old {label} in place: {detail}"));
        }
    }
}

fn move_shortcut(from: &Path, to: &Path, report: &mut MigrationReport) {
    if !from.is_file() {
        return;
    }
    if to.exists() {
        let _ = fs::remove_file(from);
        report.migrated = true;
        return;
    }
    match fs::rename(from, to) {
        Ok(()) => {
            report.migrated = true;
            report.notes.push(format!("Renamed {}", to.display()));
        }
        Err(_) => match fs::copy(from, to) {
            Ok(_) => {
                let _ = fs::remove_file(from);
                report.migrated = true;
                report.used_copy_fallback = true;
            }
            Err(err) => report
                .notes
                .push(format!("Could not move {}: {err}", from.display())),
        },
    }
}

fn rewrite_ini_if_present(path: &Path) {
    if let Ok(text) = fs::read_to_string(path) {
        let rewritten = rewrite_installer_ini(&text);
        if rewritten != text {
            let _ = fs::write(path, rewritten);
        }
    }
}

fn merge_copy_then_remove(from: &Path, to: &Path) -> RelocateOutcome {
    match copy_missing(from, to) {
        Ok(()) => {
            if let Err(err) = remove_tree(from) {
                return RelocateOutcome::FailedLeftIntact {
                    detail: format!("merged into {} but left the old folder: {err}", to.display()),
                };
            }
            RelocateOutcome::Copied
        }
        Err(err) => RelocateOutcome::FailedLeftIntact { detail: err },
    }
}

fn copy_missing(from: &Path, to: &Path) -> Result<(), String> {
    fs::create_dir_all(to).map_err(|err| err.to_string())?;
    for entry in fs::read_dir(from).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        let target = to.join(entry.file_name());
        if entry.path().is_dir() {
            copy_missing(&entry.path(), &target)?;
        } else if !target.exists() {
            fs::copy(entry.path(), &target).map_err(|err| err.to_string())?;
        }
    }
    Ok(())
}

fn copy_tree(from: &Path, to: &Path) -> Result<(), String> {
    if from.is_file() {
        if let Some(parent) = to.parent() {
            fs::create_dir_all(parent).map_err(|err| err.to_string())?;
        }
        fs::copy(from, to).map_err(|err| err.to_string())?;
        return Ok(());
    }
    fs::create_dir_all(to).map_err(|err| err.to_string())?;
    for entry in fs::read_dir(from).map_err(|err| err.to_string())? {
        let entry = entry.map_err(|err| err.to_string())?;
        copy_tree(&entry.path(), &to.join(entry.file_name()))?;
    }
    Ok(())
}

fn remove_tree(path: &Path) -> Result<(), String> {
    if path.is_dir() {
        fs::remove_dir_all(path).map_err(|err| err.to_string())
    } else if path.exists() {
        fs::remove_file(path).map_err(|err| err.to_string())
    } else {
        Ok(())
    }
}

fn paths_equal(left: &Path, right: &Path) -> bool {
    left == right
}

fn dir_is_empty(path: &Path) -> bool {
    fs::read_dir(path)
        .map(|mut entries| entries.next().is_none())
        .unwrap_or(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    fn write(path: &Path, body: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, body).unwrap();
    }

    #[test]
    fn github_candidates_cover_the_current_and_future_repo_slugs() {
        let current = github_repo_candidates(GITHUB_REPO);
        assert!(current.iter().any(|repo| repo == GITHUB_REPO));
        assert!(current.iter().any(|repo| repo == GITHUB_REPO_AFTER_RENAME));
        let future = github_repo_candidates(GITHUB_REPO_AFTER_RENAME);
        assert!(future.iter().any(|repo| repo == GITHUB_REPO_AFTER_RENAME));
        let fork = github_repo_candidates("someone/fork");
        assert_eq!(fork, vec!["someone/fork".to_string()]);
    }

    #[test]
    fn relocate_prefers_rename_and_leaves_source_intact_when_copy_would_be_needed() {
        let dir = crate::util::test_dir("rebrand-relocate");
        let from = dir.join("DooglePro");
        let to = dir.join("BlenheimPro");
        write(&from.join("profile").join("Default").join("Bookmarks"), "kept");
        write(&from.join("installer.ini"), "installed_version=1.0.8");
        let outcome = relocate_tree(&from, &to);
        assert_eq!(outcome, RelocateOutcome::Renamed);
        assert!(!from.exists());
        assert_eq!(
            fs::read_to_string(to.join("profile").join("Default").join("Bookmarks")).unwrap(),
            "kept"
        );
        assert_eq!(
            fs::read_to_string(to.join("installer.ini")).unwrap(),
            "installed_version=1.0.8"
        );
    }

    #[test]
    fn windows_layout_from_doogle_1_0_8_moves_profile_install_and_shortcuts() {
        let dir = crate::util::test_dir("rebrand-win");
        let local = dir.join("Local");
        let roaming = dir.join("Roaming");
        let desktop = dir.join("Desktop");
        write(
            &roaming
                .join("DooglePro")
                .join("profile")
                .join("Default")
                .join("Bookmarks"),
            "dean-bookmarks",
        );
        write(
            &roaming
                .join("DooglePro")
                .join("profile")
                .join("Default")
                .join("Login Data"),
            "cookies-and-logins",
        );
        write(
            &roaming.join("DooglePro").join("settings.json"),
            r#"{"clear_feed":true,"theme":"doogle-midnight"}"#,
        );
        write(
            &roaming.join("DooglePro").join("installer.ini"),
            "[installer]\ninstalled_version=1.0.8\ninstall_dir=C:\\Users\\Dean\\AppData\\Local\\DooglePro\n",
        );
        write(
            &roaming
                .join("DooglePro")
                .join("extensions")
                .join("clear-feed")
                .join("manifest.json"),
            "{}",
        );
        write(&local.join("DooglePro").join("DooglePro.exe"), "MZ");
        write(&desktop.join("Doogle Pro.lnk"), "shortcut");
        write(
            &roaming
                .join("Microsoft")
                .join("Windows")
                .join("Start Menu")
                .join("Programs")
                .join("Doogle Pro.lnk"),
            "start",
        );

        let report = migrate_windows_layout(&local, &roaming, &desktop);
        assert!(report.migrated, "{report:?}");
        assert_eq!(
            fs::read_to_string(
                roaming
                    .join("BlenheimPro")
                    .join("profile")
                    .join("Default")
                    .join("Bookmarks")
            )
            .unwrap(),
            "dean-bookmarks"
        );
        assert_eq!(
            fs::read_to_string(
                roaming
                    .join("BlenheimPro")
                    .join("profile")
                    .join("Default")
                    .join("Login Data")
            )
            .unwrap(),
            "cookies-and-logins"
        );
        let settings = fs::read_to_string(roaming.join("BlenheimPro").join("settings.json")).unwrap();
        assert!(settings.contains("\"clear_feed\":true"));
        assert!(roaming
            .join("BlenheimPro")
            .join("extensions")
            .join("clear-feed")
            .join("manifest.json")
            .is_file());
        let ini = fs::read_to_string(roaming.join("BlenheimPro").join("installer.ini")).unwrap();
        assert!(ini.contains("installed_version=1.0.8"));
        assert!(ini.contains("BlenheimPro"));
        assert!(!ini.contains("DooglePro"));
        assert!(local.join("BlenheimPro").join("DooglePro.exe").is_file()
            || local.join("BlenheimPro").join("BlenheimPro.exe").is_file());
        assert!(!roaming.join("DooglePro").exists() || dir_is_empty(&roaming.join("DooglePro")));
        assert!(desktop.join("Blenheim Pro.lnk").is_file());
        assert!(!desktop.join("Doogle Pro.lnk").exists());
        assert!(roaming
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Blenheim Pro.lnk")
            .is_file());
        assert!(!roaming
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs")
            .join("Doogle Pro.lnk")
            .exists());
    }

    #[test]
    fn linux_layout_from_doogle_1_0_8_moves_share_and_config() {
        let dir = crate::util::test_dir("rebrand-linux");
        let home = dir.join("home").join("dean");
        let data_home = home.join(".local").join("share");
        let config_home = home.join(".config");
        write(
            &config_home
                .join("DooglePro")
                .join("profile")
                .join("Default")
                .join("Bookmarks"),
            "mini-pc",
        );
        write(
            &config_home.join("DooglePro").join("installer.ini"),
            "[installer]\ninstalled_version=1.0.8\ninstall_dir=/home/dean/.local/share/DooglePro\n",
        );
        write(&data_home.join("DooglePro").join("DooglePro"), "elf");
        write(
            &data_home.join("applications").join("doogle-pro.desktop"),
            "Name=Doogle Pro\n",
        );
        write(&home.join("Desktop").join("doogle-pro.desktop"), "Name=Doogle Pro\n");
        write(
            &home.join(".local").join("bin").join("doogle-pro"),
            "link",
        );

        let report = migrate_linux_layout(&data_home, &config_home, &home);
        assert!(report.migrated, "{report:?}");
        assert_eq!(
            fs::read_to_string(
                config_home
                    .join("BlenheimPro")
                    .join("profile")
                    .join("Default")
                    .join("Bookmarks")
            )
            .unwrap(),
            "mini-pc"
        );
        let ini = fs::read_to_string(config_home.join("BlenheimPro").join("installer.ini")).unwrap();
        assert!(ini.contains("BlenheimPro"));
        assert!(!ini.contains("DooglePro"));
        assert!(data_home.join("BlenheimPro").is_dir());
        assert!(!config_home.join("DooglePro").exists() || dir_is_empty(&config_home.join("DooglePro")));
        assert!(!data_home.join("applications").join("doogle-pro.desktop").exists());
        assert!(!home.join(".local").join("bin").join("doogle-pro").exists());
    }

    #[test]
    fn failed_relocate_leaves_the_old_profile_untouched() {
        let dir = crate::util::test_dir("rebrand-fail");
        let from = dir.join("DooglePro");
        write(&from.join("Bookmarks"), "safe");
        let blocked = dir.join("not-a-dir");
        fs::write(&blocked, b"file").unwrap();
        let outcome = relocate_tree(&from, &blocked.join("BlenheimPro"));
        match outcome {
            RelocateOutcome::FailedLeftIntact { .. } => {}
            other => panic!("expected fallback, got {other:?}"),
        }
        assert_eq!(fs::read_to_string(from.join("Bookmarks")).unwrap(), "safe");
    }

    #[test]
    fn old_doogle_updaters_accept_the_compat_installer_asset_names() {
        assert!(old_windows_updater_accepts_asset(&compat_windows_installer_name("1.1.0")));
        assert!(old_linux_updater_accepts_asset(&compat_linux_installer_name("1.1.0")));
        assert!(!old_windows_updater_accepts_asset(&windows_installer_name("1.1.0")));
        assert_eq!(
            windows_installer_name("1.1.0"),
            "BlenheimPro-1.1.0-Windows-Installer.zip"
        );
        assert_eq!(
            windows_portable_name("1.1.0"),
            "BlenheimPro-1.1.0-Windows-Portable.zip"
        );
    }

    #[test]
    fn rewrite_install_dir_swaps_the_legacy_folder_name() {
        let rewritten = rewrite_install_dir(Path::new(r"C:\Users\Dean\AppData\Local\DooglePro"));
        assert!(rewritten.to_string_lossy().contains("BlenheimPro"));
        assert!(!rewritten.to_string_lossy().contains("DooglePro"));
        let linux = rewrite_install_dir(Path::new("/home/dean/.local/share/DooglePro"));
        assert!(linux.to_string_lossy().ends_with("BlenheimPro"));
    }

    #[test]
    fn leftover_doogle_registry_keys_are_listed_for_cleanup() {
        let keys = legacy_windows_registry_keys();
        assert!(keys.iter().any(|key| key.contains(r"StartMenuInternet\DooglePro")));
        assert!(keys.iter().any(|key| key.contains("DoogleHTML")));
        assert!(keys.iter().any(|key| key.contains(r"Uninstall\DooglePro")));
        assert_eq!(
            DEFAULT_APPS_SETTINGS_URL,
            "ms-settings:defaultapps?registeredAppUser=Blenheim%20Pro"
        );
    }
}
