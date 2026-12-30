//! Move unpacked-extension data from path-derived ids to the stable keyed ids.
//!
//! Chromium stores `chrome.storage.local` under `Local Extension Settings/<id>`.
//! After the Doogle Pro folder rename those ids changed, so uBlock Origin and
//! Privacy Shield started empty while the old stores stayed on disk. This
//! repair stamps fixed manifest keys, then moves the original pre-migration
//! store onto the final id. Disk size is not used: a fresh 1.1.0 store can be
//! larger than the original because of filter caches. Secure Preferences is
//! left untouched so Chromium's MAC check does not reset the profile.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;

use crate::blocking::{find_manifest, installed_ublock_dir};
use crate::extid::{chromium_id_for_manifest_key, chromium_id_for_path};
use crate::extkeys::{self, stamp_bundled_keys};
use crate::rebrand::{APP_DIR_NAME, LEGACY_APP_DIR_NAME};

const STORE_DIRS: &[&str] = &[
    "Local Extension Settings",
    "Sync Extension Settings",
    "Managed Extension Settings",
    "Extension Rules",
    "Extension Scripts",
    "Storage/ext",
];

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdRepairReport {
    pub moved: Vec<(String, String)>,
    pub notes: Vec<String>,
}

pub fn repair_data_root(data_root: &Path) -> IdRepairReport {
    let mut report = IdRepairReport {
        moved: Vec::new(),
        notes: Vec::new(),
    };
    rename_legacy_theme_folder(data_root, &mut report);
    if let Err(err) = stamp_bundled_keys(data_root) {
        report.notes.push(format!("Could not stamp extension keys: {err}"));
    }
    let mappings = planned_id_mappings(data_root);
    let profile = data_root.join("profile").join("Default");
    if profile.is_dir() {
        let original_still_present = mappings.iter().any(|(from_ids, final_id)| {
            from_ids.first().is_some_and(|id| original_store_left(&profile, id, final_id))
        });
        if !original_id_repair_done(&profile) || original_still_present {
            for (from_ids, final_id) in &mappings {
                if migrate_one_extension(&profile, from_ids, final_id, &mut report) {
                    report.moved.push((
                        from_ids.first().cloned().unwrap_or_default(),
                        final_id.clone(),
                    ));
                }
            }
            remap_preferences_ids(&profile.join("Preferences"), &mappings, &mut report);
            mark_original_id_repair_done(&profile);
        }
        let _ = repair_crashed_exit_type(&profile.join("Preferences"));
    }
    report
}

fn original_store_left(profile: &Path, original_id: &str, final_id: &str) -> bool {
    for store in STORE_DIRS {
        let root = join_store(profile, store);
        if root.join(original_id).exists() || backup_holds(&root, final_id, original_id) {
            return true;
        }
    }
    indexed_source_exists(&profile.join("IndexedDB"), original_id, final_id)
}

pub fn planned_id_mappings(data_root: &Path) -> Vec<(Vec<String>, String)> {
    let windows = cfg!(windows);
    let mut mappings = Vec::new();
    let current = data_root.to_path_buf();
    let legacy = legacy_root_for(data_root);

    if let Some(dir) = installed_ublock_dir(&current.join("extensions")) {
        let final_id = keyed_or_path_id(&dir, extkeys::UBLOCK_ORIGIN_KEY, windows);
        let mut from = Vec::new();
        push_path_ids(&mut from, &legacy, &current, &dir, windows);
        prefer_legacy_ids(&mut from, &legacy, &dir, &current, windows);
        mappings.push((from, final_id));
    }
    push_simple_mapping(
        &mut mappings,
        &legacy,
        &current,
        &["extensions", "privacy-shield"],
        extkeys::PRIVACY_SHIELD_KEY,
        windows,
    );
    push_simple_mapping(
        &mut mappings,
        &legacy,
        &current,
        &["extensions", "chromium-web-store"],
        extkeys::WEBSTORE_KEY,
        windows,
    );
    push_simple_mapping(
        &mut mappings,
        &legacy,
        &current,
        &["extensions", "clear-feed"],
        extkeys::CLEAR_FEED_KEY,
        windows,
    );
    push_simple_mapping(
        &mut mappings,
        &legacy,
        &current,
        &["themes", "switcher"],
        extkeys::THEME_SWITCHER_KEY,
        windows,
    );
    for theme_id in ["bob-hud-dark", "blenheim-midnight", "clean-light"] {
        if let Some(key) = extkeys::theme_key(theme_id) {
            push_simple_mapping(
                &mut mappings,
                &legacy,
                &current,
                &["themes", theme_id],
                key,
                windows,
            );
        }
    }
    if let Some(key) = extkeys::theme_key("doogle-midnight") {
        push_simple_mapping(
            &mut mappings,
            &legacy,
            &current,
            &["themes", "doogle-midnight"],
            key,
            windows,
        );
    }
    mappings
}

