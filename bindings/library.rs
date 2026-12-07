#![allow(dead_code)]
//! Preset and macro sharing, JSON bundle export/import, and backup codecs for `bindings/library.rb`
//! (`rust_file "library.rs", as: :library_rt`).
//!
//! Pure, deterministic functions using `serde_json`:
//! - `macrocosm-v1` JSON bundles for a single preset, a single macro, a pack, or a full backup.
//! - Auto-detection of raw 39-byte Meris SysEx hex strings on paste/import.
//! - Collision-safe, idempotent merge and full restore semantics.

use std::collections::BTreeMap;
use serde_json::{json, Map, Value};

const PEDAL_NAMES: [&str; 6] = ["Enzo", "Hedra", "Polymoon", "Mercury7", "Ottobit Jr", "Mobius"];
/// Meris SysEx byte 6 model ID for slots 0..=4: Enzo=03, Hedra=04, Polymoon=02, Mercury7=01, Ottobit Jr=00.
const MERIS_IDS: [u8; 5] = [0x03, 0x04, 0x02, 0x01, 0x00];

type PresetRow = (i64, String, String);
type MacroRow = (String, BTreeMap<i64, String>);

fn pedal_name(slot: i64) -> &'static str {
    usize::try_from(slot)
        .ok()
        .and_then(|i| PEDAL_NAMES.get(i).copied())
        .unwrap_or("Unknown")
}

fn slot_from_pedal_name(name: &str) -> Option<i64> {
    let low = name.trim().to_ascii_lowercase();
    PEDAL_NAMES
        .iter()
        .position(|p| p.to_ascii_lowercase() == low)
        .map(|i| i as i64)
}

fn slot_from_meris_id(id: u8) -> Option<i64> {
    MERIS_IDS.iter().position(|&m| m == id).map(|i| i as i64)
}

fn clean_hex(hex: &str) -> Option<String> {
    let mut out = String::with_capacity(hex.len());
    for c in hex.chars() {
        if c.is_ascii_whitespace() {
            continue;
        }
        if !c.is_ascii_hexdigit() {
            return None;
        }
        out.push(c.to_ascii_lowercase());
    }
    if out.len() % 2 == 0 {
        Some(out)
    } else {
        None
    }
}

fn is_valid_meris_sysex(hex: &str) -> bool {
    hex.len() == 78 && hex.starts_with("f0002010") && hex.ends_with("f7")
}

/// Normalize a 39-byte Meris SysEx string to lowercase unspaced hex and set byte 6 to match `slot` (0..=4).
pub fn normalize_meris_sysex(hex: &str, slot: i64) -> String {
    let Some(clean) = clean_hex(hex) else {
        return String::new();
    };
    if !is_valid_meris_sysex(&clean) {
        return String::new();
    }
    if let Ok(s) = usize::try_from(slot) {
        if s < MERIS_IDS.len() {
            return format!("{}{:02x}{}", &clean[..12], MERIS_IDS[s], &clean[14..]);
        }
    }
    clean
}

fn detect_meris_slot(clean: &str) -> Option<i64> {
    if !is_valid_meris_sysex(clean) {
        return None;
    }
    let id = u8::from_str_radix(&clean[12..14], 16).ok()?;
    slot_from_meris_id(id)
}

fn clean_name(raw: &str, fallback: &str) -> String {
    let s: String = raw
        .chars()
        .map(|c| match c {
            '|' | '\r' | '\n' => ' ',
            _ => c,
        })
        .collect();
    let trimmed = s.trim();
    if trimmed.is_empty() {
        fallback.to_string()
    } else {
        trimmed.to_string()
    }
}

fn clean_macro_val(raw: &str) -> String {
    raw.replace(['|', ';', '=', '\r', '\n'], "").trim().to_string()
}

fn parse_preset_rows(user: &str) -> Vec<PresetRow> {
    user.lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '|');
            let s = p.next()?.parse::<i64>().ok()?;
            let n = p.next()?;
            let m = p.next()?;
            Some((s, n.to_string(), m.to_string()))
        })
        .collect()
}

fn join_preset_rows(rows: &[PresetRow]) -> String {
    rows.iter()
        .map(|(s, n, m)| format!("{s}|{n}|{m}\n"))
        .collect()
}

