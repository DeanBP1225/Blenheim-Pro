//! Extra themes hosted in the GitHub repository `themes/` folder.
//! The Control Center lists that index and installs a theme after a SHA-256 check.
//! Requests are plain GETs. They do not send a profile, settings, or other user data.

use std::fs;
use std::path::Path;

use serde_json::{json, Value};

use crate::checksum::{sha256_hex, verify_sha256};
use crate::fetch::Fetcher;
use crate::themes::{self};

pub const CATALOG_INDEX_PATH: &str = "themes/index.json";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CatalogTheme {
    pub id: String,
    pub name: String,
    pub description: String,
    pub manifest: String,
    pub sha256: String,
}

pub fn catalog_index_urls(configured_repo: &str) -> Vec<String> {
    crate::rebrand::github_repo_candidates(configured_repo)
        .into_iter()
        .map(|repo| format!("https://raw.githubusercontent.com/{repo}/main/{CATALOG_INDEX_PATH}"))
        .collect()
}

pub fn catalog_file_url(index_url: &str, relative: &str) -> Result<String, String> {
    let relative = relative.trim().trim_start_matches('/');
    if relative.is_empty()
        || relative.contains("..")
        || relative.contains('\\')
        || relative.contains('?')
        || relative.contains('#')
    {
        return Err("theme catalog path is not allowed".into());
    }
    let base = index_url
        .rsplit_once('/')
        .map(|(base, _)| base)
        .ok_or_else(|| "theme catalog URL is incomplete".to_string())?;
    Ok(format!("{base}/{relative}"))
}

pub fn parse_catalog_index(text: &str) -> Result<Vec<CatalogTheme>, String> {
    let value: Value = serde_json::from_str(text)
        .map_err(|err| format!("theme index is not valid JSON: {err}"))?;
    let themes = value
        .get("themes")
        .and_then(Value::as_array)
        .ok_or_else(|| "theme index has no themes list".to_string())?;
    let mut parsed = Vec::new();
    for theme in themes {
        let id = theme
            .get("id")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if !themes::theme_id_is_safe(&id) {
            return Err(format!("theme index has an unsafe id: {id}"));
        }
        if themes::parse_theme_id(&id).is_some() {
            return Err(format!("theme index must not replace a built-in theme: {id}"));
        }
        let sha256 = crate::checksum::normalize_sha256(
            theme.get("sha256").and_then(Value::as_str).unwrap_or(""),
        )?;
        let manifest = theme
            .get("manifest")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim()
            .to_string();
        if manifest.is_empty() {
            return Err(format!("theme {id} has no manifest path"));
        }
        parsed.push(CatalogTheme {
            id,
            name: theme
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string(),
            description: theme
                .get("description")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim()
                .to_string(),
            manifest,
            sha256,
        });
    }
    if parsed.is_empty() {
        return Err("theme index is empty".into());
    }
    Ok(parsed)
}

pub fn fetch_catalog(configured_repo: &str, fetcher: &dyn Fetcher) -> Result<Vec<CatalogTheme>, String> {
    let mut last_err = "Could not reach the theme catalog. Check the connection and try again.".to_string();
    let mut reached = false;
    for url in catalog_index_urls(configured_repo) {
        match fetcher.get_text(&url) {
            Ok(body) => {
                reached = true;
                match parse_catalog_index(&body) {
                    Ok(themes) => return Ok(themes),
                    Err(err) => last_err = err,
                }
            }
            Err(err) => {
                last_err = offline_message(&err);
            }
        }
    }
    if reached {
        Err(last_err)
    } else {
        Err(last_err)
    }
}

