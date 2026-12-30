//! Chromium theme packs installed as unpacked extensions.

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{json, Value};

use crate::util::write_json;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ThemeId {
    BobHudDark,
    BlenheimMidnight,
    CleanLight,
    BlenheimChestnut,
    HighContrast,
    RosePink,
    Lavender,
    PeachCoral,
    MintPastel,
    RoseGold,
    RichPurple,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub frame: Rgb,
    pub frame_inactive: Rgb,
    pub toolbar: Rgb,
    pub tab_text: Rgb,
    pub tab_background_text: Rgb,
    pub bookmark_text: Rgb,
    pub toolbar_button_icon: Rgb,
    pub ntp_background: Rgb,
    pub ntp_text: Rgb,
    pub button_background: Rgb,
    pub omnibox_background: Rgb,
    pub omnibox_text: Rgb,
}

#[derive(Debug, Clone, Copy)]
pub struct ThemePack {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub colors: ThemeColors,
}

#[derive(Debug, Clone)]
pub struct InstalledTheme {
    pub id: String,
    pub name: String,
    pub description: String,
    pub colors: ThemeColors,
    pub extra: bool,
}

pub fn parse_theme_id(value: &str) -> Option<ThemeId> {
    match value.trim() {
        "bob-hud-dark" => Some(ThemeId::BobHudDark),
        "blenheim-midnight" | "doogle-midnight" => Some(ThemeId::BlenheimMidnight),
        "clean-light" => Some(ThemeId::CleanLight),
        "blenheim-chestnut" => Some(ThemeId::BlenheimChestnut),
        "high-contrast" => Some(ThemeId::HighContrast),
        "rose-pink" => Some(ThemeId::RosePink),
        "lavender" => Some(ThemeId::Lavender),
        "peach-coral" => Some(ThemeId::PeachCoral),
        "mint-pastel" => Some(ThemeId::MintPastel),
        "rose-gold" => Some(ThemeId::RoseGold),
        "rich-purple" => Some(ThemeId::RichPurple),
        _ => None,
    }
}

pub fn theme_by_id(id: ThemeId) -> &'static ThemePack {
    builtin_themes()
        .iter()
        .find(|theme| parse_theme_id(theme.id) == Some(id))
        .expect("built-in theme")
}

pub fn builtin_themes() -> &'static [ThemePack] {
    &BUILTIN_THEMES
}

pub fn builtin_theme_ids() -> Vec<&'static str> {
    builtin_themes().iter().map(|theme| theme.id).collect()
}

const fn rgb(r: u8, g: u8, b: u8) -> Rgb {
    Rgb(r, g, b)
}

