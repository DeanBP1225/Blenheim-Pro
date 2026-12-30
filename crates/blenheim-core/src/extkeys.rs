//! Fixed manifest keys for unpacked extensions that Blenheim Pro loads.
//! Chromium derives an unpacked id from the folder path unless the manifest
//! carries a `key`. These keys keep the id stable across the Doogle Pro to
//! Blenheim Pro folder rename and across later path changes.

use std::fs;
use std::path::Path;

use serde_json::Value;

use crate::blocking::find_manifest;
use crate::extid::chromium_id_for_manifest_key;

pub const UBLOCK_ORIGIN_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAqSNUJ/Di9xDR6mgR5Ro5WVXeUKV2HpOp1TjR4QnByFmeyRVtB9XVfO7I5h6qccblREJFDuQtwQX8UugPM/nBpVqlVKaCIkRiopOiFPJwgnL8sRjWTQHZW3tFoZ2k15vNDAuByr+kWUakXHZAjG3+y6etvyZwpQ+lFI/Xl0CE0r7IDTbu2WuLU62fS8WGisRerRDSAznJbyfe6pVdasLyzNBOiHgWsRKx2Oy4wHGEncHOoM/a6uScSsKUEReYzZ3Yn9N2AdHK3lQqMoenfxi9w2b0hcrp5Q7AR24QGIcsmXJt4liRK74doBr0pkJXiQ3JcthIyhAcYVow/cKFFFn2EQIDAQAB";
pub const UBLOCK_ORIGIN_ID: &str = "ajfkdpmjmbbbonopmbokjiocpbnnjdpc";

pub const PRIVACY_SHIELD_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAxWhUKnas0zyKAP1RDRNnBCihqqA/FwOWLuUnBVuuCI/ei0wiysNn30V4PHFB5q0/DYMCtBC9hD6j/ibWjgmI79mTMJKmQsu2fEz0E6AfjN8VEoRN2VldEA80bFhcxvIHUZC1DfMK4MApXWkp5fP8mXvt3tsx0DvXbrVOU/e5AEi+caUi999MvU+B5P2nu4MC+uLm9SdLUOBuJBm8ey08cyq3MAuoHud3xgNQgyyPhX+SeglJpedVgmkYn2IfHLE+UV4vLNKLL6kW9Cd2AChItcPlZPTa0KkLok67ZTUkAgBhTbQ/oJ7cnCmzCGauAitdaoedctaMvjHO/kgJaQ2/lQIDAQAB";
pub const PRIVACY_SHIELD_ID: &str = "jgakambdoakofgcgcipjacphjobbflhh";

pub const THEME_SWITCHER_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAtrvgNcmfc7aVByL4v6PwjZCJ8FgCO7LC/c7WCTug/Dtgj8xQVbOKITMvNc04wU10vJ4tIS5Z5dR7rqliOf7sH1DKxuKcU1IZVRd55wlyd3EYn0RLvqY7O9MpHsaByFBbl2K3rsz2mObqbnExbqgu5uRYZ45WZnuKDiKpguwFCae+O4QXt+fVW72X/VN720zIXLxPbWB+NE84R4uJyTKI3Y4PCg1lQV3kpdhMR3Qbpw3h5MH9o/Op+QBfN0vymSH10DZtS4R+avGtMJES7SOT7T8jd5knCblxOlKfLgH6gUYWU7OJIQ4lprzC9Pj1hzEXBnxgr270OE0vPFup+TyirQIDAQAB";
pub const THEME_SWITCHER_ID: &str = "nfbjcmpdfjljflngfchkelmgjgbllkdc";