pub fn install_catalog_theme(
    configured_repo: &str,
    theme_id: &str,
    themes_root: &Path,
    fetcher: &dyn Fetcher,
) -> Result<CatalogTheme, String> {
    if !themes::theme_id_is_safe(theme_id) {
        return Err("unknown theme".into());
    }
    let mut last_err = "Could not reach the theme catalog. Check the connection and try again.".to_string();
    for index_url in catalog_index_urls(configured_repo) {
        let body = match fetcher.get_text(&index_url) {
            Ok(body) => body,
            Err(err) => {
                last_err = offline_message(&err);
                continue;
            }
        };
        let catalog = parse_catalog_index(&body)?;
        let Some(theme) = catalog.into_iter().find(|item| item.id == theme_id) else {
            last_err = "that extra theme is not in the catalog".into();
            continue;
        };
        let file_url = catalog_file_url(&index_url, &theme.manifest)?;
        let manifest_text = fetcher.get_text(&file_url).map_err(|err| offline_message(&err))?;
        verify_sha256(&sha256_hex(manifest_text.as_bytes()), &theme.sha256)?;
        write_verified_theme(themes_root, &theme, &manifest_text)?;
        return Ok(theme);
    }
    Err(last_err)
}

fn write_verified_theme(themes_root: &Path, theme: &CatalogTheme, manifest_text: &str) -> Result<(), String> {
    let value: Value = serde_json::from_str(manifest_text)
        .map_err(|err| format!("theme manifest is not valid JSON: {err}"))?;
    if value.get("theme").is_none() {
        return Err("downloaded file is not a Chromium theme manifest".into());
    }
    let key = value
        .get("key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim();
    if key.is_empty() {
        return Err("extra theme manifest needs a fixed key so its id stays stable".into());
    }
    crate::extid::chromium_id_for_manifest_key(key)
        .ok_or_else(|| "extra theme manifest key is not valid".to_string())?;
    let dir = themes_root.join(&theme.id);
    fs::create_dir_all(&dir).map_err(|err| err.to_string())?;
    crate::util::write_atomic(&dir.join("manifest.json"), manifest_text.as_bytes())?;
    Ok(())
}

pub fn catalog_json(themes: &[CatalogTheme], installed_root: &Path) -> Value {
    json!(themes
        .iter()
        .map(|theme| json!({
            "id": theme.id,
            "name": theme.name,
            "description": theme.description,
            "installed": installed_root.join(&theme.id).join("manifest.json").is_file()
        }))
        .collect::<Vec<_>>())
}

pub fn catalog_user_message() -> &'static str {
    "Extra themes aren't available right now. Try again later."
}

fn offline_message(err: &str) -> String {
    // Keep the curl or checksum detail for the launcher log. The Control Center
    // shows catalog_user_message() instead.
    err.to_string()
}


#[cfg(test)]
mod tests {
    use super::*;
    use crate::fetch::ScriptedFetcher;
    use std::collections::HashMap;

    fn forest_manifest() -> String {
        serde_json::to_string_pretty(&json!({
            "manifest_version": 3,
            "name": "Forest Canopy",
            "version": "1.0.0",
            "description": "Deep forest green.",
            "key": crate::extkeys::THEME_FOREST_CANOPY_KEY,
            "theme": {
                "colors": {
                    "frame": [16, 40, 28],
                    "frame_inactive": [20, 48, 34],
                    "toolbar": [22, 52, 36],
                    "tab_text": [232, 248, 236],
                    "tab_background_text": [186, 224, 196],
                    "bookmark_text": [210, 236, 216],
                    "ntp_background": [12, 32, 22],
                    "ntp_text": [232, 248, 236],
                    "button_background": [72, 160, 104],
                    "omnibox_background": [18, 44, 30],
                    "omnibox_text": [232, 248, 236]
                }
            }
        }))
        .unwrap()
    }