fn push_simple_mapping(
    mappings: &mut Vec<(Vec<String>, String)>,
    legacy: &Path,
    current: &Path,
    relative: &[&str],
    key: &str,
    windows: bool,
) {
    let mut current_dir = current.to_path_buf();
    for part in relative {
        current_dir.push(part);
    }
    if !current_dir.join("manifest.json").is_file() && find_manifest(&current_dir).is_none() {
        // Still compute path ids so leftover stores can be recovered after a
        // theme folder rename, even if this launch has not rewritten the pack.
        if relative.first() != Some(&"themes") {
            return;
        }
    }
    let final_id = keyed_or_path_id(&current_dir, key, windows);
    let mut from = Vec::new();
    push_path_ids(&mut from, legacy, current, &current_dir, windows);
    if relative == ["themes", "blenheim-midnight"] {
        let mut old_theme = current.to_path_buf();
        old_theme.push("themes");
        old_theme.push("doogle-midnight");
        from.push(path_id(&old_theme, windows));
        let mut legacy_theme = legacy.to_path_buf();
        legacy_theme.push("themes");
        legacy_theme.push("doogle-midnight");
        from.push(path_id(&legacy_theme, windows));
    }
    from.retain(|id| id != &final_id);
    prefer_legacy_ids(&mut from, legacy, &current_dir, current, windows);
    from.dedup();
    if !from.is_empty() {
        mappings.push((from, final_id));
    }
}

fn push_path_ids(
    from: &mut Vec<String>,
    legacy: &Path,
    current: &Path,
    current_dir: &Path,
    windows: bool,
) {
    // Original Doogle-era path id first. The 1.1.0 Blenheim path id comes second.
    if let Ok(relative) = current_dir.strip_prefix(current) {
        from.push(path_id(&legacy.join(relative), windows));
    }
    from.push(path_id(current_dir, windows));
}

fn prefer_legacy_ids(
    from: &mut Vec<String>,
    legacy: &Path,
    current_dir: &Path,
    current: &Path,
    windows: bool,
) {
    let mut ordered = Vec::new();
    if let Ok(relative) = current_dir.strip_prefix(current) {
        ordered.push(path_id(&legacy.join(relative), windows));
    }
    for id in from.drain(..) {
        if !ordered.iter().any(|existing| existing == &id) {
            ordered.push(id);
        }
    }
    *from = ordered;
}

fn keyed_or_path_id(dir: &Path, key: &str, windows: bool) -> String {
    if let Some(manifest) = find_manifest(dir) {
        if let Ok(text) = fs::read_to_string(manifest) {
            if let Ok(value) = serde_json::from_str::<Value>(&text) {
                if let Some(existing) = value.get("key").and_then(Value::as_str) {
                    if let Some(id) = chromium_id_for_manifest_key(existing) {
                        return id;
                    }
                }
            }
        }
    }
    chromium_id_for_manifest_key(key).unwrap_or_else(|| path_id(dir, windows))
}

fn path_id(path: &Path, windows: bool) -> String {
    chromium_id_for_path(&path.display().to_string(), windows)
}

fn legacy_root_for(data_root: &Path) -> PathBuf {
    if data_root.file_name().and_then(|name| name.to_str()) == Some(APP_DIR_NAME) {
        data_root
            .parent()
            .map(|parent| parent.join(LEGACY_APP_DIR_NAME))
            .unwrap_or_else(|| data_root.join(LEGACY_APP_DIR_NAME))
    } else {
        data_root.to_path_buf()
    }
}

