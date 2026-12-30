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
pub const THEME_BLENHEIM_CHESTNUT_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAyCQyaq3A9hNdRWcCpuBE1n/DMuvoYqOaWEdPv20TFijN80quIua/UD6Viy6f1+SaLsN3NrqSqMop4P7CczleneYFETdXZx9FcZOLiYH6ym8Iue4b8p3UIeGfCDD5NzlRTVXLutHk9hjo8XG41QQM2HWhIIdzX1tTV/7QiQlRaMPUQf3PORMs4CpmPH3bTsP6V+j39Cb2pnmU8fcleyvLif6o4Iwj8NAjj2FqsK6aCjtACwWrJSkkvhQw1iHHF1Q5wsbRf4n+LBjF9JcIp4dq4w5AVvDDGPU2k+8irNe2r2GOTEGXL7huweuVGOgJxXs1iOLLWe78+2nIpSGE9AjarwIDAQAB";
pub const THEME_HIGH_CONTRAST_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAirclgMMwxUB86UPp7BzMQ5++VSihzmWTy20eS/H64c8k8hx2/qnoSVcwwq1k3+F0KlP4p5kFckYeZYdwZ3U0W8RJC6inrNMUzJwpf7ZejxGn0xgX1aJvkpS8i/U5LDACBWqBOf7QBmzfwSOSjffGlFLDLEZRdfXqgibAVkxfPuzrg2e+Wtvt4CkmzoV/IsGwU00+E96O8kfnJX3dm2CpWjBEkJgnOgtyaw30x3cQGoUbLvIAgsELYKP1SFdFTqwC+QAiHtrwnfTP6OqjdKC+1DOTDIm7pOZuivyGzn2R2DIhmZcGctsym2XLQbq865hgKT+M5vbnH14RjW5EMwTGLQIDAQAB";
pub const THEME_ROSE_PINK_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEArZHka6YaIhyTp7eededNeUzV/3gXwTNXmJGuOU80N2EpUWZnAAG4CUTnn2/SXD0RTPJ43SrBj3ex2gwrw1uc5pJS0ZA4SyOqlciTwl2522fuvVW54o7V6UwtSRfeaJD3HTa8k5YA+YtfZB7WsKX2O8cx66GukQalA1Zc0Xba3hOfmxeJ4UwrkqS+eWMV72tCkkzPsdw/uPuj54GYRKItbh9RkTycdAczWyIhsJvlR2t8qNu15gH0DHSQNuvHjTtFUPiyFFJUukMOOLGhBfmIHrLhpGexLZSlJ9Hhf13w++uP4C7zL9irbeJ1TO8fqAsjqLUvJhATR0TEwvxmHpdtfQIDAQAB";
pub const THEME_LAVENDER_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA6FjbF6ZH/xQjS112UwUI7RdXr+xUHAupH0DhXtjx8Z6GfxUDdluFz8SBXiL68a62rhg9P7r0gFzW2lw8mHkm8ZlQ8EpdG/Elx+5WG47oqS2ir3vY4JfHZcEyZPZgPT7kdeHEXtQVVeLlliZGwpTBYkNDGCAmpXEOoFBoO+TfPiXObzeQlwMaAh6amrvUql9zkSlkKJy5n8jjTqQ8e4BxasTpf85BdU6jxj1zRj8Bo2WBNuU2CYmuRCnfo7W4Fd/iwazMZZeusnvqG9uhOdfNZWzP1oCLvwM3fmuI5f5yT44OLA4rqdmXZwpUF1ZafHLm9DlR4GB8DjUb2cnhaCDJxwIDAQAB";
pub const THEME_PEACH_CORAL_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAi3r410Svkcb4uflPVZLQzAJ/qAQck0sfjF4IBWtSnl4iHKu+0UHNmksagrN5MqK+RNzQ3vFfuxCOF7FYmE7KbG77e3RTiJBtsBrBKGqbe6fNLMqacJOn8VBgKoX4KAgq+jNe9mlYwH/kEnjh+ozJLT5xP7kw+gfBMeNXZaTKNGacIHH7g4PppQIk1x6iivdARaOOYVyFHfzj/4SdZzvRIj/lJ5vcWx5LimzyQ3ZYRyUE4zVyTGOarNS9mBvSb7VKoofxlQdZyQIe/hc+GaFw439669DhTc+ALiROG2Ve3jJLsprkuEHPvYEnSpNSu9vLtWHem2pYfFtgamJ6U8+/VQIDAQAB";
pub const THEME_MINT_PASTEL_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAs4eS7h++l0bYjZ3eezKlRGQDBjmO83055moN1etbCEqzZ9OCx83lH0kEPsoBCILjPKoS/upSFinL5JpLV7RFkx7Fy2xcHFdLgBF3LGwcEsC0OrcR0oM2DYGOvPzZM5/ude2lDCtG0A/wIU8dnV+OW78tpdSGR+ScMk4QF2H9obX4nvXRdgFnsO2TK2ir2cSuOUXV6u+l6fI3y4T5ekvQiQDTk8U47BWGPxQVeHnPg0ajoDSDbqnuUmamnutantsjB7KH0PAiK7p2cxq+Wl09pvRRAKD/i5IXx3kcm6yr66UC0SHEaSptrv0qSnKhtv5knKeUyBaCieVMc2xFUy189wIDAQAB";
pub const THEME_ROSE_GOLD_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAlHs2/tnW60uwzwlx6c3RAcLc+80ScdZn/HUxSeZUMxeu9iCtOLQ22XuQ6cW2CuaXg5TK5OVPOAVU+OeB97y45YZCBqyJBxr7dUHcCTtTC63RLiF6yIbxETyZ6nvGNmHk2uersHj/1g1qExPV7oADm0fU9D4VgwOFF2axI6hVlvXUnutIIIv4X+ldPY6qqRSHfuJf+AS/q5hKwgV6kdyBBUG3h80edc8zWcHXW+gg4lmYgKVkWS8vKbaxslJYdGldQTj40NO1E7s7NGjHAHhHayvYISf2GboLe1SZD1rnre+H5nmb5kKT2Rp0q+p+YdCWUzqmDgsPY9qG9TybZVdJbQIDAQAB";
pub const THEME_RICH_PURPLE_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAwJGDK/6mEkph/dqU7GgTAaP+DqvqmLyCMBkmNGfiC+g7852XS8008a5kP+D7I82b5hwLkiuAsJ9ekCpHACCY/nvOSw+MWgup/RGpCJEV15vH+dorDbBfITyTq5l9Xk7E+v7xbGU4czTkfGlyuCsMWDvK2LEUO+WPKriIbVokuZrdSCLCqhoWnhSbNYWeSrcXUBPC+w7Ne6ytXkN7ZjPtqNobfcZN1uO/YFTSwP9Lcc4De5AO5hSBEKqJciZsngyAchn/QorBr0pbKeAARjXUeqAPmgrpcwVDc1tihjpzWTCt0bV5sd2DWt2pVEO6Vk+bhYfLLartfejpwaNiOeppmwIDAQAB";
pub const THEME_FOREST_CANOPY_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEAjopqAIreiV1o40an706ueSzzolXcbY2yPyYyWQGQGBItC3iIOC2/Aj64nzjz6H29dNoXh/Jm2zpz2S5B1Z6afz9NxNWdoSaRf18ikh1NQ3Hua27irvP7G+Ura9L+c1sUOHWoVrUu4zkVWsuIIzLfZcbrblX4/fPRRBdAUvfcN9hYqlBWaV/7J0+vmlHXee/x+YLIXqNi9IHkz3oBRGUnlajZDFZb8vaRgT0FW8bIGyzm396NhFoSQlLkL+MS0HgA95mp45gB830OxiKFGzQ6C+WioBg5SoEJ9QJ5rHFMjhRJyeXjpV/WoRqCrONA8+pz8pRl/ymzilQEWnrT/WaqPQIDAQAB";
pub const THEME_OCEAN_SLATE_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEApbqy5DcnvNDqARZxAbx9250WtLdQaqkJQCmIwDeHXv0cELh0FI7MH0SWd0KO5SAM593GsJw2sdOZbPOXlQOwDAUrud5TJtadYEMKPDAAyfzmYWL4rW8dL8+Im1B/HrlbxrmbhhQkcKFKE6SAkgcB8MLmTmB3mw2aOMUtom+9vFL5DXNfU50x1pNQnljqdKwnRTRffqiYpmtKV0ZvEuHTFUXs40wNi5l+PupJ6VkBbU0qMQGqdNNFngZDJRCs/yQLmNFAIfaWa0lq3Heqm9l2TSkDGaWoe2+Z6KGJeYi7GDCFv4KqA/UJEYxpldFFoo5RIMJcPNeZ98QhTtSrL2RXWwIDAQAB";