static BUILTIN_THEMES: [ThemePack; 11] = [
    ThemePack {
        id: "bob-hud-dark",
        name: "BOB HUD Dark",
        description: "Dark slate and navy with crisp cyan accents.",
        colors: ThemeColors {
            frame: rgb(11, 18, 32),
            frame_inactive: rgb(15, 23, 42),
            toolbar: rgb(17, 24, 39),
            tab_text: rgb(240, 249, 255),
            tab_background_text: rgb(165, 243, 252),
            bookmark_text: rgb(165, 243, 252),
            toolbar_button_icon: rgb(240, 249, 255),
            ntp_background: rgb(7, 11, 20),
            ntp_text: rgb(224, 242, 254),
            button_background: rgb(72, 118, 128),
            omnibox_background: rgb(15, 23, 42),
            omnibox_text: rgb(240, 249, 255),
        },
    },
    ThemePack {
        id: "blenheim-midnight",
        name: "Blenheim Midnight",
        description: "Deep charcoal and indigo.",
        colors: ThemeColors {
            frame: rgb(18, 16, 32),
            frame_inactive: rgb(22, 18, 42),
            toolbar: rgb(26, 23, 48),
            tab_text: rgb(224, 231, 255),
            tab_background_text: rgb(165, 180, 252),
            bookmark_text: rgb(199, 210, 254),
            toolbar_button_icon: rgb(224, 231, 255),
            ntp_background: rgb(12, 10, 22),
            ntp_text: rgb(224, 231, 255),
            button_background: rgb(129, 140, 248),
            omnibox_background: rgb(22, 18, 42),
            omnibox_text: rgb(224, 231, 255),
        },
    },
    ThemePack {
        id: "clean-light",
        name: "Clean Light",
        description: "Minimal light chrome with a crisp teal accent.",
        colors: ThemeColors {
            frame: rgb(244, 246, 248),
            frame_inactive: rgb(232, 236, 240),
            toolbar: rgb(255, 255, 255),
            tab_text: rgb(17, 24, 39),
            tab_background_text: rgb(71, 85, 105),
            bookmark_text: rgb(15, 23, 42),
            toolbar_button_icon: rgb(17, 24, 39),
            ntp_background: rgb(248, 250, 252),
            ntp_text: rgb(15, 23, 42),
            button_background: rgb(15, 118, 110),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(15, 23, 42),
        },
    },
    ThemePack {
        id: "blenheim-chestnut",
        name: "Blenheim Chestnut",
        description: "Chestnut frame with warm cream toolbar and new tab page.",
        colors: ThemeColors {
            frame: rgb(92, 48, 32),
            frame_inactive: rgb(110, 62, 42),
            toolbar: rgb(255, 248, 240),
            tab_text: rgb(62, 32, 20),
            tab_background_text: rgb(255, 244, 230),
            bookmark_text: rgb(62, 32, 20),
            toolbar_button_icon: rgb(62, 32, 20),
            ntp_background: rgb(255, 248, 240),
            ntp_text: rgb(62, 32, 20),
            button_background: rgb(140, 68, 36),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(62, 32, 20),
        },
    },
    ThemePack {
        id: "high-contrast",
        name: "High Contrast",
        description: "Black chrome, white text, and a yellow accent.",
        colors: ThemeColors {
            frame: rgb(0, 0, 0),
            frame_inactive: rgb(0, 0, 0),
            toolbar: rgb(0, 0, 0),
            tab_text: rgb(255, 255, 255),
            tab_background_text: rgb(255, 255, 0),
            bookmark_text: rgb(255, 255, 255),
            toolbar_button_icon: rgb(255, 255, 255),
            ntp_background: rgb(0, 0, 0),
            ntp_text: rgb(255, 255, 255),
            button_background: rgb(255, 255, 0),
            omnibox_background: rgb(0, 0, 0),
            omnibox_text: rgb(255, 255, 0),
        },
    },
    ThemePack {
        id: "rose-pink",
        name: "Rose Pink",
        description: "Soft blush chrome with deep rose text.",
        colors: ThemeColors {
            frame: rgb(255, 214, 224),
            frame_inactive: rgb(255, 228, 234),
            toolbar: rgb(255, 245, 247),
            tab_text: rgb(88, 24, 48),
            tab_background_text: rgb(96, 28, 52),
            bookmark_text: rgb(88, 24, 48),
            toolbar_button_icon: rgb(88, 24, 48),
            ntp_background: rgb(255, 240, 243),
            ntp_text: rgb(88, 24, 48),
            button_background: rgb(176, 48, 96),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(88, 24, 48),
        },
    },
    ThemePack {
        id: "lavender",
        name: "Lavender",
        description: "Light lavender chrome with deep violet text.",
        colors: ThemeColors {
            frame: rgb(220, 210, 240),
            frame_inactive: rgb(232, 224, 246),
            toolbar: rgb(248, 244, 255),
            tab_text: rgb(48, 32, 84),
            tab_background_text: rgb(56, 40, 96),
            bookmark_text: rgb(48, 32, 84),
            toolbar_button_icon: rgb(48, 32, 84),
            ntp_background: rgb(244, 240, 252),
            ntp_text: rgb(48, 32, 84),
            button_background: rgb(108, 76, 168),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(48, 32, 84),
        },
    },
    ThemePack {
        id: "peach-coral",
        name: "Peach Coral",
        description: "Warm peach chrome with coral accents.",
        colors: ThemeColors {
            frame: rgb(255, 214, 196),
            frame_inactive: rgb(255, 228, 214),
            toolbar: rgb(255, 244, 236),
            tab_text: rgb(92, 36, 24),
            tab_background_text: rgb(104, 40, 28),
            bookmark_text: rgb(92, 36, 24),
            toolbar_button_icon: rgb(92, 36, 24),
            ntp_background: rgb(255, 240, 230),
            ntp_text: rgb(92, 36, 24),
            button_background: rgb(196, 78, 48),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(92, 36, 24),
        },
    },
    ThemePack {
        id: "mint-pastel",
        name: "Mint Pastel",
        description: "Pale mint chrome with deep green text.",
        colors: ThemeColors {
            frame: rgb(206, 236, 222),
            frame_inactive: rgb(222, 244, 232),
            toolbar: rgb(240, 252, 246),
            tab_text: rgb(16, 60, 48),
            tab_background_text: rgb(20, 68, 54),
            bookmark_text: rgb(16, 60, 48),
            toolbar_button_icon: rgb(16, 60, 48),
            ntp_background: rgb(236, 250, 242),
            ntp_text: rgb(16, 60, 48),
            button_background: rgb(24, 120, 96),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(16, 60, 48),
        },
    },
    ThemePack {
        id: "rose-gold",
        name: "Rose Gold",
        description: "Warm rose-gold frame with cream toolbar.",
        colors: ThemeColors {
            frame: rgb(214, 168, 150),
            frame_inactive: rgb(226, 186, 170),
            toolbar: rgb(255, 242, 234),
            tab_text: rgb(72, 36, 32),
            tab_background_text: rgb(72, 32, 28),
            bookmark_text: rgb(72, 36, 32),
            toolbar_button_icon: rgb(72, 36, 32),
            ntp_background: rgb(255, 244, 236),
            ntp_text: rgb(72, 36, 32),
            button_background: rgb(164, 92, 74),
            omnibox_background: rgb(255, 255, 255),
            omnibox_text: rgb(72, 36, 32),
        },
    },
    ThemePack {
        id: "rich-purple",
        name: "Rich Purple",
        description: "Deep plum and violet chrome, darker than Lavender.",
        colors: ThemeColors {
            frame: rgb(36, 12, 52),
            frame_inactive: rgb(46, 16, 64),
            toolbar: rgb(52, 18, 72),
            tab_text: rgb(248, 236, 255),
            tab_background_text: rgb(226, 196, 245),
            bookmark_text: rgb(236, 214, 255),
            toolbar_button_icon: rgb(248, 236, 255),
            ntp_background: rgb(26, 8, 40),
            ntp_text: rgb(248, 236, 255),
            button_background: rgb(168, 85, 247),
            omnibox_background: rgb(42, 14, 60),
            omnibox_text: rgb(248, 236, 255),
        },
    },
];