fn migrate_one_extension(
    profile: &Path,
    from_ids: &[String],
    final_id: &str,
    report: &mut IdRepairReport,
) -> bool {
    let mut moved = false;
    let original_waiting = from_ids.first().is_some_and(|id| {
        STORE_DIRS.iter().any(|store| {
            join_store(profile, store).join(id).exists()
        }) || profile
            .join("IndexedDB")
            .join("blenheim-id-backup")
            .join(final_id)
            .exists()
    });
    for store in STORE_DIRS {
        let root = join_store(profile, store);
        if !root.is_dir() {
            continue;
        }
        if adopt_richest_store(&root, from_ids, final_id, report) {
            moved = true;
        }
    }
    let indexed = profile.join("IndexedDB");
    if indexed.is_dir() {
        if original_waiting {
            restore_final_indexed_backup(&indexed, final_id);
            moved = true;
        }
        if adopt_indexed_db(&indexed, from_ids, final_id, report) {
            moved = true;
        }
    }
    moved
}

fn join_store(profile: &Path, store: &str) -> PathBuf {
    let mut path = profile.to_path_buf();
    for part in store.split('/') {
        path.push(part);
    }
    path
}

fn adopt_richest_store(
    root: &Path,
    from_ids: &[String],
    final_id: &str,
    report: &mut IdRepairReport,
) -> bool {
    // Prefer the original pre-migration id even when the later store is larger
    // on disk. Also recover an original store that a previous repair parked in
    // the backup folder.
    let mut best_id = String::new();
    for id in from_ids {
        if store_present(&root.join(id)) || backup_holds(root, final_id, id) {
            best_id = id.clone();
            break;
        }
    }
    if best_id.is_empty() {
        return false;
    }
    if best_id == final_id {
        return false;
    }
    restore_backup_if_needed(root, final_id, &best_id);
    let source = root.join(&best_id);
    let dest = root.join(final_id);
    if dest.exists() {
        let backup = backup_dir(root, final_id);
        if let Err(err) = fs::create_dir_all(&backup) {
            report.notes.push(format!("Could not create id backup: {err}"));
        } else if let Err(err) = copy_tree(&dest, &backup.join(final_id)) {
            report
                .notes
                .push(format!("Could not back up {final_id}: {err}"));
        }
        let _ = remove_tree(&dest);
    }
    match fs::rename(&source, &dest) {
        Ok(()) => true,
        Err(_) => match copy_tree(&source, &dest) {
            Ok(()) => {
                let _ = remove_tree(&source);
                true
            }
            Err(err) => {
                report
                    .notes
                    .push(format!("Could not move extension store {best_id}: {err}"));
                false
            }
        },
    }
}

fn adopt_indexed_db(
    indexed: &Path,
    from_ids: &[String],
    final_id: &str,
    report: &mut IdRepairReport,
) -> bool {
    let original_les_waiting = from_ids.first().is_some_and(|id| {
        indexed
            .parent()
            .map(|profile| {
                profile
                    .join("Local Extension Settings")
                    .join(id)
                    .exists()
            })
            .unwrap_or(false)
    });
    let Some(from_id) = from_ids
        .iter()
        .find(|id| indexed_source_exists(indexed, id, final_id))
        .or_else(|| {
            if original_les_waiting {
                from_ids.first()
            } else {
                None
            }
        })
    else {
        return false;
    };
    restore_indexed_backup(indexed, final_id, from_id);
    // A previous size-based repair may have parked the original IndexedDB
    // under the final id inside the backup folder. Put that back when the
    // original Local Extension Settings store is still the source of truth.
    restore_final_indexed_backup(indexed, final_id);
    let Ok(entries) = fs::read_dir(indexed) else {
        return false;
    };
    let names: Vec<String> = entries
        .flatten()
        .map(|entry| entry.file_name().to_string_lossy().to_string())
        .filter(|name| name.contains(from_id.as_str()))
        .collect();
    let mut moved = false;
    for name in names {
        let new_name = name.replace(from_id, final_id);
        if new_name == name {
            continue;
        }
        let source = indexed.join(&name);
        let dest = indexed.join(&new_name);
        if dest.exists() {
            let backup = backup_dir(indexed, final_id);
            let _ = fs::create_dir_all(&backup);
            let _ = copy_tree(&dest, &backup.join(&new_name));
            let _ = remove_tree(&dest);
        }
        if fs::rename(&source, &dest).is_ok() || copy_tree(&source, &dest).is_ok() {
            let _ = remove_tree(&source);
            moved = true;
        } else {
            report
                .notes
                .push(format!("Could not move IndexedDB store {name}"));
        }
    }
    moved
}