fn parse_macro_rows(macros: &str) -> Vec<MacroRow> {
    macros
        .lines()
        .filter_map(|l| {
            let (n, rest) = l.split_once('|')?;
            let m = rest
                .split(';')
                .filter(|e| !e.is_empty())
                .filter_map(|e| {
                    let (s, v) = e.split_once('=')?;
                    Some((s.parse::<i64>().ok()?, v.to_string()))
                })
                .collect();
            Some((n.to_string(), m))
        })
        .collect()
}

fn join_macro_rows(rows: &[MacroRow]) -> String {
    rows.iter()
        .map(|(n, m)| {
            let entries = m
                .iter()
                .map(|(s, x)| format!("{s}={x}"))
                .collect::<Vec<_>>()
                .join(";");
            format!("{n}|{entries}\n")
        })
        .collect()
}

fn unique_preset_name(rows: &[PresetRow], slot: i64, base: &str) -> String {
    let mut candidate = base.to_string();
    let mut n = 2usize;
    while rows.iter().any(|r| r.0 == slot && r.1 == candidate) {
        candidate = format!("{base} ({n})");
        n += 1;
    }
    candidate
}

fn unique_macro_name(rows: &[MacroRow], base: &str) -> String {
    let mut candidate = base.to_string();
    let mut n = 2usize;
    while rows.iter().any(|r| r.0 == candidate) {
        candidate = format!("{base} ({n})");
        n += 1;
    }
    candidate
}