pub fn theme_manifest(theme: &ThemePack) -> Value {
    theme_manifest_parts(theme.id, theme.name, theme.description, &theme.colors)
}

pub fn theme_manifest_parts(id: &str, name: &str, description: &str, colors: &ThemeColors) -> Value {
    json!({
        "manifest_version": 3,
        "name": name,
        "version": "1.0.0",
        "description": description,
        "key": crate::extkeys::theme_key(id).unwrap_or(""),
        "theme": {
            "colors": {
                "frame": rgb_array(colors.frame),
                "frame_inactive": rgb_array(colors.frame_inactive),
                "toolbar": rgb_array(colors.toolbar),
                "tab_text": rgb_array(colors.tab_text),
                "tab_background_text": rgb_array(colors.tab_background_text),
                "bookmark_text": rgb_array(colors.bookmark_text),
                "toolbar_button_icon": rgb_array(colors.toolbar_button_icon),
                "ntp_background": rgb_array(colors.ntp_background),
                "ntp_text": rgb_array(colors.ntp_text),
                "button_background": rgb_array(colors.button_background),
                "omnibox_background": rgb_array(colors.omnibox_background),
                "omnibox_text": rgb_array(colors.omnibox_text)
            },
            "properties": {
                "ntp_background_alignment": "center",
                "ntp_background_repeat": "no-repeat"
            }
        }
    })
}