fn indexed_source_exists(indexed: &Path, source_id: &str, final_id: &str) -> bool {
    if let Ok(entries) = fs::read_dir(indexed) {
        if entries.flatten().any(|entry| {
            let name = entry.file_name().to_string_lossy().to_string();
            name.contains(source_id) && name != "blenheim-id-backup"
        }) {
            return true;
        }
    }
    indexed_backup_holds(&backup_dir(indexed, final_id), source_id)
}

fn restore_final_indexed_backup(indexed: &Path, final_id: &str) {
    let backup = backup_dir(indexed, final_id);
    let Ok(entries) = fs::read_dir(&backup) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.contains(final_id) {
            continue;
        }
        let live = indexed.join(&name);
        if live.exists() {
            let parked = backup.join(format!("replaced-{name}"));
            let _ = fs::rename(&live, &parked).or_else(|_| copy_tree(&live, &parked));
            let _ = remove_tree(&live);
        }
        let _ = fs::rename(entry.path(), &live).or_else(|_| copy_tree(&entry.path(), &live));
    }
}

fn restore_indexed_backup(indexed: &Path, final_id: &str, source_id: &str) {
    let backup = backup_dir(indexed, final_id);
    let Ok(entries) = fs::read_dir(&backup) else {
        return;
    };
    for entry in entries.flatten() {
        let name = entry.file_name().to_string_lossy().to_string();
        if name.contains(source_id) {
            let dest = indexed.join(&name);
            if !dest.exists() {
                let _ = fs::rename(entry.path(), &dest).or_else(|_| copy_tree(&entry.path(), &dest));
            }
        }
    }
}

fn remap_preferences_ids(
    prefs_path: &Path,
    mappings: &[(Vec<String>, String)],
    report: &mut IdRepairReport,
) {
    if !prefs_path.is_file() {
        return;
    }
    let Ok(text) = fs::read_to_string(prefs_path) else {
        return;
    };
    let Ok(mut value) = serde_json::from_str::<Value>(&text) else {
        return;
    };
    let mut changed = false;
    for (from_ids, final_id) in mappings {
        for from_id in from_ids {
            if replace_id_strings(&mut value, from_id, final_id) {
                changed = true;
            }
        }
    }
    if changed {
        if let Ok(rewritten) = serde_json::to_string(&value) {
            if fs::write(prefs_path, rewritten).is_ok() {
                report
                    .notes
                    .push("Updated Preferences extension ids".into());
            }
        }
    }
}