/// Export one Meris pedal preset as a shareable `macrocosm-v1` JSON string.
pub fn export_preset(slot: i64, name: &str, sysex: &str) -> String {
    let norm = normalize_meris_sysex(sysex, slot);
    let clean = clean_name(name, "Preset");
    let doc = json!({
        "format": "macrocosm-v1",
        "kind": "preset",
        "presets": [
            {
                "pedal": pedal_name(slot),
                "slot": slot,
                "name": clean,
                "sysex": norm
            }
        ]
    });
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

fn macro_to_json(name: &str, entries: &BTreeMap<i64, String>) -> Value {
    let mut map = Map::new();
    for (k, v) in entries {
        map.insert(k.to_string(), Value::String(v.clone()));
    }
    json!({
        "name": name,
        "entries": Value::Object(map)
    })
}

/// Export one macro (by name) as a shareable `macrocosm-v1` JSON string.
pub fn export_macro(user_macros: &str, name: &str) -> String {
    let rows = parse_macro_rows(user_macros);
    let Some((mname, entries)) = rows.into_iter().find(|r| r.0 == name) else {
        return String::new();
    };
    let doc = json!({
        "format": "macrocosm-v1",
        "kind": "macro",
        "macros": [macro_to_json(&mname, &entries)]
    });
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

fn export_backup_inner(
    user_presets: &str,
    user_macros: &str,
    channels: &str,
    mc8_channel: i64,
    ml10x_channel: i64,
    nux_channel: Option<i64>,
    ml10x_loops: &str,
    custom_loops: &str,
) -> String {
    let presets: Vec<Value> = parse_preset_rows(user_presets)
        .into_iter()
        .map(|(slot, name, sysex)| {
            json!({
                "pedal": pedal_name(slot),
                "slot": slot,
                "name": name,
                "sysex": sysex
            })
        })
        .collect();
    let macros: Vec<Value> = parse_macro_rows(user_macros)
        .into_iter()
        .map(|(name, entries)| macro_to_json(&name, &entries))
        .collect();
    let mut settings = Map::new();
    settings.insert("channels".into(), json!(channels));
    settings.insert("mc8_channel".into(), json!(mc8_channel));
    settings.insert("ml10x_channel".into(), json!(ml10x_channel));
    if let Some(ch) = nux_channel {
        settings.insert("nux_channel".into(), json!(ch));
    }
    settings.insert("ml10x_loops".into(), json!(ml10x_loops));
    settings.insert("custom_loops".into(), json!(custom_loops));
    let doc = json!({
        "format": "macrocosm-v1",
        "kind": "backup",
        "presets": presets,
        "macros": macros,
        "settings": Value::Object(settings)
    });
    serde_json::to_string_pretty(&doc).unwrap_or_default()
}

/// Export the full Macrocosm library (user presets, macros, channels, ML10X loop wiring, and custom loops)
/// as a `macrocosm-v1` JSON backup.
pub fn export_backup(
    user_presets: &str,
    user_macros: &str,
    channels: &str,
    mc8_channel: i64,
    ml10x_channel: i64,
    ml10x_loops: &str,
    custom_loops: &str,
) -> String {
    export_backup_inner(
        user_presets,
        user_macros,
        channels,
        mc8_channel,
        ml10x_channel,
        None,
        ml10x_loops,
        custom_loops,
    )
}

/// Export the full Macrocosm library including `nux_channel` as a `macrocosm-v1` JSON backup.
pub fn export_backup_v2(
    user_presets: &str,
    user_macros: &str,
    channels: &str,
    mc8_channel: i64,
    ml10x_channel: i64,
    nux_channel: i64,
    ml10x_loops: &str,
    custom_loops: &str,
) -> String {
    export_backup_inner(
        user_presets,
        user_macros,
        channels,
        mc8_channel,
        ml10x_channel,
        Some(nux_channel),
        ml10x_loops,
        custom_loops,
    )
}

struct ParsedPayload {
    has_presets: bool,
    presets: Vec<PresetRow>,
    has_macros: bool,
    macros: Vec<MacroRow>,
}

fn parse_payload(payload: &str, default_slot: i64) -> Result<ParsedPayload, String> {
    let trimmed = payload.trim();
    if trimmed.is_empty() {
        return Err("empty input".to_string());
    }
    // 1) Try raw 39-byte Meris SysEx hex (e.g. copied from SysEx Librarian or another app).
    if !trimmed.starts_with('{') {
        if let Some(clean) = clean_hex(trimmed) {
            if is_valid_meris_sysex(&clean) {
                let slot = detect_meris_slot(&clean)
                    .or_else(|| if (0..=4).contains(&default_slot) { Some(default_slot) } else { None })
                    .ok_or_else(|| "cannot detect Meris pedal slot from SysEx".to_string())?;
                let norm = normalize_meris_sysex(&clean, slot);
                return Ok(ParsedPayload {
                    has_presets: true,
                    presets: vec![(slot, format!("{} import", pedal_name(slot)), norm)],
                    has_macros: false,
                    macros: Vec::new(),
                });
            }
        }
        return Err("expected macrocosm-v1 JSON or 39-byte Meris SysEx hex".to_string());
    }

    // 2) Parse macrocosm-v1 JSON bundle.
    let val: Value = serde_json::from_str(trimmed).map_err(|e| format!("invalid JSON: {e}"))?;
    let obj = val.as_object().ok_or_else(|| "JSON root must be an object".to_string())?;
    if let Some(fmt) = obj.get("format").and_then(Value::as_str) {
        if fmt != "macrocosm-v1" {
            return Err(format!("unsupported bundle format {fmt:?}"));
        }
    }

    let mut out = ParsedPayload {
        has_presets: false,
        presets: Vec::new(),
        has_macros: false,
        macros: Vec::new(),
    };

    if let Some(arr) = obj.get("presets").and_then(Value::as_array) {
        out.has_presets = true;
        for item in arr {
            let Some(m) = item.as_object() else { continue };
            let Some(raw_hex) = m.get("sysex").and_then(Value::as_str) else { continue };
            let Some(clean) = clean_hex(raw_hex) else { continue };
            if !is_valid_meris_sysex(&clean) {
                continue;
            }
            let explicit_slot = m
                .get("slot")
                .and_then(Value::as_i64)
                .filter(|s| (0..=4).contains(s))
                .or_else(|| {
                    m.get("pedal")
                        .and_then(Value::as_str)
                        .and_then(slot_from_pedal_name)
                        .filter(|s| (0..=4).contains(s))
                });
            let slot = explicit_slot
                .or_else(|| detect_meris_slot(&clean))
                .or_else(|| if (0..=4).contains(&default_slot) { Some(default_slot) } else { None });
            let Some(slot) = slot else { continue };
            let norm = normalize_meris_sysex(&clean, slot);
            let name = clean_name(
                m.get("name").and_then(Value::as_str).unwrap_or(""),
                &format!("{} import", pedal_name(slot)),
            );
            out.presets.push((slot, name, norm));
        }
    }

    if let Some(arr) = obj.get("macros").and_then(Value::as_array) {
        out.has_macros = true;
        for item in arr {
            let Some(m) = item.as_object() else { continue };
            let name = clean_name(m.get("name").and_then(Value::as_str).unwrap_or(""), "Imported macro");
            let mut entries = BTreeMap::new();
            if let Some(emap) = m.get("entries").and_then(Value::as_object) {
                for (k_str, v_val) in emap {
                    let Ok(k) = k_str.parse::<i64>() else { continue };
                    let raw_v = match v_val {
                        Value::String(s) => s.clone(),
                        Value::Number(n) => n.to_string(),
                        _ => continue,
                    };
                    if (0..=4).contains(&k) {
                        let norm = normalize_meris_sysex(&raw_v, k);
                        if !norm.is_empty() {
                            entries.insert(k, norm);
                        }
                    } else {
                        let clean_v = clean_macro_val(&raw_v);
                        if !clean_v.is_empty() {
                            entries.insert(k, clean_v);
                        }
                    }
                }
            }
            out.macros.push((name, entries));
        }
    }

    if !out.has_presets && !out.has_macros {
        return Err("bundle contains no presets or macros".to_string());
    }
    Ok(out)
}

fn apply_import(
    user_presets: &str,
    user_macros: &str,
    payload: &str,
    default_slot: i64,
    replace: bool,
) -> Result<(String, String, usize, usize, usize), String> {
    let parsed = parse_payload(payload, default_slot)?;

    let mut presets = if replace && parsed.has_presets {
        Vec::new()
    } else {
        parse_preset_rows(user_presets)
    };
    let mut added_presets = 0usize;
    let mut skipped = 0usize;
    for (slot, name, hex) in parsed.presets {
        if presets.iter().any(|r| r.0 == slot && r.1 == name && r.2 == hex) {
            skipped += 1;
            continue;
        }
        let final_name = unique_preset_name(&presets, slot, &name);
        presets.push((slot, final_name, hex));
        added_presets += 1;
    }

    let mut macros = if replace && parsed.has_macros {
        Vec::new()
    } else {
        parse_macro_rows(user_macros)
    };
    let mut added_macros = 0usize;
    for (name, entries) in parsed.macros {
        if macros.iter().any(|r| r.0 == name && r.1 == entries) {
            skipped += 1;
            continue;
        }
        let final_name = unique_macro_name(&macros, &name);
        macros.push((final_name, entries));
        added_macros += 1;
    }

    Ok((
        join_preset_rows(&presets),
        join_macro_rows(&macros),
        added_presets,
        added_macros,
        skipped,
    ))
}

/// Merge or replace `user_presets` from a `macrocosm-v1` JSON bundle or raw 39-byte Meris SysEx hex.
pub fn import_presets(user_presets: &str, payload: &str, default_slot: i64, replace: bool) -> String {
    match apply_import(user_presets, "", payload, default_slot, replace) {
        Ok((presets, _, _, _, _)) => presets,
        Err(_) => user_presets.to_string(),
    }
}

/// Merge or replace `user_macros` from a `macrocosm-v1` JSON bundle.
pub fn import_macros(user_macros: &str, payload: &str, replace: bool) -> String {
    match apply_import("", user_macros, payload, -1, replace) {
        Ok((_, macros, _, _, _)) => macros,
        Err(_) => user_macros.to_string(),
    }
}

/// Human-readable status summary for an import/restore operation ("error: ..." on invalid input).
pub fn import_summary(
    user_presets: &str,
    user_macros: &str,
    payload: &str,
    default_slot: i64,
    replace: bool,
) -> String {
    match apply_import(user_presets, user_macros, payload, default_slot, replace) {
        Ok((_, _, ap, am, skipped)) => {
            let verb = if replace { "Restored" } else { "Imported" };
            if skipped > 0 {
                format!("{verb} {ap} preset(s), {am} macro(s) ({skipped} duplicate(s) skipped)")
            } else {
                format!("{verb} {ap} preset(s), {am} macro(s)")
            }
        }
        Err(e) => format!("error: {e}"),
    }
}

/// Extract a setting field ("channels", "mc8_channel", "ml10x_channel", "nux_channel", "ml10x_loops", "custom_loops")
/// from a `macrocosm-v1` backup JSON, returning `fallback` when absent or invalid.
pub fn import_setting(payload: &str, key: &str, fallback: &str) -> String {
    let Ok(val) = serde_json::from_str::<Value>(payload.trim()) else {
        return fallback.to_string();
    };
    let Some(s) = val.get("settings").and_then(Value::as_object) else {
        return fallback.to_string();
    };
    match s.get(key) {
        Some(Value::String(v)) => v.clone(),
        Some(Value::Number(n)) => n.to_string(),
        _ => fallback.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ENZO_HEX: &str = "f00020100001032601067b7f217b3900547f0066007f007f007f407b7f217b3900547f006600f7";
    const HEDRA_BAD_ID: &str = "f0002010000100260100005f0b00000000000000007f003f0078000000000000000000000000f7";
    const HEDRA_FIXED: &str = "f0002010000104260100005f0b00000000000000007f003f0078000000000000000000000000f7";

    #[test]
    fn roundtrip_single_preset_and_idempotent_merge() {
        let json = export_preset(0, "Test Enzo", ENZO_HEX);
        let p1 = import_presets("", &json, 0, false);
        assert_eq!(p1, format!("0|Test Enzo|{ENZO_HEX}\n"));
        // Re-importing the exact same preset is a no-op
        let p2 = import_presets(&p1, &json, 0, false);
        assert_eq!(p2, p1);
        let sum = import_summary(&p1, "", &json, 0, false);
        assert!(sum.contains("Imported 0 preset(s)"), "got {sum}");
        assert!(sum.contains("1 duplicate(s) skipped"), "got {sum}");
    }

    #[test]
    fn fixes_wrong_meris_pedal_byte6_when_slot_explicit() {
        let bundle = json!({
            "format": "macrocosm-v1",
            "kind": "preset",
            "presets": [{ "pedal": "Hedra", "name": "OCTAVE 2", "sysex": HEDRA_BAD_ID }]
        })
        .to_string();
        let imported = import_presets("", &bundle, -1, false);
        assert_eq!(imported, format!("1|OCTAVE 2|{HEDRA_FIXED}\n"));
    }

    #[test]
    fn raw_sysex_hex_auto_detects_pedal_slot() {
        let spaced = "F0 00 20 10 00 01 03 26 01 06 7B 7F 21 7B 39 00 54 7F 00 66 00 7F 00 7F 00 7F 40 7B 7F 21 7B 39 00 54 7F 00 66 00 F7";
        let imported = import_presets("", spaced, 1, false);
        assert_eq!(imported, format!("0|Enzo import|{ENZO_HEX}\n"));
    }

    #[test]
    fn roundtrip_full_backup_and_macro_merge() {
        let user_presets = format!("0|Lead|{ENZO_HEX}\n");
        let user_macros = format!("Big Pad|0={ENZO_HEX};5=31;60=2;61=3\n");
        let backup = export_backup(&user_presets, &user_macros, "010203040506", 15, 16, "A,B,,,,", "RAT|A+\nBig Muff|A-\n");
        assert_eq!(import_presets("", &backup, -1, false), user_presets);
        assert_eq!(import_macros("", &backup, false), user_macros);
        assert_eq!(import_setting(&backup, "mc8_channel", "1"), "15");
        assert_eq!(import_setting(&backup, "ml10x_loops", ""), "A,B,,,,");
        assert_eq!(import_setting(&backup, "custom_loops", ""), "RAT|A+\nBig Muff|A-\n");
        // Legacy backups lacking nux_channel fall back cleanly to default "7"
        assert_eq!(import_setting(&backup, "nux_channel", "7"), "7");

        let backup_v2 = export_backup_v2(
            &user_presets,
            &user_macros,
            "010203040506",
            15,
            16,
            9,
            "A,B,NONE,NONE,NONE,NONE,E RING",
            "RAT|A+\nBig Muff|A-\n",
        );
        assert_eq!(import_presets("", &backup_v2, -1, false), user_presets);
        assert_eq!(import_macros("", &backup_v2, false), user_macros);
        assert_eq!(import_setting(&backup_v2, "nux_channel", "7"), "9");
        assert_eq!(import_setting(&backup_v2, "ml10x_loops", ""), "A,B,NONE,NONE,NONE,NONE,E RING");
    }

    #[test]
    fn name_collision_disambiguates_instead_of_overwriting() {
        let other = format!("{}05{}", &ENZO_HEX[..18], &ENZO_HEX[20..]);
        let existing = format!("0|Lead|{ENZO_HEX}\n");
        let json = export_preset(0, "Lead", &other);
        let merged = import_presets(&existing, &json, 0, false);
        assert!(merged.contains(&format!("0|Lead|{ENZO_HEX}\n")));
        assert!(merged.contains(&format!("0|Lead (2)|{other}\n")));
    }
}