fn rgb_array(color: Rgb) -> Value {
    json!([color.0, color.1, color.2])
}

pub fn rgb_hex(color: Rgb) -> String {
    format!("#{:02x}{:02x}{:02x}", color.0, color.1, color.2)
}

pub fn write_theme_pack(dir: &Path, theme: &ThemePack) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    let manifest = dir.join("manifest.json");
    write_json(&manifest, &theme_manifest(theme))?;
    Ok(dir.to_path_buf())
}

pub fn install_builtin_themes(root: &Path) -> Result<Vec<PathBuf>, String> {
    let mut paths = Vec::new();
    for theme in builtin_themes() {
        let dir = root.join(theme.id);
        write_theme_pack(&dir, theme)?;
        paths.push(dir);
    }
    Ok(paths)
}

pub fn theme_extension_dir(root: &Path, theme_id: &str) -> PathBuf {
    root.join(theme_id)
}

pub fn toolbar_theme_explanation() -> &'static str {
    "Blenheim pages change immediately. The tab strip and toolbar are a Chromium theme extension, and the browser download is never modified. Blenheim asks Ungoogled Chromium to enable that theme without closing tabs. Chromium repaints the toolbar when it accepts the change. If this build keeps the loaded theme locked for the session, the tab strip matches the choice the next time the browser starts. The status line says which one happened."
}

pub fn theme_live_json(theme: &ThemePack) -> Value {
    json!({
        "id": theme.id,
        "name": theme.name,
        "description": theme.description,
        "frame": rgb_hex(theme.colors.frame),
        "toolbar": rgb_hex(theme.colors.toolbar),
        "accent": rgb_hex(theme.colors.button_background),
        "text": rgb_hex(theme.colors.tab_text),
        "ntp": rgb_hex(theme.colors.ntp_background)
    })
}

pub fn installed_theme_live_json(theme: &InstalledTheme) -> Value {
    json!({
        "id": theme.id,
        "name": theme.name,
        "description": theme.description,
        "frame": rgb_hex(theme.colors.frame),
        "toolbar": rgb_hex(theme.colors.toolbar),
        "accent": rgb_hex(theme.colors.button_background),
        "text": rgb_hex(theme.colors.tab_text),
        "ntp": rgb_hex(theme.colors.ntp_background),
        "extra": theme.extra
    })
}

pub fn available_themes(root: &Path) -> Vec<InstalledTheme> {
    let mut themes: Vec<InstalledTheme> = builtin_themes()
        .iter()
        .map(|theme| InstalledTheme {
            id: theme.id.to_string(),
            name: theme.name.to_string(),
            description: theme.description.to_string(),
            colors: theme.colors,
            extra: false,
        })
        .collect();
    if let Ok(entries) = fs::read_dir(root) {
        for entry in entries.flatten() {
            let id = entry.file_name().to_string_lossy().to_string();
            if id == "switcher" || parse_theme_id(&id).is_some() {
                continue;
            }
            if let Some(theme) = load_installed_theme(&entry.path(), &id) {
                themes.push(theme);
            }
        }
    }
    themes
}

pub fn resolve_theme(root: &Path, theme_id: &str) -> InstalledTheme {
    let wanted = theme_id.trim();
    if let Some(id) = parse_theme_id(wanted) {
        let theme = theme_by_id(id);
        return InstalledTheme {
            id: theme.id.to_string(),
            name: theme.name.to_string(),
            description: theme.description.to_string(),
            colors: theme.colors,
            extra: false,
        };
    }
    if theme_id_is_safe(wanted) {
        if let Some(theme) = load_installed_theme(&root.join(wanted), wanted) {
            return theme;
        }
    }
    let fallback = theme_by_id(ThemeId::BobHudDark);
    InstalledTheme {
        id: fallback.id.to_string(),
        name: fallback.name.to_string(),
        description: fallback.description.to_string(),
        colors: fallback.colors,
        extra: false,
    }
}