pub const THEME_BOB_HUD_DARK_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEApv6mKq0FIJCIjheFg1f40lPNPFvW9Cfu6D8m4YvEmK3KH3ukGw7JTe/sW8qOE2mKkX5DbEEjYQ9kx8whTmzmzGzfUW1TagVtBxCuLm5KOrwdfAionQ4dyB4Lj5Z9Jl8e1COyHzsxL2DCuT5Lgz8S1Ggrm8Cg5c8k4OyXhijBMRktFCKZids2sKM/PNDxfmjflIuO/dMsua5YOq6jCC9qkqsLyXM8wb+duiuJIStpxUIsyrqpcCS4OmMfcHNDwVZ/CidHOyq3whpkgGtphrYyEFwO7BLZDayrOB2KU0oKXsUI217vP2x3rGu6Xkf22zirgxvs2Rt0JQMojg0RmpOBpwIDAQAB";
pub const THEME_BLENHEIM_MIDNIGHT_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAkmYQ+F9ae+bJ6Z8KzWynNz8+ibCzWDH4axVOLOgIKvXZASksO9JMP5guf4NuDmT2yUW2U1xOvI3zQkwKqYDY58Mc/o+7yJALn4LF8ChbhYavCmWvI/wO+BgicO/cB761FR9cKcTmsfS8avldTc8pbUuYyARrY5jR1H0PAWbkhcenRb5vckhry2H1CK5CFtO5+Zvdw9X+sLHZBackFut/okCplYzCS2POOI29ovtiI3h9vJLBuMqEkmC6qPlld1oARn7AzF+lWr8KNWjOgrwSEak6eRLPWpRxrMXkEKzC0mXSorxwlEP41XkUu5787rdkcHIL5p0qO2u6IzC6/ipFMQIDAQAB";
pub const THEME_CLEAN_LIGHT_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAuqXC5IfNxsCyMUYnoGgxQOBhPxGCFAcaoSg5Z6jsUWMNczJBePXauti6VPfASLvl1AsbXJeKt97x0mGQx6YDMOZaziqfBO53hg5kxhDvxlNyL7rFZP4DDIXs7GjuZd4/i5qFrHJxM2y0Gk4rbIhwHUpok0ohOlDSKAQmaAsJSiAHX9MTekVJ0HCaKclwsXlO/Y+5wLU7Y1XC+JdjlIAD4Wjvpni2yGiOZrfUnFIkl5Jg2/y362FFivFJSLygNs5yD12zrPSlsZYDuO5CGnFrp8Czeydg2+GXRHcuEPVAVKLom6rI9WztzpZowtTd1uZWf/XRqwR4X8lexGMywN99jwIDAQAB";

pub const WEBSTORE_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA1hWQXdGTzUfXZPEfrnCR+9u6WitCLoWBN/UroZRjXJFWN9VdQq281UeKXKCkSShUQgPFuDMABBBA9NSKDup57rgsduPZFFa2MB+IjTKwTmVuTA2A81xE9soks6puid0YuzOR9rt6uh9ECXYqaLNKy0EEHJAzFecYfMeatz0mRj740YCo148QLDzBoVeJbkZkilq0yNAJfbZQceYMIrz6druOcpVSVKRMDZazfb3Xmd/Vi3tSQkQmbl4ZzCMZOiGS7J4xJ7L2Mbf48JHrwc0C/7npg0S6tsy148bf2rsyex7DJxNwRpwhpnJ94+QVfK0ii1X5Ah8q0uMXkSpab4sc4QIDAQAB";
pub const CLEAR_FEED_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA0RtZE9fUewFz9h3kS2upLOEeozMbMIFrGewSqwR0AUKq/w1VqnQJrZZRR5+kJr5RfMn0QYzIO3hwtOKbKUHXyv2hp6hOJ42AHYZwMhTzzYGgEmYd6yOy2cZ9JN07yvIXvC35YQdmLt8XufDligtPPdlMEUzS5qX2/Zjlg52pbTK/paR9r7kT5SLjcQd2gPgQ2YKV0ybZay4mzAyFzRMiSCOkCEaMLTh0fJ8Qrpb18j8cXEUHxEJRRYGJSfgAWgzoucJ1f0Zh5C4WaXjBi3AVWKrmZYmB5qlXwVk2kSJGCyUY0eVpFNEE6tBm4QC2z7iJuJZhATwbVf8L/QoIODfW6QIDAQAB";