pub const WEBSTORE_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA1hWQXdGTzUfXZPEfrnCR+9u6WitCLoWBN/UroZRjXJFWN9VdQq281UeKXKCkSShUQgPFuDMABBBA9NSKDup57rgsduPZFFa2MB+IjTKwTmVuTA2A81xE9soks6puid0YuzOR9rt6uh9ECXYqaLNKy0EEHJAzFecYfMeatz0mRj740YCo148QLDzBoVeJbkZkilq0yNAJfbZQceYMIrz6druOcpVSVKRMDZazfb3Xmd/Vi3tSQkQmbl4ZzCMZOiGS7J4xJ7L2Mbf48JHrwc0C/7npg0S6tsy148bf2rsyex7DJxNwRpwhpnJ94+QVfK0ii1X5Ah8q0uMXkSpab4sc4QIDAQAB";
pub const CLEAR_FEED_KEY: &str = "MIIBIjANBgkqhkiG9w0BAQEFAAOCAQ8AMIIBCgKCAQEA0RtZE9fUewFz9h3kS2upLOEeozMbMIFrGewSqwR0AUKq/w1VqnQJrZZRR5+kJr5RfMn0QYzIO3hwtOKbKUHXyv2hp6hOJ42AHYZwMhTzzYGgEmYd6yOy2cZ9JN07yvIXvC35YQdmLt8XufDligtPPdlMEUzS5qX2/Zjlg52pbTK/paR9r7kT5SLjcQd2gPgQ2YKV0ybZay4mzAyFzRMiSCOkCEaMLTh0fJ8Qrpb18j8cXEUHxEJRRYGJSfgAWgzoucJ1f0Zh5C4WaXjBi3AVWKrmZYmB5qlXwVk2kSJGCyUY0eVpFNEE6tBm4QC2z7iJuJZhATwbVf8L/QoIODfW6QIDAQAB";