pub fn theme_is_selectable(root: &Path, theme_id: &str) -> bool {
    parse_theme_id(theme_id).is_some()
        || (theme_id_is_safe(theme_id) && root.join(theme_id).join("manifest.json").is_file())
}

pub fn theme_id_is_safe(theme_id: &str) -> bool {
    let id = theme_id.trim();
    !id.is_empty()
        && id.len() <= 64
        && id
            .chars()
            .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == '-')
        && !id.starts_with('-')
        && !id.ends_with('-')
}

pub fn load_installed_theme(dir: &Path, id: &str) -> Option<InstalledTheme> {
    let text = fs::read_to_string(dir.join("manifest.json")).ok()?;
    let value: Value = serde_json::from_str(&text).ok()?;
    let colors = colors_from_manifest(&value)?;
    Some(InstalledTheme {
        id: id.to_string(),
        name: value
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_string(),
        description: value
            .get("description")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string(),
        colors,
        extra: parse_theme_id(id).is_none(),
    })
}

fn colors_from_manifest(value: &Value) -> Option<ThemeColors> {
    let colors = value.get("theme")?.get("colors")?;
    Some(ThemeColors {
        frame: rgb_from_value(colors.get("frame")?)?,
        frame_inactive: rgb_from_value(colors.get("frame_inactive").or_else(|| colors.get("frame"))?)?,
        toolbar: rgb_from_value(colors.get("toolbar")?)?,
        tab_text: rgb_from_value(colors.get("tab_text")?)?,
        tab_background_text: rgb_from_value(colors.get("tab_background_text")?)?,
        bookmark_text: rgb_from_value(colors.get("bookmark_text")?)?,
        toolbar_button_icon: rgb_from_value(
            colors
                .get("toolbar_button_icon")
                .or_else(|| colors.get("tab_text"))?,
        )?,
        ntp_background: rgb_from_value(colors.get("ntp_background")?)?,
        ntp_text: rgb_from_value(colors.get("ntp_text")?)?,
        button_background: rgb_from_value(colors.get("button_background")?)?,
        omnibox_background: rgb_from_value(colors.get("omnibox_background")?)?,
        omnibox_text: rgb_from_value(colors.get("omnibox_text")?)?,
    })
}

fn rgb_from_value(value: &Value) -> Option<Rgb> {
    let parts = value.as_array()?;
    if parts.len() < 3 {
        return None;
    }
    Some(Rgb(
        parts[0].as_u64()? as u8,
        parts[1].as_u64()? as u8,
        parts[2].as_u64()? as u8,
    ))
}

fn channel_luminance(channel: u8) -> f64 {
    let value = f64::from(channel) / 255.0;
    if value <= 0.04045 {
        value / 12.92
    } else {
        ((value + 0.055) / 1.055).powf(2.4)
    }
}

pub fn relative_luminance(color: Rgb) -> f64 {
    0.2126 * channel_luminance(color.0)
        + 0.7152 * channel_luminance(color.1)
        + 0.0722 * channel_luminance(color.2)
}

pub fn contrast_ratio(left: Rgb, right: Rgb) -> f64 {
    let first = relative_luminance(left);
    let second = relative_luminance(right);
    let lighter = first.max(second);
    let darker = first.min(second);
    (lighter + 0.05) / (darker + 0.05)
}