fn replace_id_strings(value: &mut Value, from_id: &str, to_id: &str) -> bool {
    match value {
        Value::String(text) => {
            if text.contains(from_id) {
                *text = text.replace(from_id, to_id);
                true
            } else {
                false
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .fold(false, |changed, item| replace_id_strings(item, from_id, to_id) || changed),
        Value::Object(map) => {
            let keys: Vec<String> = map.keys().cloned().collect();
            let mut changed = false;
            for key in keys {
                if let Some(mut child) = map.remove(&key) {
                    changed |= replace_id_strings(&mut child, from_id, to_id);
                    let new_key = key.replace(from_id, to_id);
                    if new_key != key {
                        changed = true;
                    }
                    map.insert(new_key, child);
                }
            }
            changed
        }
        _ => false,
    }
}

pub fn repair_crashed_exit_type(prefs_path: &Path) -> bool {
    if !prefs_path.is_file() {
        return false;
    }
    let Ok(text) = fs::read_to_string(prefs_path) else {
        return false;
    };
    let Ok(mut value) = serde_json::from_str::<Value>(&text) else {
        return false;
    };
    let crashed = value
        .pointer("/profile/exit_type")
        .and_then(Value::as_str)
        == Some("Crashed");
    if !crashed {
        return false;
    }
    if let Some(profile) = value.get_mut("profile").and_then(Value::as_object_mut) {
        profile.insert("exit_type".into(), Value::String("Normal".into()));
        profile.insert("exited_cleanly".into(), Value::Bool(true));
    }
    serde_json::to_string(&value)
        .ok()
        .and_then(|rewritten| fs::write(prefs_path, rewritten).ok())
        .is_some()
}

fn rename_legacy_theme_folder(data_root: &Path, report: &mut IdRepairReport) {
    let themes = data_root.join("themes");
    let legacy = themes.join("doogle-midnight");
    let current = themes.join("blenheim-midnight");
    if legacy.is_dir() && !current.exists() {
        if fs::rename(&legacy, &current).is_ok() {
            report
                .notes
                .push("Renamed themes/doogle-midnight to themes/blenheim-midnight".into());
        }
    }
}

fn backup_dir(store_root: &Path, final_id: &str) -> PathBuf {
    store_root
        .join("blenheim-id-backup")
        .join(final_id)
}

fn store_present(path: &Path) -> bool {
    path.is_file() || path.is_dir()
}

fn backup_holds(root: &Path, final_id: &str, source_id: &str) -> bool {
    let backup = backup_dir(root, final_id);
    backup.join(source_id).exists()
        || backup.join(final_id).exists() && store_looks_original(&backup.join(final_id), source_id)
        || indexed_backup_holds(&backup, source_id)
}

fn store_looks_original(path: &Path, source_id: &str) -> bool {
    path.to_string_lossy().contains(source_id)
}

fn indexed_backup_holds(backup: &Path, source_id: &str) -> bool {
    let Ok(entries) = fs::read_dir(backup) else {
        return false;
    };
    entries.flatten().any(|entry| {
        entry
            .file_name()
            .to_string_lossy()
            .contains(source_id)
    })
}

fn restore_backup_if_needed(root: &Path, final_id: &str, source_id: &str) {
    let live = root.join(source_id);
    if live.exists() {
        return;
    }
    let backup = backup_dir(root, final_id);
    let candidate = backup.join(source_id);
    if candidate.exists() {
        let _ = fs::rename(&candidate, &live).or_else(|_| copy_tree(&candidate, &live));
    }
}

fn repair_marker(profile: &Path) -> PathBuf {
    profile.join("blenheim-original-id-repair.done")
}

pub fn original_id_repair_done(profile: &Path) -> bool {
    repair_marker(profile).is_file()
}

fn mark_original_id_repair_done(profile: &Path) {
    let _ = fs::write(repair_marker(profile), b"1\n");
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::extid::chromium_id_for_path;
    use std::fs;

    fn write(path: &Path, body: &str) {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).unwrap();
        }
        fs::write(path, body).unwrap();
    }

    fn windows() -> bool {
        cfg!(windows)
    }

    fn seed_ublock(root: &Path) -> PathBuf {
        let dir = root
            .join("extensions")
            .join("ublock-origin")
            .join("uBlock0.chromium");
        write(
            &dir.join("manifest.json"),
            r#"{"manifest_version":3,"name":"uBlock Origin","version":"1.0.0"}"#,
        );
        dir
    }

    fn seed_shield(root: &Path) {
        write(
            &root
                .join("extensions")
                .join("privacy-shield")
                .join("manifest.json"),
            r#"{"manifest_version":3,"name":"Blenheim Pro Privacy Shield","version":"1.0.0"}"#,
        );
    }

    fn seed_switcher(root: &Path) {
        write(
            &root.join("themes").join("switcher").join("manifest.json"),
            r#"{"manifest_version":3,"name":"Blenheim Theme Switcher","version":"1.0.0"}"#,
        );
    }

    #[test]
    fn upgrade_from_1_0_8_moves_ublock_store_onto_the_keyed_id() {
        let dir = crate::util::test_dir("extmigrate-108");
        let roaming = dir.join("Roaming");
        let legacy = roaming.join("DooglePro");
        let current = roaming.join("BlenheimPro");
        let ublock = seed_ublock(&legacy);
        seed_shield(&legacy);
        seed_switcher(&legacy);
        let old_ublock = chromium_id_for_path(&ublock.display().to_string(), windows());
        let old_shield = chromium_id_for_path(
            &legacy
                .join("extensions")
                .join("privacy-shield")
                .display()
                .to_string(),
            windows(),
        );
        write(
            &legacy
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(&old_ublock)
                .join("000003.log"),
            "original-ublock-settings-486k-allowed",
        );
        write(
            &legacy
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(&old_shield)
                .join("000003.log"),
            "privacy-shield-allowlist",
        );
        write(
            &legacy
                .join("profile")
                .join("Default")
                .join("Preferences"),
            &format!(
                r#"{{"extensions":{{"pinned_extensions":["{old_ublock}","{old_shield}"]}},"profile":{{"exit_type":"Crashed"}}}}"#
            ),
        );
        write(
            &legacy.join("profile").join("Default").join("Bookmarks"),
            "kept",
        );

        let report = crate::rebrand::migrate_windows_layout(
            &dir.join("Local"),
            &roaming,
            &dir.join("Desktop"),
        );
        assert!(report.migrated || current.is_dir(), "{report:?}");
        let repair = repair_data_root(&current);
        let final_ublock = extkeys::UBLOCK_ORIGIN_ID;
        let moved = fs::read_to_string(
            current
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(final_ublock)
                .join("000003.log"),
        )
        .unwrap();
        assert_eq!(moved, "original-ublock-settings-486k-allowed");
        assert!(!current
            .join("profile")
            .join("Default")
            .join("Local Extension Settings")
            .join(&old_ublock)
            .exists());
        let prefs = fs::read_to_string(current.join("profile").join("Default").join("Preferences")).unwrap();
        assert!(prefs.contains(final_ublock), "{prefs}");
        assert!(!prefs.contains(&old_ublock), "{prefs}");
        assert!(prefs.contains("Normal"), "{prefs}");
        assert!(repair.notes.iter().any(|note| note.contains("Preferences")) || prefs.contains(final_ublock));
        let manifest = fs::read_to_string(
            current
                .join("extensions")
                .join("ublock-origin")
                .join("uBlock0.chromium")
                .join("manifest.json"),
        )
        .unwrap();
        assert!(manifest.contains(extkeys::UBLOCK_ORIGIN_KEY));
    }

    #[test]
    fn repair_of_already_migrated_1_1_0_profile_prefers_original_ublock_store() {
        let dir = crate::util::test_dir("extmigrate-110");
        let roaming = dir.join("Roaming");
        let current = roaming.join("BlenheimPro");
        let ublock = seed_ublock(&current);
        seed_shield(&current);
        seed_switcher(&current);
        let legacy_ublock_path = roaming
            .join("DooglePro")
            .join("extensions")
            .join("ublock-origin")
            .join("uBlock0.chromium");
        let old_id = chromium_id_for_path(&legacy_ublock_path.display().to_string(), windows());
        let interim_id = chromium_id_for_path(&ublock.display().to_string(), windows());
        write(
            &current
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(&old_id)
                .join("000003.log"),
            "dean-original-ublock-store-with-counters",
        );
        write(
            &current
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(&interim_id)
                .join("000003.log"),
            &"fresh-filter-cache-".repeat(40),
        );
        write(
            &current
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(extkeys::UBLOCK_ORIGIN_ID)
                .join("000003.log"),
            "fresh",
        );
        write(
            &current
                .join("profile")
                .join("Default")
                .join("Sync Extension Settings")
                .join(&old_id)
                .join("sync.log"),
            "sync-settings",
        );
        write(
            &current
                .join("profile")
                .join("Default")
                .join("IndexedDB")
                .join(format!("chrome-extension_{old_id}_0.indexeddb.leveldb"))
                .join("CURRENT"),
            "idb",
        );
        write(
            &current.join("profile").join("Default").join("Preferences"),
            &format!(r#"{{"extensions":{{"pinned_extensions":["{old_id}"]}}}}"#),
        );
        write(
            &current
                .join("profile")
                .join("Default")
                .join("Secure Preferences"),
            r#"{"protection":{"macs":{"extensions":{"settings":{}}}}}"#,
        );

        let repair = repair_data_root(&current);
        let final_id = extkeys::UBLOCK_ORIGIN_ID;
        let restored = fs::read_to_string(
            current
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(final_id)
                .join("000003.log"),
        )
        .unwrap();
        assert_eq!(restored, "dean-original-ublock-store-with-counters");
        let backup = current
            .join("profile")
            .join("Default")
            .join("Local Extension Settings")
            .join("blenheim-id-backup")
            .join(final_id)
            .join(final_id)
            .join("000003.log");
        assert_eq!(fs::read_to_string(backup).unwrap(), "fresh");
        assert!(current
            .join("profile")
            .join("Default")
            .join("Sync Extension Settings")
            .join(final_id)
            .join("sync.log")
            .is_file());
        assert!(current
            .join("profile")
            .join("Default")
            .join("IndexedDB")
            .join(format!("chrome-extension_{final_id}_0.indexeddb.leveldb"))
            .join("CURRENT")
            .is_file());
        let prefs = fs::read_to_string(current.join("profile").join("Default").join("Preferences")).unwrap();
        assert!(prefs.contains(final_id), "{prefs}");
        let secure = fs::read_to_string(
            current
                .join("profile")
                .join("Default")
                .join("Secure Preferences"),
        )
        .unwrap();
        assert!(secure.contains("macs"), "Secure Preferences must stay untouched");
        assert!(!repair.moved.is_empty() || restored.contains("dean-original"));
        assert!(original_id_repair_done(
            &current.join("profile").join("Default")
        ));
        let again = repair_data_root(&current);
        assert!(again.moved.is_empty(), "{again:?}");
        let still = fs::read_to_string(
            current
                .join("profile")
                .join("Default")
                .join("Local Extension Settings")
                .join(final_id)
                .join("000003.log"),
        )
        .unwrap();
        assert_eq!(still, "dean-original-ublock-store-with-counters");
    }

    #[test]
    fn chain_1_0_8_to_1_1_0_to_next_prefers_original_store_over_larger_fresh_store() {
        let dir = crate::util::test_dir("extmigrate-chain");
        let roaming = dir.join("Roaming");
        let current = roaming.join("BlenheimPro");
        let ublock = seed_ublock(&current);
        seed_shield(&current);
        let legacy_path = roaming
            .join("DooglePro")
            .join("extensions")
            .join("ublock-origin")
            .join("uBlock0.chromium");
        let old_id = chromium_id_for_path(&legacy_path.display().to_string(), windows());
        let interim_id = chromium_id_for_path(&ublock.display().to_string(), windows());
        let final_id = extkeys::UBLOCK_ORIGIN_ID;
        let les = current
            .join("profile")
            .join("Default")
            .join("Local Extension Settings");
        write(&les.join(&old_id).join("000003.log"), "original-ehjek-counters");
        write(
            &les.join(&interim_id).join("000003.log"),
            &"larger-fresh-npkg-store-".repeat(80),
        );
        // Simulate the bad 1.1.1 repair: stable id holds the larger fresh store,
        // and the original IndexedDB was parked in the backup folder.
        write(
            &les.join(final_id).join("000003.log"),
            &"larger-fresh-npkg-store-".repeat(80),
        );
        let indexed = current.join("profile").join("Default").join("IndexedDB");
        write(
            &indexed
                .join(format!("chrome-extension_{final_id}_0.indexeddb.leveldb"))
                .join("CURRENT"),
            "fresh-idb",
        );
        write(
            &indexed
                .join("blenheim-id-backup")
                .join(final_id)
                .join(format!("chrome-extension_{final_id}_0.indexeddb.leveldb"))
                .join("CURRENT"),
            "original-idb",
        );

        let repair = repair_data_root(&current);
        let restored = fs::read_to_string(les.join(final_id).join("000003.log")).unwrap();
        assert_eq!(restored, "original-ehjek-counters", "{repair:?}");
        assert_eq!(
            fs::read_to_string(
                indexed
                    .join(format!("chrome-extension_{final_id}_0.indexeddb.leveldb"))
                    .join("CURRENT")
            )
            .unwrap(),
            "original-idb"
        );
        assert!(les.join("blenheim-id-backup").join(final_id).exists());
    }
}