    #[test]
    fn catalog_download_verifies_sha256_and_stays_offline_safe() {
        let manifest = forest_manifest();
        let sha = sha256_hex(manifest.as_bytes());
        let index = format!(
            r#"{{"schema":1,"themes":[{{"id":"forest-canopy","name":"Forest Canopy","description":"Deep forest green.","manifest":"forest-canopy/manifest.json","sha256":"{sha}"}}]}}"#
        );
        let repo = crate::rebrand::GITHUB_REPO;
        let index_url = format!("https://raw.githubusercontent.com/{repo}/main/themes/index.json");
        let file_url = format!("https://raw.githubusercontent.com/{repo}/main/themes/forest-canopy/manifest.json");
        let mut fetcher = ScriptedFetcher {
            texts: HashMap::from([
                (index_url.clone(), index.clone()),
                (file_url.clone(), manifest.clone()),
            ]),
            ..ScriptedFetcher::default()
        };
        let listed = fetch_catalog(repo, &fetcher).unwrap();
        assert_eq!(listed[0].id, "forest-canopy");
        let dir = crate::util::test_dir("theme-catalog");
        let installed = install_catalog_theme(repo, "forest-canopy", &dir, &fetcher).unwrap();
        assert_eq!(installed.sha256, sha);
        let written = fs::read_to_string(dir.join("forest-canopy").join("manifest.json")).unwrap();
        assert_eq!(written, manifest);
        let hits = fetcher.hits.lock().unwrap().clone();
        assert!(hits.iter().all(|hit| hit.starts_with("https://raw.githubusercontent.com/")));
        assert!(hits.iter().all(|hit| !hit.contains('?')));
        assert!(!hits.iter().any(|hit| hit.contains("profile") || hit.contains("settings.json")));

        fetcher.texts.insert(file_url, "tampered".into());
        let err = install_catalog_theme(repo, "forest-canopy", &dir, &fetcher).unwrap_err();
        assert!(err.contains("SHA-256"));
        assert_eq!(
            catalog_user_message(),
            "Extra themes aren't available right now. Try again later."
        );

        let offline = ScriptedFetcher::default();
        let err = fetch_catalog(repo, &offline).unwrap_err();
        assert!(err.contains("no scripted") || err.contains("404") || !err.is_empty());
        let mut missing = ScriptedFetcher::default();
        missing.texts.insert(
            index_url.clone(),
            "download failed (exit code: 22): curl: (22) The requested URL returned error: 404".into(),
        );
        let missing_err = fetch_catalog(repo, &missing).unwrap_err();
        assert!(missing_err.contains("404") || missing_err.contains("theme"));
        let fallback_index = format!(
            "https://raw.githubusercontent.com/{}/main/themes/index.json",
            crate::rebrand::GITHUB_REPO_LEGACY
        );
        let mut fallback = ScriptedFetcher::default();
        fallback.texts.insert(fallback_index, index);
        fallback.texts.insert(
            format!(
                "https://raw.githubusercontent.com/{}/main/themes/forest-canopy/manifest.json",
                crate::rebrand::GITHUB_REPO_LEGACY
            ),
            manifest,
        );
        assert_eq!(fetch_catalog(repo, &fallback).unwrap()[0].id, "forest-canopy");
        assert!(catalog_file_url(&index_url, "../secret").is_err());
    }

    #[test]
    fn shipped_theme_index_matches_the_manifest_hashes() {
        let root = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../themes");
        let index = fs::read_to_string(root.join("index.json")).unwrap();
        let themes = parse_catalog_index(&index).unwrap();
        assert!(themes.len() >= 2);
        for theme in themes {
            let path = root.join(&theme.manifest);
            let bytes = fs::read(&path).unwrap();
            let normalized: Vec<u8> = bytes
                .split(|byte| *byte == b'\r')
                .flat_map(|part| part.iter().copied())
                .collect();
            assert_eq!(sha256_hex(&normalized), theme.sha256, "{}", theme.id);
            let value: Value = serde_json::from_slice(&bytes).unwrap();
            let key = value["key"].as_str().unwrap();
            assert_eq!(
                crate::extkeys::theme_key(&theme.id),
                Some(key),
                "{} key must stay fixed",
                theme.id
            );
            let loaded = crate::themes::load_installed_theme(path.parent().unwrap(), &theme.id).unwrap();
            assert!(
                value["theme"]["colors"].get("toolbar_button_icon").is_some(),
                "{} needs a toolbar button icon color",
                theme.id
            );
            for (label, foreground, background) in crate::themes::theme_contrast_pairs(&loaded.colors) {
                let minimum = if label == "toolbar button icon on toolbar" {
                    3.0
                } else {
                    4.5
                };
                let ratio = crate::themes::contrast_ratio(foreground, background);
                assert!(ratio + 0.01 >= minimum, "{} {label} {ratio:.2}", theme.id);
            }
        }
    }
}