pub fn theme_key(theme_id: &str) -> Option<&'static str> {
    match theme_id {
        "bob-hud-dark" => Some(THEME_BOB_HUD_DARK_KEY),
        "blenheim-midnight" | "doogle-midnight" => Some(THEME_BLENHEIM_MIDNIGHT_KEY),
        "clean-light" => Some(THEME_CLEAN_LIGHT_KEY),
        "blenheim-chestnut" => Some(THEME_BLENHEIM_CHESTNUT_KEY),
        "high-contrast" => Some(THEME_HIGH_CONTRAST_KEY),
        "rose-pink" => Some(THEME_ROSE_PINK_KEY),
        "lavender" => Some(THEME_LAVENDER_KEY),
        "peach-coral" => Some(THEME_PEACH_CORAL_KEY),
        "mint-pastel" => Some(THEME_MINT_PASTEL_KEY),
        "rose-gold" => Some(THEME_ROSE_GOLD_KEY),
        "rich-purple" => Some(THEME_RICH_PURPLE_KEY),
        "forest-canopy" => Some(THEME_FOREST_CANOPY_KEY),
        "ocean-slate" => Some(THEME_OCEAN_SLATE_KEY),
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
    for theme_id in crate::themes::builtin_theme_ids()
        .into_iter()
        .chain(["doogle-midnight"])
    {
        if let Some(key) = theme_key(theme_id) {
            let _ = stamp_unpacked_dir(&themes.join(theme_id), key, true)?;
        }
    }
    if let Ok(entries) = fs::read_dir(&themes) {
        for entry in entries.flatten() {
            let id = entry.file_name().to_string_lossy().to_string();
            if id == "switcher" {
                continue;
            }
            if let Some(key) = theme_key(&id) {
                let _ = stamp_unpacked_dir(&entry.path(), key, true)?;
            }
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