pub fn theme_contrast_pairs(colors: &ThemeColors) -> [(&'static str, Rgb, Rgb); 6] {
    [
        ("tab text on toolbar", colors.tab_text, colors.toolbar),
        (
            "inactive tab text on frame",
            colors.tab_background_text,
            colors.frame,
        ),
        ("bookmark text on toolbar", colors.bookmark_text, colors.toolbar),
        (
            "toolbar button icon on toolbar",
            colors.toolbar_button_icon,
            colors.toolbar,
        ),
        (
            "new tab text on new tab background",
            colors.ntp_text,
            colors.ntp_background,
        ),
        (
            "omnibox text on omnibox background",
            colors.omnibox_text,
            colors.omnibox_background,
        ),
    ]
}

pub fn write_switcher(dir: &Path, port: u16) -> Result<PathBuf, String> {
    fs::create_dir_all(dir).map_err(|err| err.to_string())?;
    write_json(
        &dir.join("manifest.json"),
        &json!({
            "manifest_version": 3,
            "name": "Blenheim Theme Switcher",
            "version": "1.0.0",
            "key": crate::extkeys::THEME_SWITCHER_KEY,
            "description": "Applies the selected Blenheim Pro theme without closing tabs.",
            "permissions": ["management"],
            "host_permissions": ["http://127.0.0.1/*", "http://localhost/*"],
            "background": {"service_worker": "background.js"}
        }),
    )?;
    let script = format!(
        r#"const port = {port};
let seen = "";
async function tick() {{
  try {{
    const live = await fetch("http://127.0.0.1:" + port + "/api/theme/live");
    const data = await live.json();
    if (!data || !data.name || data.name === seen) return;
    seen = data.name;
    const all = await chrome.management.getAll();
    const themes = all.filter((item) => item.type === "theme");
    const wanted = themes.find((item) => item.name === data.name);
    let applied = false;
    let detail = "Chromium did not list a matching theme extension yet.";
    if (wanted) {{
      for (const theme of themes) {{
        if (theme.id !== wanted.id && theme.enabled) {{
          try {{ await chrome.management.setEnabled(theme.id, false); }} catch (err) {{}}
        }}
      }}
      if (!wanted.enabled) {{
        try {{
          await chrome.management.setEnabled(wanted.id, true);
          applied = true;
          detail = "Chromium enabled " + wanted.name + " without closing tabs.";
        }} catch (err) {{
          detail = "Chromium kept the current toolbar theme for this session (" + err + "). It matches on the next start.";
        }}
      }} else {{
        applied = true;
        detail = wanted.name + " is already the toolbar theme.";
      }}
    }}
    await fetch("http://127.0.0.1:" + port + "/api/theme/engine", {{
      method: "POST",
      headers: {{"Content-Type": "application/json"}},
      body: JSON.stringify({{applied: applied, detail: detail}})
    }});
  }} catch (err) {{}}
}}
setInterval(tick, 700);
tick();
"#
    );
    fs::write(dir.join("background.js"), script).map_err(|err| err.to_string())?;
    Ok(dir.to_path_buf())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_themes_keep_existing_ids_and_add_the_new_pack() {
        let themes = builtin_themes();
        assert_eq!(themes.len(), 11);
        let bob = theme_by_id(ThemeId::BobHudDark);
        assert_eq!(bob.name, "BOB HUD Dark");
        assert!(bob.colors.frame.0 + bob.colors.frame.1 + bob.colors.frame.2 < 120);
        assert!(bob.colors.button_background.1 < 160 && bob.colors.button_background.2 < 160);
        assert!(bob.colors.button_background.1 > bob.colors.button_background.0);
        let midnight = theme_by_id(ThemeId::BlenheimMidnight);
        assert!(midnight.colors.frame.2 > midnight.colors.frame.0);
        assert!(midnight.colors.button_background.2 > 200);
        let light = theme_by_id(ThemeId::CleanLight);
        assert_eq!(light.colors.toolbar, Rgb(255, 255, 255));
        assert!(light.colors.tab_text.0 < 40);
        let chestnut = theme_by_id(ThemeId::BlenheimChestnut);
        assert!(chestnut.colors.frame.0 > chestnut.colors.frame.2);
        assert!(chestnut.colors.toolbar.0 > 240);
        let purple = theme_by_id(ThemeId::RichPurple);
        let lavender = theme_by_id(ThemeId::Lavender);
        let purple_sum = u16::from(purple.colors.frame.0)
            + u16::from(purple.colors.frame.1)
            + u16::from(purple.colors.frame.2);
        let lavender_sum = u16::from(lavender.colors.frame.0)
            + u16::from(lavender.colors.frame.1)
            + u16::from(lavender.colors.frame.2);
        assert!(purple_sum < 120);
        assert!(lavender_sum > 600);
        assert_ne!(purple.colors.frame, lavender.colors.frame);
        let manifest = theme_manifest(bob);
        assert_eq!(manifest["manifest_version"], 3);
        assert_eq!(manifest["theme"]["colors"]["frame"][0], 11);
        assert!(!manifest.to_string().contains("http"));
        let dir = crate::util::test_dir("themes");
        let installed = install_builtin_themes(&dir).unwrap();
        assert_eq!(installed.len(), 11);
        for id in builtin_theme_ids() {
            assert!(dir.join(id).join("manifest.json").is_file(), "{id}");
            let text = fs::read_to_string(dir.join(id).join("manifest.json")).unwrap();
            let value: Value = serde_json::from_str(&text).unwrap();
            let key = value["key"].as_str().unwrap();
            assert!(!key.is_empty(), "{id} needs a fixed manifest key");
            let extension_id = crate::extid::chromium_id_for_manifest_key(key).unwrap();
            assert_eq!(extension_id.len(), 32);
        }
        assert!(parse_theme_id("nope").is_none());
        assert_eq!(parse_theme_id("doogle-midnight"), Some(ThemeId::BlenheimMidnight));
        let switcher = write_switcher(&dir.join("switcher"), 47331).unwrap();
        let manifest = fs::read_to_string(switcher.join("manifest.json")).unwrap();
        assert!(manifest.contains("management"));
        let script = fs::read_to_string(switcher.join("background.js")).unwrap();
        assert!(script.contains("setEnabled"));
        assert!(script.contains("47331"));
        assert!(script.contains("item.type === \"theme\""));
        assert!(!switcher.join("popup.html").exists());
        for entry in fs::read_dir(&switcher).unwrap().flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            assert!(
                !name.ends_with(".html"),
                "theme switcher should not ship an HTML page, found {name}"
            );
        }
        assert!(toolbar_theme_explanation().contains("immediately"));
        assert!(toolbar_theme_explanation().contains("next time"));
    }

    #[test]
    fn builtin_theme_text_meets_contrast_targets() {
        for theme in builtin_themes() {
            for (label, foreground, background) in theme_contrast_pairs(&theme.colors) {
                let minimum = if label == "toolbar button icon on toolbar" {
                    if theme.id == "high-contrast" { 7.0 } else { 3.0 }
                } else if theme.id == "high-contrast" {
                    7.0
                } else {
                    4.5
                };
                let ratio = contrast_ratio(foreground, background);
                assert!(
                    ratio + 0.01 >= minimum,
                    "{} {label} contrast {ratio:.2} is below {minimum}",
                    theme.id
                );
            }
            if theme.id == "high-contrast" {
                assert_eq!(theme.colors.toolbar_button_icon, theme.colors.tab_text);
            }
        }
    }

    #[test]
    fn existing_theme_keys_keep_their_published_ids() {
        assert_eq!(
            crate::extid::chromium_id_for_manifest_key(crate::extkeys::THEME_BOB_HUD_DARK_KEY)
                .as_deref(),
            Some("acblonnkagkcbglhabfeipdabpdblmep")
        );
        assert_eq!(
            crate::extid::chromium_id_for_manifest_key(crate::extkeys::THEME_BLENHEIM_MIDNIGHT_KEY)
                .as_deref(),
            Some("dhaibdgphbjjingbbacjaaceficdmdbh")
        );
        assert_eq!(
            crate::extid::chromium_id_for_manifest_key(crate::extkeys::THEME_CLEAN_LIGHT_KEY)
                .as_deref(),
            Some("omcnhiajnckadajanbbngojbmfeceeig")
        );
        assert_eq!(
            crate::extid::chromium_id_for_manifest_key(crate::extkeys::THEME_SWITCHER_KEY).as_deref(),
            Some(crate::extkeys::THEME_SWITCHER_ID)
        );
    }
}