pub fn theme_key(theme_id: &str) -> Option<&'static str> {
    match theme_id {
        "bob-hud-dark" => Some(THEME_BOB_HUD_DARK_KEY),
        "blenheim-midnight" | "doogle-midnight" => Some(THEME_BLENHEIM_MIDNIGHT_KEY),
        "clean-light" => Some(THEME_CLEAN_LIGHT_KEY),
        "switcher" => Some(THEME_SWITCHER_KEY),
        _ => None,
    }
}

/// Write `key` into an unpacked manifest when it is missing or different.
/// Imported store extensions that already carry their own key are left alone
/// unless `overwrite` is set for a bundled extension we control.
pub fn stamp_manifest_key(manifest_path: &Path, key: &str, overwrite: bool) -> Result<String, String> {
    let text = fs::read_to_string(manifest_path).map_err(|err| err.to_string())?;
    let mut value: Value = serde_json::from_str(&text).map_err(|err| err.to_string())?;
    let existing = value
        .get("key")
        .and_then(Value::as_str)
        .unwrap_or("")
        .trim()
        .to_string();
    if !existing.is_empty() && !overwrite && existing != key {
        return chromium_id_for_manifest_key(&existing)
            .ok_or_else(|| format!("{} has an unreadable manifest key", manifest_path.display()));
    }
    if existing != key {
        if let Some(object) = value.as_object_mut() {
            object.insert("key".into(), Value::String(key.to_string()));
        }
        let rewritten = serde_json::to_string_pretty(&value).map_err(|err| err.to_string())?;
        fs::write(manifest_path, rewritten).map_err(|err| err.to_string())?;
    }
    chromium_id_for_manifest_key(key).ok_or_else(|| "manifest key is not valid base64".into())
}

pub fn stamp_unpacked_dir(dir: &Path, key: &str, overwrite: bool) -> Result<Option<String>, String> {
    let Some(manifest) = find_manifest(dir) else {
        return Ok(None);
    };
    stamp_manifest_key(&manifest, key, overwrite).map(Some)
}

pub fn stamp_bundled_keys(data_root: &Path) -> Result<(), String> {
    let extensions = data_root.join("extensions");
    let themes = data_root.join("themes");
    let _ = stamp_unpacked_dir(&extensions.join("ublock-origin"), UBLOCK_ORIGIN_KEY, true)?;
    let _ = stamp_unpacked_dir(&extensions.join("privacy-shield"), PRIVACY_SHIELD_KEY, true)?;
    let _ = stamp_unpacked_dir(&extensions.join("chromium-web-store"), WEBSTORE_KEY, true)?;
    let bundled_clear_feed = extensions.join("clear-feed");
    if bundled_clear_feed.join("manifest.json").is_file() {
        let _ = stamp_manifest_key(&bundled_clear_feed.join("manifest.json"), CLEAR_FEED_KEY, false)?;
    }
    let _ = stamp_unpacked_dir(&themes.join("switcher"), THEME_SWITCHER_KEY, true)?;
    for theme_id in ["bob-hud-dark", "blenheim-midnight", "doogle-midnight", "clean-light"] {
        if let Some(key) = theme_key(theme_id) {
            let _ = stamp_unpacked_dir(&themes.join(theme_id), key, true)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn published_ids_match_the_fixed_keys() {
        assert_eq!(
            chromium_id_for_manifest_key(UBLOCK_ORIGIN_KEY).as_deref(),
            Some(UBLOCK_ORIGIN_ID)
        );
        assert_eq!(
            chromium_id_for_manifest_key(PRIVACY_SHIELD_KEY).as_deref(),
            Some(PRIVACY_SHIELD_ID)
        );
        assert_eq!(
            chromium_id_for_manifest_key(THEME_SWITCHER_KEY).as_deref(),
            Some(THEME_SWITCHER_ID)
        );
    }
}
