#![allow(dead_code)]
//! Morningstar MC8 Pro (v3.14.0) and ML10X rev B (v1.2.0) SysEx encoders.
//!
//! Pure, decoupled codecs verified byte-for-byte against real hardware captures
//! (see `docs/morningstar-sysex.md`). Used by both `macrocosm_gpui` bindings
//! and the composed `midi_mcp` MCP server.

const SOX: u8 = 0xF0;
const EOX: u8 = 0xF7;
const MANF: [u8; 3] = [0x00, 0x21, 0x24];
const MODEL_PROBE: u8 = 0x00;
const MODEL_ML10X: u8 = 0x07;
const MODEL_MC8PRO: u8 = 0x08;
const SEG_MARK: u8 = 0x7F;

fn decode_hex(hex: &str) -> Result<Vec<u8>, String> {
    let digits: Vec<char> = hex.chars().filter(|c| !c.is_whitespace()).collect();
    if digits.len() % 2 != 0 {
        return Err(format!("odd number of hex digits ({})", digits.len()));
    }
    let mut out = Vec::with_capacity(digits.len() / 2);
    for pair in digits.chunks(2) {
        let hi = pair[0]
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex char {:?}", pair[0]))?;
        let lo = pair[1]
            .to_digit(16)
            .ok_or_else(|| format!("invalid hex char {:?}", pair[1]))?;
        out.push(((hi << 4) | lo) as u8);
    }
    Ok(out)
}

fn encode_hex(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for &b in bytes {
        s.push_str(&format!("{b:02x}"));
    }
    s
}

/// Morningstar 7-bit XOR checksum over `frame[0..len-2]` (including leading `0xF0`).
fn checksum(frame: &[u8]) -> u8 {
    let mut acc = 0u8;
    for &b in &frame[..frame.len().saturating_sub(2)] {
        acc ^= b;
    }
    acc & 0x7F
}

fn finalize(mut body: Vec<u8>) -> Vec<u8> {
    body.push(0);
    body.push(EOX);
    let cs = checksum(&body);
    let n = body.len();
    body[n - 2] = cs;
    body
}

fn push_header(out: &mut Vec<u8>, model: u8, p: [u8; 8]) {
    out.push(SOX);
    out.extend_from_slice(&MANF);
    out.push(model & 0x7F);
    out.push(0);
    for b in p {
        out.push(b & 0x7F);
    }
    out.push(0);
    out.push(0);
}

fn push_seg(out: &mut Vec<u8>, id: u8, data: &[u8]) {
    out.push(SEG_MARK);
    out.push(id & 0x7F);
    out.push((data.len() as u8) & 0x7F);
    for &b in data {
        out.push(b & 0x7F);
    }
}

fn push_ascii_padded(out: &mut Vec<u8>, s: &str, width: usize) {
    let mut count = 0;
    for b in s.bytes() {
        if count >= width {
            break;
        }
        let clean = if (0x20..=0x7E).contains(&b) { b } else { b' ' };
        out.push(clean);
        count += 1;
    }
    while count < width {
        out.push(b' ');
        count += 1;
    }
}

/// Compute Morningstar XOR checksum of a full `F0 ... cs F7` hex string, or -1 on invalid hex.
pub fn checksum_hex(hex: &str) -> i64 {
    match decode_hex(hex) {
        Ok(b) if b.len() >= 3 => checksum(&b) as i64,
        _ => -1,
    }
}

/// Number of newline-separated lines in a `ui_watch` payload.
pub fn ui_count(payload: &str) -> i64 {
    if payload.is_empty() {
        0
    } else {
        payload.lines().count() as i64
    }
}

/// Tab-separated field `col` on 0-based line `row` of a `ui_watch` payload ("" if absent).
pub fn ui_field(payload: &str, row: i64, col: i64) -> String {
    if row < 0 || col < 0 {
        return String::new();
    }
    payload
        .lines()
        .nth(row as usize)
        .and_then(|line| line.split('\t').nth(col as usize))
        .unwrap_or("")
        .to_string()
}

/// Format MC8 Pro 0-based preset index (0..=23) as "A".."X".
pub fn preset_letter(preset: i64) -> String {
    if (0..26).contains(&preset) {
        ((b'A' + preset as u8) as char).to_string()
    } else {
        format!("#{preset}")
    }
}

/// Sanitize an ML10X edge list for safe storage inside a `user_macros` row:
/// replaces `;` with `,` and strips `|`, `=`, and newlines (the `user_macros` delimiters).
pub fn clean_edges(edges: &str) -> String {
    edges
        .replace(';', ",")
        .replace(['|', '=', '\r', '\n'], "")
        .trim()
        .to_string()
}

/// Sanitize free text (such as an ML10X preset name) for safe storage inside a `user_macros` row.
pub fn clean_text(text: &str) -> String {
    text.replace(['|', ';', '=', '\r', '\n'], " ")
        .trim()
        .to_string()
}

fn hex_byte_at(hex: &str, idx: usize) -> i64 {
    decode_hex(hex)
        .ok()
        .and_then(|b| b.get(idx).copied())
        .map(i64::from)
        .unwrap_or(0)
}

fn parse_macro_entries(user_macros: &str, macro_name: &str) -> Vec<(i64, String)> {
    for line in user_macros.lines() {
        let Some((name, rest)) = line.split_once('|') else {
            continue;
        };
        if name == macro_name {
            return rest
                .split(';')
                .filter(|e| !e.is_empty())
                .filter_map(|e| {
                    let (k, v) = e.split_once('=')?;
                    Some((k.parse::<i64>().ok()?, v.to_string()))
                })
                .collect();
        }
    }
    Vec::new()
}

const PEDAL_SHORT_NAMES: [&str; 7] = ["ENZO", "HEDRA", "POLYMOON", "MERCURY7", "OTTOBIT", "MOBIUS", "NUX"];

const ML10X_LOOP_CHOICES: [&str; 16] = [
    "NONE", "A", "B", "C", "D", "E",
    "A TIP", "A RING", "B TIP", "B RING", "C TIP", "C RING", "D TIP", "D RING", "E TIP", "E RING",
];

/// Stepper order for custom non-MIDI loops: mono split loops (Tip / Ring) first, then stereo.
const CUSTOM_LOOP_STEP_ORDER: [&str; 16] = [
    "NONE",
    "A TIP", "A RING", "B TIP", "B RING", "C TIP", "C RING", "D TIP", "D RING", "E TIP", "E RING",
    "A", "B", "C", "D", "E",
];

fn normalize_loop_choice(val: &str) -> &'static str {
    let up = val.trim().to_ascii_uppercase();
    match up.as_str() {
        "A" => "A",
        "B" => "B",
        "C" => "C",
        "D" => "D",
        "E" => "E",
        "A TIP" | "A_TIP" | "A+" => "A TIP",
        "A RING" | "A_RING" | "A-" => "A RING",
        "B TIP" | "B_TIP" | "B+" => "B TIP",
        "B RING" | "B_RING" | "B-" => "B RING",
        "C TIP" | "C_TIP" | "C+" => "C TIP",
        "C RING" | "C_RING" | "C-" => "C RING",
        "D TIP" | "D_TIP" | "D+" => "D TIP",
        "D RING" | "D_RING" | "D-" => "D RING",
        "E TIP" | "E_TIP" | "E+" => "E TIP",
        "E RING" | "E_RING" | "E-" => "E RING",
        _ => "NONE",
    }
}

fn is_stereo_loop(norm: &str) -> bool {
    matches!(norm, "A" | "B" | "C" | "D" | "E")
}

fn is_mono_loop(norm: &str) -> bool {
    norm != "NONE" && !is_stereo_loop(norm)
}

/// Available ML10X loop wiring choices for a pedal dropdown in MAIN MENU.
pub fn ml10x_loop_options() -> Vec<String> {
    ML10X_LOOP_CHOICES.iter().map(|s| (*s).to_string()).collect()
}

/// Return the stored ML10X loop assignment ("NONE", "A".."E", "A+".."E-") for pedal slot 0..=6 (slot 6 = NUX Looper).
pub fn ml10x_loop_get(loops: &str, slot: i64) -> String {
    if !(0..=6).contains(&slot) {
        return "NONE".to_string();
    }
    loops
        .split(',')
        .nth(slot as usize)
        .map(normalize_loop_choice)
        .unwrap_or("NONE")
        .to_string()
}

/// Update pedal slot 0..=6's ML10X loop assignment and return the canonical CSV string
/// (6 entries when slot 6 is "NONE" for backward compatibility; 7 entries when slot 6 is mapped).
pub fn ml10x_loop_set(loops: &str, slot: i64, val: &str) -> String {
    let mut slots: Vec<&'static str> = (0..7)
        .map(|i| {
            loops
                .split(',')
                .nth(i)
                .map(normalize_loop_choice)
                .unwrap_or("NONE")
        })
        .collect();
    if (0..=6).contains(&slot) {
        slots[slot as usize] = normalize_loop_choice(val);
    }
    if slots[6] == "NONE" {
        slots[..6].join(",")
    } else {
        slots.join(",")
    }
}

/// Sanitize a custom non-MIDI loop name so it is safe in `custom_loops` ("name|loop\n") and macro key 68 CSV.
pub fn custom_loop_clean_name(name: &str) -> String {
    name.replace(['|', ';', '=', ',', '\r', '\n'], " ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn parse_custom_loops(custom: &str) -> Vec<(String, &'static str)> {
    custom
        .lines()
        .filter_map(|l| {
            let (raw_name, raw_loop) = l.split_once('|')?;
            let name = custom_loop_clean_name(raw_name);
            if name.is_empty() {
                return None;
            }
            Some((name, normalize_loop_choice(raw_loop)))
        })
        .collect()
}

fn join_custom_loops(rows: &[(String, &'static str)]) -> String {
    rows.iter().map(|(n, lid)| format!("{n}|{lid}\n")).collect()
}

pub fn custom_loop_count(custom: &str) -> i64 {
    parse_custom_loops(custom).len() as i64
}

pub fn custom_loop_name_at(custom: &str, idx: i64) -> String {
    if idx < 0 {
        return String::new();
    }
    parse_custom_loops(custom)
        .into_iter()
        .nth(idx as usize)
        .map(|(n, _)| n)
        .unwrap_or_default()
}

pub fn custom_loop_id_at(custom: &str, idx: i64) -> String {
    if idx < 0 {
        return "NONE".to_string();
    }
    parse_custom_loops(custom)
        .into_iter()
        .nth(idx as usize)
        .map(|(_, lid)| lid.to_string())
        .unwrap_or_else(|| "NONE".to_string())
}

pub fn custom_loop_add(custom: &str, name: &str, loop_id: &str) -> String {
    let clean = custom_loop_clean_name(name);
    if clean.is_empty() {
        return custom.to_string();
    }
    let mut rows = parse_custom_loops(custom);
    if rows.iter().any(|(n, _)| n.eq_ignore_ascii_case(&clean)) {
        return join_custom_loops(&rows);
    }
    rows.push((clean, normalize_loop_choice(loop_id)));
    join_custom_loops(&rows)
}

pub fn custom_loop_set_loop(custom: &str, name: &str, loop_id: &str) -> String {
    let norm = normalize_loop_choice(loop_id);
    let mut rows = parse_custom_loops(custom);
    for (n, lid) in &mut rows {
        if n == name {
            *lid = norm;
        }
    }
    join_custom_loops(&rows)
}

pub fn custom_loop_step_loop(custom: &str, name: &str, delta: i64) -> String {
    let mut rows = parse_custom_loops(custom);
    let len = CUSTOM_LOOP_STEP_ORDER.len() as i64;
    for (n, lid) in &mut rows {
        if n == name {
            let cur = CUSTOM_LOOP_STEP_ORDER
                .iter()
                .position(|&x| x == *lid)
                .unwrap_or(0) as i64;
            let next = (cur + delta).rem_euclid(len) as usize;
            *lid = CUSTOM_LOOP_STEP_ORDER[next];
        }
    }
    join_custom_loops(&rows)
}

pub fn custom_loop_rename(custom: &str, old_name: &str, new_name: &str) -> String {
    let clean = custom_loop_clean_name(new_name);
    if clean.is_empty() {
        return custom.to_string();
    }
    let mut rows = parse_custom_loops(custom);
    let collides = rows
        .iter()
        .any(|(n, _)| n != old_name && n.eq_ignore_ascii_case(&clean));
    if collides {
        return join_custom_loops(&rows);
    }
    for (n, _) in &mut rows {
        if n == old_name {
            *n = clean.clone();
        }
    }
    join_custom_loops(&rows)
}

pub fn custom_loop_remove(custom: &str, name: &str) -> String {
    let rows: Vec<_> = parse_custom_loops(custom)
        .into_iter()
        .filter(|(n, _)| n != name)
        .collect();
    join_custom_loops(&rows)
}

fn parse_all_macro_rows(macros: &str) -> Vec<(String, std::collections::BTreeMap<i64, String>)> {
    macros
        .lines()
        .filter_map(|l| {
            let (name, rest) = l.split_once('|')?;
            let entries = rest
                .split(';')
                .filter(|e| !e.is_empty())
                .filter_map(|e| {
                    let (k, v) = e.split_once('=')?;
                    Some((k.parse::<i64>().ok()?, v.to_string()))
                })
                .collect();
            Some((name.to_string(), entries))
        })
        .collect()
}

fn join_all_macro_rows(rows: &[(String, std::collections::BTreeMap<i64, String>)]) -> String {
    rows.iter()
        .map(|(n, m)| {
            let entries = m
                .iter()
                .map(|(k, v)| format!("{k}={v}"))
                .collect::<Vec<_>>()
                .join(";");
            format!("{n}|{entries}\n")
        })
        .collect()
}

fn parse_macro_custom_names(val: &str) -> Vec<String> {
    val.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .collect()
}

/// True when custom loop `loop_name` is toggled active in macro `macro_name` (key 68).
pub fn macro_custom_has(macros: &str, macro_name: &str, loop_name: &str) -> bool {
    let entries = parse_macro_entries(macros, macro_name);
    entries
        .iter()
        .find(|(k, _)| *k == 68)
        .is_some_and(|(_, v)| parse_macro_custom_names(v).iter().any(|n| n == loop_name))
}

/// Toggle custom loop `loop_name` in/out of macro `macro_name` (key 68).
pub fn macro_custom_toggle(macros: &str, macro_name: &str, loop_name: &str) -> String {
    let clean = custom_loop_clean_name(loop_name);
    if clean.is_empty() {
        return macros.to_string();
    }
    let mut rows = parse_all_macro_rows(macros);
    for (n, entries) in &mut rows {
        if n == macro_name {
            let mut active = entries
                .get(&68)
                .map(|v| parse_macro_custom_names(v))
                .unwrap_or_default();
            let before = active.len();
            active.retain(|x| x != &clean);
            if active.len() == before {
                active.push(clean.clone());
            }
            if active.is_empty() {
                entries.remove(&68);
            } else {
                entries.insert(68, active.join(","));
            }
        }
    }
    join_all_macro_rows(&rows)
}

/// Propagate a custom loop rename across all macros' key 68 entries.
pub fn macro_custom_rename_all(macros: &str, old_name: &str, new_name: &str) -> String {
    let clean = custom_loop_clean_name(new_name);
    if clean.is_empty() || clean == old_name {
        return macros.to_string();
    }
    let mut rows = parse_all_macro_rows(macros);
    for (_, entries) in &mut rows {
        if let Some(raw) = entries.get(&68).cloned() {
            let mut updated = Vec::new();
            for item in parse_macro_custom_names(&raw) {
                let next = if item == old_name { clean.clone() } else { item };
                if !updated.contains(&next) {
                    updated.push(next);
                }
            }
            if updated.is_empty() {
                entries.remove(&68);
            } else {
                entries.insert(68, updated.join(","));
            }
        }
    }
    join_all_macro_rows(&rows)
}

/// Remove a deleted custom loop from all macros' key 68 entries.
pub fn macro_custom_remove_all(macros: &str, loop_name: &str) -> String {
    let mut rows = parse_all_macro_rows(macros);
    for (_, entries) in &mut rows {
        if let Some(raw) = entries.get(&68).cloned() {
            let updated: Vec<String> = parse_macro_custom_names(&raw)
                .into_iter()
                .filter(|x| x != loop_name)
                .collect();
            if updated.is_empty() {
                entries.remove(&68);
            } else {
                entries.insert(68, updated.join(","));
            }
        }
    }
    join_all_macro_rows(&rows)
}

/// Human-readable label for a loop token (e.g. "A: ENZO", "A TIP: RAT", "A: RAT/BIG MUFF", or "A" if unmapped).
pub fn ml10x_loop_pedal_label(loops: &str, custom: &str, loop_id: &str) -> String {
    let norm = normalize_loop_choice(loop_id);
    if norm == "NONE" {
        return loop_id.trim().to_ascii_uppercase();
    }
    let mut names: Vec<String> = Vec::new();
    let matches_token = |assigned: &str| -> bool {
        if assigned == "NONE" {
            return false;
        }
        if is_stereo_loop(norm) {
            assigned == norm
                || assigned == format!("{norm} TIP")
                || assigned == format!("{norm} RING")
        } else {
            assigned == norm || (is_stereo_loop(assigned) && norm.starts_with(assigned))
        }
    };
    for (s, short) in PEDAL_SHORT_NAMES.iter().enumerate() {
        let assigned = ml10x_loop_get(loops, s as i64);
        if matches_token(&assigned) {
            names.push((*short).to_string());
        }
    }
    for (cname, assigned) in parse_custom_loops(custom) {
        if matches_token(assigned) {
            names.push(cname.to_ascii_uppercase());
        }
    }
    if names.is_empty() {
        norm.to_string()
    } else {
        format!("{norm}: {}", names.join("/"))
    }
}

fn ml10x_loop_buttons_list(loops: &str, custom: &str, edges: &str) -> Vec<&'static str> {
    const LETTERS: [(&str, &str, &str); 5] = [
        ("A", "A TIP", "A RING"),
        ("B", "B TIP", "B RING"),
        ("C", "C TIP", "C RING"),
        ("D", "D TIP", "D RING"),
        ("E", "E TIP", "E RING"),
    ];
    let custom_rows = parse_custom_loops(custom);
    let chain_steps = parse_linear_chain(edges).unwrap_or_default();
    let mut out = Vec::new();
    for &(st, plus, minus) in &LETTERS {
        let has_mono_midi = (0..7).any(|s| {
            let a = ml10x_loop_get(loops, s);
            a == plus || a == minus
        });
        let has_mono_custom = custom_rows.iter().any(|(_, lid)| *lid == plus || *lid == minus);
        let has_mono_chain = chain_steps.iter().any(|(tok, _)| tok == plus || tok == minus);
        if has_mono_midi || has_mono_custom || has_mono_chain {
            out.push(plus);
            out.push(minus);
        } else {
            out.push(st);
        }
    }
    out
}

/// Number of loop toggle buttons in EDIT MACRO -> ML10X (5..=10, splitting any loop with mono assignments into + / -).
pub fn ml10x_loop_button_count(loops: &str, custom: &str, edges: &str) -> i64 {
    ml10x_loop_buttons_list(loops, custom, edges).len() as i64
}

/// Loop token ("A".."E" or "A+".."E-") for button `idx` in EDIT MACRO -> ML10X.
pub fn ml10x_loop_button_at(loops: &str, custom: &str, edges: &str, idx: i64) -> String {
    if idx < 0 {
        return String::new();
    }
    ml10x_loop_buttons_list(loops, custom, edges)
        .get(idx as usize)
        .copied()
        .unwrap_or("")
        .to_string()
}

fn loop_token_tip_id(tok: &str) -> Option<u8> {
    match tok {
        "A" | "A TIP" | "A+" => Some(0x04),
        "B" | "B TIP" | "B+" => Some(0x05),
        "C" | "C TIP" | "C+" => Some(0x06),
        "D" | "D TIP" | "D+" => Some(0x07),
        "E" | "E TIP" | "E+" => Some(0x08),
        _ => None,
    }
}

fn loop_token_ring_id(tok: &str) -> Option<u8> {
    match tok {
        "A" | "A RING" | "A-" => Some(0x09),
        "B" | "B RING" | "B-" => Some(0x0A),
        "C" | "C RING" | "C-" => Some(0x0B),
        "D" | "D RING" | "D-" => Some(0x0C),
        "E" | "E RING" | "E-" => Some(0x0D),
        _ => None,
    }
}

fn ml10x_id_slug(id: u8) -> &'static str {
    match id {
        0x00 => "input_tip",
        0x01 => "input_ring",
        0x02 => "output_tip",
        0x03 => "output_ring",
        0x04 => "a_tip",
        0x05 => "b_tip",
        0x06 => "c_tip",
        0x07 => "d_tip",
        0x08 => "e_tip",
        0x09 => "a_ring",
        0x0A => "b_ring",
        0x0B => "c_ring",
        0x0C => "d_ring",
        0x0D => "e_ring",
        _ => "unknown",
    }
}

fn ml10x_id_mono_token(id: u8) -> Option<&'static str> {
    match id {
        0x04 => Some("A TIP"),
        0x05 => Some("B TIP"),
        0x06 => Some("C TIP"),
        0x07 => Some("D TIP"),
        0x08 => Some("E TIP"),
        0x09 => Some("A RING"),
        0x0A => Some("B RING"),
        0x0B => Some("C RING"),
        0x0C => Some("D RING"),
        0x0D => Some("E RING"),
        _ => None,
    }
}

fn ml10x_tip_id_stereo_letter(id: u8) -> Option<&'static str> {
    match id {
        0x04 => Some("A"),
        0x05 => Some("B"),
        0x06 => Some("C"),
        0x07 => Some("D"),
        0x08 => Some("E"),
        _ => None,
    }
}

fn chain_steps_to_edges(steps: &[(String, bool)]) -> String {
    let mut tip_chain: Vec<(u8, bool)> = Vec::new();
    let mut ring_chain: Vec<(u8, bool)> = Vec::new();
    for (tok, bypassed) in steps {
        let norm = normalize_loop_choice(tok);
        if is_stereo_loop(norm) {
            // Stereo TRS loop ("A".."E"): tip on tip_chain, ring on ring_chain.
            if let Some(id) = loop_token_tip_id(norm) {
                tip_chain.push((id, *bypassed));
            }
            if let Some(id) = loop_token_ring_id(norm) {
                ring_chain.push((id, *bypassed));
            }
        } else if let Some(id) = loop_token_tip_id(norm).or_else(|| loop_token_ring_id(norm)) {
            // Mono split loop ("A TIP".."E RING"): run in series on the mono (tip) signal path so e.g.
            // A TIP (RAT) -> A RING (BIG MUFF) chains cleanly in order on a mono guitar input.
            tip_chain.push((id, *bypassed));
        }
    }
    let mut edges = Vec::new();
    if !tip_chain.is_empty() {
        edges.push(format!("input_tip>{}", ml10x_id_slug(tip_chain[0].0)));
        for i in 0..tip_chain.len() {
            let (from, bypass) = tip_chain[i];
            let to = if i + 1 < tip_chain.len() { tip_chain[i + 1].0 } else { 0x02 };
            let suffix = if bypass { ":bypass" } else { "" };
            edges.push(format!("{}>{}{}", ml10x_id_slug(from), ml10x_id_slug(to), suffix));
        }
    }
    if !ring_chain.is_empty() {
        edges.push(format!("input_ring>{}", ml10x_id_slug(ring_chain[0].0)));
        for i in 0..ring_chain.len() {
            let (from, bypass) = ring_chain[i];
            let to = if i + 1 < ring_chain.len() { ring_chain[i + 1].0 } else { 0x03 };
            let suffix = if bypass { ":bypass" } else { "" };
            edges.push(format!("{}>{}{}", ml10x_id_slug(from), ml10x_id_slug(to), suffix));
        }
    }
    edges.join(", ")
}

fn parse_linear_chain(edges: &str) -> Option<Vec<(String, bool)>> {
    if edges.trim().is_empty() {
        return Some(Vec::new());
    }
    let hops = parse_ml10x_edges(edges).ok()?;
    let mut out_edges: [Vec<(u8, bool, usize)>; 14] = std::array::from_fn(|_| Vec::new());
    for (idx, &(from, to, bypass)) in hops.iter().enumerate() {
        if (from as usize) >= 14 || (to as usize) >= 14 {
            return None;
        }
        out_edges[from as usize].push((to, bypass, idx));
    }
    if out_edges.iter().any(|list| list.len() > 1) {
        return None;
    }

    let mut visited_edges = vec![false; hops.len()];
    let trace = |start: u8, end: u8, visited: &mut [bool]| -> Option<Vec<(u8, bool)>> {
        if out_edges[start as usize].is_empty() {
            return Some(Vec::new());
        }
        let mut nodes = Vec::new();
        let mut seen = [false; 14];
        seen[start as usize] = true;
        let (mut cur, _start_byp, first_edge) = out_edges[start as usize][0];
        visited[first_edge] = true;
        while cur != end {
            if cur < 0x04 || cur > 0x0D || seen[cur as usize] {
                return None;
            }
            seen[cur as usize] = true;
            let next_list = &out_edges[cur as usize];
            if next_list.len() != 1 {
                return None;
            }
            let (next, bypass, edge_idx) = next_list[0];
            visited[edge_idx] = true;
            nodes.push((cur, bypass));
            cur = next;
        }
        Some(nodes)
    };

    let tip = trace(0x00, 0x02, &mut visited_edges)?;
    let ring = trace(0x01, 0x03, &mut visited_edges)?;
    if !visited_edges.into_iter().all(|v| v) {
        return None;
    }

    let mut steps = Vec::new();
    let mut ti = 0usize;
    let mut ri = 0usize;
    while ti < tip.len() && ri < ring.len() {
        let (t_id, t_byp) = tip[ti];
        let (r_id, r_byp) = ring[ri];
        if (0x04..=0x08).contains(&t_id) && r_id == t_id + 5 && t_byp == r_byp {
            steps.push((ml10x_tip_id_stereo_letter(t_id)?.to_string(), t_byp));
            ti += 1;
            ri += 1;
        } else {
            let t_partner_later = (0x04..=0x08).contains(&t_id)
                && ring[ri..].iter().any(|&(id, byp)| id == t_id + 5 && byp == t_byp);
            if !t_partner_later {
                steps.push((ml10x_id_mono_token(t_id)?.to_string(), t_byp));
                ti += 1;
            } else {
                steps.push((ml10x_id_mono_token(r_id)?.to_string(), r_byp));
                ri += 1;
            }
        }
    }
    while ti < tip.len() {
        let (t_id, t_byp) = tip[ti];
        steps.push((ml10x_id_mono_token(t_id)?.to_string(), t_byp));
        ti += 1;
    }
    while ri < ring.len() {
        let (r_id, r_byp) = ring[ri];
        steps.push((ml10x_id_mono_token(r_id)?.to_string(), r_byp));
        ri += 1;
    }
    Some(steps)
}

/// Number of steps in a linear ML10X chain, 0 if empty, or -1 if custom/parallel/invalid edges.
pub fn ml10x_chain_count(edges: &str) -> i64 {
    match parse_linear_chain(edges) {
        Some(steps) => steps.len() as i64,
        None => -1,
    }
}

/// Loop token ("A".."E" or "A+".."E-") at 0-based index `idx` of a linear chain, or "".
pub fn ml10x_chain_loop_at(edges: &str, idx: i64) -> String {
    if idx < 0 {
        return String::new();
    }
    parse_linear_chain(edges)
        .and_then(|steps| steps.into_iter().nth(idx as usize))
        .map(|(tok, _)| tok)
        .unwrap_or_default()
}

/// Whether step `idx` in a linear ML10X chain is marked bypassed.
pub fn ml10x_chain_bypassed_at(edges: &str, idx: i64) -> bool {
    if idx < 0 {
        return false;
    }
    parse_linear_chain(edges)
        .and_then(|steps| steps.into_iter().nth(idx as usize))
        .map(|(_, byp)| byp)
        .unwrap_or(false)
}

/// Whether loop `loop_id` (e.g. "A", "B+") is present in `edges`.
pub fn ml10x_chain_has(edges: &str, loop_id: &str) -> bool {
    let norm = normalize_loop_choice(loop_id);
    if norm == "NONE" {
        return false;
    }
    if let Some(steps) = parse_linear_chain(edges) {
        return steps.iter().any(|(tok, _)| {
            tok == norm
                || (is_stereo_loop(norm) && (tok == &format!("{norm} TIP") || tok == &format!("{norm} RING")))
        });
    }
    let Ok(hops) = parse_ml10x_edges(edges) else {
        return false;
    };
    let tip = loop_token_tip_id(norm);
    let ring = loop_token_ring_id(norm);
    hops.iter().any(|&(f, t, _)| {
        tip.is_some_and(|id| f == id || t == id) || ring.is_some_and(|id| f == id || t == id)
    })
}

/// Toggle `loop_id` in/out of a linear ML10X chain and return the updated edge string.
pub fn ml10x_chain_toggle(edges: &str, loop_id: &str) -> String {
    let norm = normalize_loop_choice(loop_id);
    if norm == "NONE" {
        return edges.to_string();
    }
    let mut steps = parse_linear_chain(edges).unwrap_or_default();
    let before = steps.len();
    steps.retain(|(tok, _)| {
        !(tok == norm
            || (is_stereo_loop(norm) && (tok == &format!("{norm} TIP") || tok == &format!("{norm} RING"))))
    });
    if steps.len() == before {
        steps.push((norm.to_string(), false));
    }
    chain_steps_to_edges(&steps)
}

/// Move step `idx` left (`delta = -1`) or right (`delta = 1`) in a linear ML10X chain.
pub fn ml10x_chain_move(edges: &str, idx: i64, delta: i64) -> String {
    let Some(mut steps) = parse_linear_chain(edges) else {
        return edges.to_string();
    };
    let target = idx + delta;
    if idx < 0 || target < 0 || (idx as usize) >= steps.len() || (target as usize) >= steps.len() {
        return edges.to_string();
    }
    steps.swap(idx as usize, target as usize);
    chain_steps_to_edges(&steps)
}

/// Toggle the Simple-mode `:bypass` flag on step `idx` of a linear ML10X chain.
pub fn ml10x_chain_toggle_bypass(edges: &str, idx: i64) -> String {
    let Some(mut steps) = parse_linear_chain(edges) else {
        return edges.to_string();
    };
    if idx < 0 || (idx as usize) >= steps.len() {
        return edges.to_string();
    }
    steps[idx as usize].1 = !steps[idx as usize].1;
    chain_steps_to_edges(&steps)
}

/// Convert the current linear chain (2+ loops) into an Advanced-mode parallel split graph.
pub fn ml10x_chain_make_parallel(edges: &str) -> String {
    let Some(steps) = parse_linear_chain(edges) else {
        return edges.to_string();
    };
    if steps.len() < 2 {
        return edges.to_string();
    }
    let mut out = Vec::new();
    for (tok, _) in &steps {
        let norm = normalize_loop_choice(tok);
        if is_stereo_loop(norm) {
            if let Some(id) = loop_token_tip_id(norm) {
                let slug = ml10x_id_slug(id);
                out.push(format!("input_tip>{slug}"));
                out.push(format!("{slug}>output_tip"));
            }
            if let Some(id) = loop_token_ring_id(norm) {
                let slug = ml10x_id_slug(id);
                out.push(format!("input_ring>{slug}"));
                out.push(format!("{slug}>output_ring"));
            }
        } else if let Some(id) = loop_token_tip_id(norm).or_else(|| loop_token_ring_id(norm)) {
            let slug = ml10x_id_slug(id);
            out.push(format!("input_tip>{slug}"));
            out.push(format!("{slug}>output_tip"));
        }
    }
    out.join(", ")
}

/// Build a linear ML10X edge string from all active MIDI pedals and active custom non-MIDI loops
/// in `macro_name` that have an ML10X loop mapped.
pub fn ml10x_chain_from_pedals(
    loops: &str,
    custom: &str,
    user_macros: &str,
    macro_name: &str,
    channels: &str,
) -> String {
    if macro_name.is_empty() {
        return String::new();
    }
    let entries = parse_macro_entries(user_macros, macro_name);
    let get = |key: i64| -> Option<&str> {
        entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str())
    };
    let mut picked: Vec<&'static str> = Vec::new();
    for s in 0..=5 {
        let ch = hex_byte_at(channels, s as usize);
        if !(1..=16).contains(&ch) {
            continue;
        }
        let active = if s == 5 {
            get(5)
                .and_then(|v| v.parse::<i64>().ok())
                .is_some_and(|p| (0..=199).contains(&p))
        } else {
            get(s).is_some_and(|h| !h.is_empty())
        };
        if !active {
            continue;
        }
        let tok = normalize_loop_choice(&ml10x_loop_get(loops, s));
        if tok != "NONE" && !picked.contains(&tok) {
            picked.push(tok);
        }
    }
    if get(6).is_some_and(|v| !v.is_empty()) {
        let tok = normalize_loop_choice(&ml10x_loop_get(loops, 6));
        if tok != "NONE" && !picked.contains(&tok) {
            picked.push(tok);
        }
    }
    let active_custom = get(68).map(parse_macro_custom_names).unwrap_or_default();
    for (cname, lid) in parse_custom_loops(custom) {
        if lid != "NONE" && active_custom.iter().any(|n| n == &cname) && !picked.contains(&lid) {
            picked.push(lid);
        }
    }
    // Order by physical ML10X loop A..E (stereo before Tip/Ring) for a predictable default signal path.
    let order_key = |tok: &str| -> (u8, u8) {
        let letter = tok.as_bytes().first().copied().unwrap_or(b'Z');
        let side = if is_stereo_loop(tok) {
            0
        } else if tok.ends_with("TIP") {
            1
        } else if tok.ends_with("RING") {
            2
        } else {
            3
        };
        (letter, side)
    };
    picked.sort_by_key(|t| order_key(t));
    // If a stereo loop (e.g. "A") is present, drop redundant mono halves ("A TIP"/"A RING").
    let filtered: Vec<(String, bool)> = picked
        .iter()
        .copied()
        .filter(|tok| {
            if is_mono_loop(tok) {
                let letter = &tok[..1];
                !picked.contains(&letter)
            } else {
                true
            }
        })
        .map(|tok| (tok.to_string(), false))
        .collect();
    chain_steps_to_edges(&filtered)
}

/// Validate ML10X routing edges: returns "" if empty or valid, or an error description.
pub fn ml10x_edges_error(edges: &str) -> String {
    if edges.trim().is_empty() {
        return String::new();
    }
    match parse_ml10x_edges(edges) {
        Ok(_) => String::new(),
        Err(e) => e,
    }
}

/// Count exact MC8 Pro message slots consumed by newline-separated message specs, or -1 if invalid.
pub fn mc8_message_slot_count(messages: &str) -> i64 {
    let mut total = 0i64;
    for raw_line in messages.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(hex) = line.strip_prefix("sysex:") {
            let Ok(mut bytes) = decode_hex(hex) else {
                return -1;
            };
            if bytes.first() == Some(&SOX) {
                bytes.remove(0);
            }
            if bytes.last() == Some(&EOX) {
                bytes.pop();
            }
            if bytes.is_empty() || bytes.len() > 128 {
                return -1;
            }
            total += (1 + bytes.len()).div_ceil(18) as i64;
        } else if line.starts_with("pc:") || line.starts_with("cc:") || line.starts_with("ml10x:") {
            total += 1;
        } else {
            return -1;
        }
    }
    total
}

fn loop_token_ctrl_slugs(tok: &str) -> Vec<&'static str> {
    let norm = normalize_loop_choice(tok);
    let mut out = Vec::new();
    if let Some(id) = loop_token_tip_id(norm) {
        out.push(ml10x_id_slug(id));
    }
    if let Some(id) = loop_token_ring_id(norm) {
        out.push(ml10x_id_slug(id));
    }
    out
}

/// Split configured custom non-MIDI loops into (engage_slugs, bypass_slugs) for `macro_name` (key 68).
fn macro_custom_ctrl_slugs(
    custom: &str,
    entries: &[(i64, String)],
) -> (Vec<&'static str>, Vec<&'static str>) {
    let active_names = entries
        .iter()
        .find(|(k, _)| *k == 68)
        .map(|(_, v)| parse_macro_custom_names(v))
        .unwrap_or_default();
    let rows = parse_custom_loops(custom);
    let mut engage: Vec<&'static str> = Vec::new();
    for (cname, lid) in &rows {
        if *lid != "NONE" && active_names.iter().any(|n| n == cname) {
            for slug in loop_token_ctrl_slugs(lid) {
                if !engage.contains(&slug) {
                    engage.push(slug);
                }
            }
        }
    }
    let mut bypass: Vec<&'static str> = Vec::new();
    for (cname, lid) in &rows {
        if *lid != "NONE" && !active_names.iter().any(|n| n == cname) {
            for slug in loop_token_ctrl_slugs(lid) {
                if !engage.contains(&slug) && !bypass.contains(&slug) {
                    bypass.push(slug);
                }
            }
        }
    }
    (engage, bypass)
}

fn compile_macro_mc8_messages(
    user_macros: &str,
    macro_name: &str,
    channels: &str,
    ml10x_channel: i64,
    custom: &str,
    override_edges: Option<&str>,
    override_ml_name: Option<&str>,
) -> String {
    if macro_name.is_empty() {
        return String::new();
    }
    let entries = parse_macro_entries(user_macros, macro_name);
    let get = |key: i64| -> Option<&str> {
        entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str())
    };
    let mut out = Vec::new();

    for s in 0..=4 {
        let ch = hex_byte_at(channels, s as usize);
        if !(1..=16).contains(&ch) {
            continue;
        }
        if let Some(hex) = get(s).filter(|h| !h.is_empty()) {
            out.push(format!("sysex:{hex}"));
        } else {
            out.push(format!("cc:{ch}:14:0"));
        }
    }

    let mobius_ch = hex_byte_at(channels, 5);
    if (1..=16).contains(&mobius_ch) {
        if let Some(prog) = get(5).and_then(|v| v.parse::<i64>().ok()).filter(|p| (0..=199).contains(p)) {
            out.push(format!("cc:{mobius_ch}:102:127"));
            out.push(format!("cc:{mobius_ch}:0:{}", prog / 128));
            out.push(format!("pc:{mobius_ch}:{}", prog % 128));
        } else {
            out.push(format!("cc:{mobius_ch}:102:0"));
        }
    }

    // Optional ML10X preset PC (key 67: 0..=127) on @ml10x_channel: works over 5-pin DIN & BLE Thru,
    // and when combined with Advanced embedded routing (06 02 7F) selects the target slot before saving!
    if (1..=16).contains(&ml10x_channel) {
        if let Some(pc) = get(67).and_then(|v| v.parse::<i64>().ok()).filter(|p| (0..=127).contains(p)) {
            out.push(format!("pc:{ml10x_channel}:{pc}"));
        }
    }

    let embed_ml10x = get(63) == Some("1");
    let ml10x_edges = override_edges.unwrap_or_else(|| get(65).unwrap_or("")).trim();
    if embed_ml10x && !ml10x_edges.is_empty() {
        let mode = get(64).unwrap_or("simple");
        let ml_name = override_ml_name
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .or_else(|| get(66).map(str::trim).filter(|s| !s.is_empty()))
            .unwrap_or(macro_name);
        let hex = if mode == "advanced" {
            // ML10X v1.2.0 ignores P3=0x00 for Advanced (06 02); P3=0x7F is required.
            ml10x_advanced(ml10x_edges, ml_name, true)
        } else {
            // Simple mode supports RAM-only live updates (06 00 00) with zero flash wear.
            ml10x_simple(ml10x_edges, ml_name, false)
        };
        if !hex.starts_with("error:") {
            out.push(format!("sysex:{hex}"));
        }
    } else {
        // When full ML10X routing isn't embedded, switch custom non-MIDI loops via lightweight
        // 1-slot M_ML10X engage/bypass messages (Omni device_id 0).
        let (engage, bypass) = macro_custom_ctrl_slugs(custom, &entries);
        if !engage.is_empty() {
            out.push(format!("ml10x:engage:{}:0", engage.join(",")));
        }
        if !bypass.is_empty() {
            out.push(format!("ml10x:bypass:{}:0", bypass.join(",")));
        }
    }

    out.join("\n")
}

/// Compile MC8 Pro message lines (`sysex:...`, `cc:...`, `pc:...`, `ml10x:...`) from a macro's `user_macros` row,
/// matching `recall_macro` (active Meris SysEx + bypassed Meris CC 14=0, Mobius engage+bank+PC or bypass CC 102=0),
/// optional ML10X preset PC (key 67 on `ml10x_channel`), and either embedded ML10X routing SysEx (keys 63..66) or
/// custom non-MIDI loop engage/bypass `ml10x:` messages (key 68 + `custom`).
pub fn build_macro_mc8_messages(
    user_macros: &str,
    macro_name: &str,
    channels: &str,
    ml10x_channel: i64,
    custom: &str,
) -> String {
    compile_macro_mc8_messages(user_macros, macro_name, channels, ml10x_channel, custom, None, None)
}

/// Live RAM-only Simple ML10X routing SysEx (`06 00 00`) for `recall_macro`, or "" if disabled / Advanced / invalid.
/// Never emits `06 02 7F` so live macro clicks never cause silent ML10X flash wear.
pub fn build_macro_ml10x_recall_sysex(user_macros: &str, macro_name: &str) -> String {
    if macro_name.is_empty() {
        return String::new();
    }
    let entries = parse_macro_entries(user_macros, macro_name);
    let get = |key: i64| -> Option<&str> {
        entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str())
    };
    if get(63) != Some("1") || get(64).unwrap_or("simple") == "advanced" {
        return String::new();
    }
    let edges = get(65).unwrap_or("").trim();
    if edges.is_empty() {
        return String::new();
    }
    let ml_name = get(66)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or(macro_name);
    let hex = ml10x_simple(edges, ml_name, false);
    if hex.starts_with("error:") {
        String::new()
    } else {
        hex
    }
}

/// Live 16-byte ML10X engage SysEx for active custom non-MIDI loops when full routing is not sent on recall, or "".
pub fn build_macro_custom_loop_engage_sysex(
    custom: &str,
    user_macros: &str,
    macro_name: &str,
) -> String {
    if macro_name.is_empty() || !build_macro_ml10x_recall_sysex(user_macros, macro_name).is_empty() {
        return String::new();
    }
    let entries = parse_macro_entries(user_macros, macro_name);
    if entries.iter().any(|(k, v)| *k == 63 && v == "1")
        && entries.iter().any(|(k, v)| *k == 65 && !v.trim().is_empty())
    {
        return String::new();
    }
    let (engage, _) = macro_custom_ctrl_slugs(custom, &entries);
    if engage.is_empty() {
        String::new()
    } else {
        ml10x_ctrl("engage", &engage.join(","), 0)
    }
}

/// Live 16-byte ML10X bypass SysEx for inactive custom non-MIDI loops when full routing is not sent on recall, or "".
pub fn build_macro_custom_loop_bypass_sysex(
    custom: &str,
    user_macros: &str,
    macro_name: &str,
) -> String {
    if macro_name.is_empty() || !build_macro_ml10x_recall_sysex(user_macros, macro_name).is_empty() {
        return String::new();
    }
    let entries = parse_macro_entries(user_macros, macro_name);
    if entries.iter().any(|(k, v)| *k == 63 && v == "1")
        && entries.iter().any(|(k, v)| *k == 65 && !v.trim().is_empty())
    {
        return String::new();
    }
    let (_, bypass) = macro_custom_ctrl_slugs(custom, &entries);
    if bypass.is_empty() {
        String::new()
    } else {
        ml10x_ctrl("bypass", &bypass.join(","), 0)
    }
}

/// Live 16-byte ML10X bypass SysEx for ALL configured custom non-MIDI loops (used by ALL OFF), or "".
pub fn build_all_custom_loops_bypass_sysex(custom: &str) -> String {
    let mut slugs: Vec<&'static str> = Vec::new();
    for (_, lid) in parse_custom_loops(custom) {
        if lid != "NONE" {
            for slug in loop_token_ctrl_slugs(lid) {
                if !slugs.contains(&slug) {
                    slugs.push(slug);
                }
            }
        }
    }
    if slugs.is_empty() {
        String::new()
    } else {
        ml10x_ctrl("bypass", &slugs.join(","), 0)
    }
}

/// Live MC8 Pro 32-slot budget and edge validation summary for `MacroDialog`.
pub fn mc8_draft_slot_summary(
    draft_macros: &str,
    macro_name: &str,
    channels: &str,
    ml10x_channel: i64,
    custom: &str,
    draft_edges: &str,
    draft_ml10x_name: &str,
) -> String {
    let entries = parse_macro_entries(draft_macros, macro_name);
    let get = |key: i64| -> Option<&str> {
        entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str())
    };
    let embed = get(63) == Some("1");
    let cleaned = clean_edges(draft_edges);
    let err = ml10x_edges_error(&cleaned);
    if !err.is_empty() {
        return format!("ML10X EDGE ERROR: {err}");
    }
    let msgs = compile_macro_mc8_messages(
        draft_macros,
        macro_name,
        channels,
        ml10x_channel,
        custom,
        Some(&cleaned),
        Some(draft_ml10x_name),
    );
    let count = mc8_message_slot_count(&msgs);
    if count < 0 {
        return "MC8 SLOT ERROR: INVALID MESSAGE".to_string();
    }
    let (engage, bypass) = macro_custom_ctrl_slugs(custom, &entries);
    let has_custom_ctrl = !engage.is_empty() || !bypass.is_empty();
    let mode_tag = if embed && !cleaned.is_empty() {
        if get(64).unwrap_or("simple") == "advanced" {
            " · INCL. ML10X ADV SAVE"
        } else {
            " · INCL. ML10X SIMPLE RAM"
        }
    } else if embed {
        " · EMBED ON (NO EDGES YET)"
    } else if has_custom_ctrl {
        " · INCL. CUSTOM LOOPS"
    } else {
        ""
    };
    if count > 32 {
        format!("MC8 SLOTS: {count} / 32 — OVER LIMIT!{mode_tag}")
    } else {
        format!("MC8 SLOTS: {count} / 32{mode_tag}")
    }
}

/// True when the current draft macro exceeds MC8 Pro's 32-slot limit or has invalid ML10X edges.
pub fn mc8_draft_over_limit(
    draft_macros: &str,
    macro_name: &str,
    channels: &str,
    ml10x_channel: i64,
    custom: &str,
    draft_edges: &str,
    draft_ml10x_name: &str,
) -> bool {
    let cleaned = clean_edges(draft_edges);
    if !ml10x_edges_error(&cleaned).is_empty() {
        return true;
    }
    let msgs = compile_macro_mc8_messages(
        draft_macros,
        macro_name,
        channels,
        ml10x_channel,
        custom,
        Some(&cleaned),
        Some(draft_ml10x_name),
    );
    let count = mc8_message_slot_count(&msgs);
    count < 0 || count > 32
}

/// Compile MC8 Pro Expression CC assignment lines (`cc:<ch>:<cc>:<min>:<max>`) for a macro's `user_macros` row.
pub fn build_macro_mc8_exp(user_macros: &str, macro_name: &str, channels: &str) -> String {
    if macro_name.is_empty() {
        return String::new();
    }
    let entries = parse_macro_entries(user_macros, macro_name);
    let get = |key: i64| -> Option<&str> {
        entries.iter().find(|(k, _)| *k == key).map(|(_, v)| v.as_str())
    };
    let mut out = Vec::new();
    for s in 0..=5 {
        if get(s).is_none() {
            continue;
        }
        // Key 10 + s == "1" leaves that pedal out of expression in Macrocosm.
        if get(10 + s) == Some("1") {
            continue;
        }
        let ch = hex_byte_at(channels, s as usize);
        if !(1..=16).contains(&ch) {
            continue;
        }
        let default_cc = if s == 5 { 100 } else { 4 };
        let cc = get(30 + s).and_then(|v| v.parse().ok()).unwrap_or(default_cc).clamp(0, 127);
        let min_v = get(40 + s).and_then(|v| v.parse().ok()).unwrap_or(0).clamp(0, 127);
        let max_v = get(50 + s).and_then(|v| v.parse().ok()).unwrap_or(127).clamp(0, 127);
        out.push(format!("cc:{ch}:{cc}:{min_v}:{max_v}"));
    }
    out.join("\n")
}

// ---------------------------------------------------------------------------
// ML10X (model 0x07, firmware v1.2.0 rev B)
// ---------------------------------------------------------------------------

fn ml10x_connector_id(slug: &str) -> Option<u8> {
    match slug.trim().to_ascii_lowercase().as_str() {
        "input_tip" | "in_tip" | "i+" => Some(0x00),
        "input_ring" | "in_ring" | "i-" => Some(0x01),
        "output_tip" | "out_tip" | "o+" => Some(0x02),
        "output_ring" | "out_ring" | "o-" => Some(0x03),
        "a_tip" | "a+" => Some(0x04),
        "b_tip" | "b+" => Some(0x05),
        "c_tip" | "c+" => Some(0x06),
        "d_tip" | "d+" => Some(0x07),
        "e_tip" | "e+" => Some(0x08),
        "a_ring" | "a-" => Some(0x09),
        "b_ring" | "b-" => Some(0x0A),
        "c_ring" | "c-" => Some(0x0B),
        "d_ring" | "d-" => Some(0x0C),
        "e_ring" | "e-" => Some(0x0D),
        _ => None,
    }
}

fn ml10x_loop_bit(slug: &str) -> Option<u8> {
    match slug.trim().to_ascii_lowercase().as_str() {
        "a_tip" | "a+" => Some(0),
        "a_ring" | "a-" => Some(1),
        "b_tip" | "b+" => Some(2),
        "b_ring" | "b-" => Some(3),
        "c_tip" | "c+" => Some(4),
        "c_ring" | "c-" => Some(5),
        "d_tip" | "d+" => Some(6),
        "d_ring" | "d-" => Some(7),
        "e_tip" | "e+" => Some(8),
        "e_ring" | "e-" => Some(9),
        _ => None,
    }
}

fn parse_ml10x_edges(edges: &str) -> Result<Vec<(u8, u8, bool)>, String> {
    let mut parsed = Vec::new();
    for raw in edges.split([';', ',', '\n']) {
        let item = raw.trim();
        if item.is_empty() {
            continue;
        }
        let (pair, bypass) = if let Some(prefix) = item.strip_suffix(":bypass") {
            (prefix.trim(), true)
        } else {
            (item, false)
        };
        let (lhs, rhs) = pair
            .split_once("->")
            .or_else(|| pair.split_once('>'))
            .ok_or_else(|| format!("edge {item:?} must look like 'input_tip>a_tip'"))?;
        let from = ml10x_connector_id(lhs)
            .ok_or_else(|| format!("unknown ML10X connector {lhs:?}"))?;
        let to = ml10x_connector_id(rhs)
            .ok_or_else(|| format!("unknown ML10X connector {rhs:?}"))?;
        parsed.push((from, to, bypass));
    }
    Ok(parsed)
}

fn ml10x_name_bytes(name: &str) -> Vec<u8> {
    let trimmed = name.trim_end();
    let mut out: Vec<u8> = trimmed
        .bytes()
        .take(12)
        .map(|b| if (0x20..=0x7E).contains(&b) { b } else { b' ' })
        .collect();
    if out.is_empty() {
        out.extend_from_slice(b"Preset");
    }
    out
}

/// Build an ML10X Simple-mode routing SysEx (`P1=06 P2=00`).
/// `save = false` sets `P3=0x00` (live RAM-only update, no flash wear);
/// `save = true` sets `P3=0x7F` (persist to currently selected ML10X preset slot).
/// `edges`: semicolon/newline-separated hops like `"input_tip>a_tip;a_tip>b_tip:bypass;b_tip>output_tip"`.
pub fn ml10x_simple(edges: &str, name: &str, save: bool) -> String {
    let hops = match parse_ml10x_edges(edges) {
        Ok(h) => h,
        Err(e) => return format!("error: {e}"),
    };

    // Connectors that appear as a hop destination (or source) are connected.
    let mut used = [false; 14];
    for &(from, to, _) in &hops {
        if (from as usize) < 14 {
            used[from as usize] = true;
        }
        if (to as usize) < 14 {
            used[to as usize] = true;
        }
    }

    let mut out = Vec::with_capacity(120);
    push_header(
        &mut out,
        MODEL_ML10X,
        [0x06, 0x00, if save { 0x7F } else { 0x00 }, 0, 0, 0, 0, 0],
    );

    // Unconnected connectors in editor's canonical order: A+, A-, B+, B-, C+, C-, D+, D-, E+, E-, O+, O-.
    const UNUSED_ORDER: [u8; 12] = [
        0x04, 0x09, 0x05, 0x0A, 0x06, 0x0B, 0x07, 0x0C, 0x08, 0x0D, 0x02, 0x03,
    ];
    for id in UNUSED_ORDER {
        if !used[id as usize] {
            push_seg(&mut out, id, &[id, 0x7F]);
        }
    }

    // Connected chain hops: seg_id = 0x00 when starting from input_tip/input_ring, else from.
    for &(from, to, bypass) in &hops {
        let seg_id = if from <= 0x01 { 0x00 } else { from };
        push_seg(&mut out, seg_id, &[from, to, if bypass { 1 } else { 0 }]);
    }

    push_seg(&mut out, 0x10, &[0x7F]); // Output Tip spillover = none
    push_seg(&mut out, 0x11, &[0x7F]); // Output Ring spillover = none
    push_seg(&mut out, 0x14, &[0x00]); // Simple flag
    push_seg(&mut out, 0x20, &ml10x_name_bytes(name));

    encode_hex(&finalize(out))
}

/// Build an ML10X Advanced-mode routing SysEx (`P1=06 P2=02`).
/// Note: ML10X firmware v1.2.0 ignores `P3=0x00` for `06 02`; use `save = true` (`P3=0x7F`) for live hardware.
/// `edges`: semicolon/newline-separated directed edges `"from>to"` (supports splits and merges).
pub fn ml10x_advanced(edges: &str, name: &str, save: bool) -> String {
    let hops = match parse_ml10x_edges(edges) {
        Ok(h) => h,
        Err(e) => return format!("error: {e}"),
    };

    let mut out = Vec::with_capacity(96);
    push_header(
        &mut out,
        MODEL_ML10X,
        [0x06, 0x02, if save { 0x7F } else { 0x00 }, 0, 0, 0, 0, 0],
    );

    for &(from, to, _) in &hops {
        push_seg(&mut out, to, &[from]);
    }

    push_seg(&mut out, 0x10, &[0x7F]); // Output Tip spillover = none
    push_seg(&mut out, 0x11, &[0x7F]); // Output Ring spillover = none
    push_seg(&mut out, 0x12, &[0x00]); // Advanced flag
    push_seg(&mut out, 0x13, &[0x7F, 0x7F, 0x00]); // Loop bypass bitmap (v1.2.0: all engaged)
    push_seg(&mut out, 0x20, &ml10x_name_bytes(name));

    encode_hex(&finalize(out))
}

fn parse_ml10x_op(op: &str) -> Result<u8, String> {
    match op.trim().to_ascii_lowercase().as_str() {
        "set" | "set_loops" => Ok(0x01),
        "engage" | "engage_loops" => Ok(0x02),
        "bypass" | "bypass_loops" => Ok(0x03),
        "toggle" | "toggle_loops" => Ok(0x04),
        other => other
            .parse::<u8>()
            .map_err(|_| format!("unknown ML10X op {op:?} (expected set|engage|bypass|toggle)")),
    }
}

fn parse_ml10x_loop_mask(loops: &str) -> Result<(u8, u8), String> {
    let mut mask: u16 = 0;
    for raw in loops.split([',', ' ', ';']) {
        let s = raw.trim();
        if s.is_empty() || s.eq_ignore_ascii_case("none") {
            continue;
        }
        let bit = ml10x_loop_bit(s)
            .ok_or_else(|| format!("unknown ML10X loop {s:?} (expected a_tip..e_ring)"))?;
        mask |= 1u16 << bit;
    }
    let mask_lo = (mask & 0x7F) as u8;
    // Upper nibble 0x78 matches MC8 Pro's observed ML10X_CTRL wire encoding.
    let mask_hi = 0x78 | (((mask >> 7) & 0x07) as u8);
    Ok((mask_lo, mask_hi))
}

/// Build the 16-byte ML10X loop-control SysEx (same wire format MC8 Pro emits for M_ML10X):
/// `F0 00 21 24 07 00 01 <mask_lo> <mask_hi> <device_id> 00 <op> 00 00 <cs> F7`.
pub fn ml10x_ctrl(op: &str, loops: &str, device_id: i64) -> String {
    if !(0..=16).contains(&device_id) {
        return format!("error: ML10X device_id {device_id} out of range 0..=16 (0 = Omni)");
    }
    let op_code = match parse_ml10x_op(op) {
        Ok(v) => v,
        Err(e) => return format!("error: {e}"),
    };
    let (mask_lo, mask_hi) = match parse_ml10x_loop_mask(loops) {
        Ok(m) => m,
        Err(e) => return format!("error: {e}"),
    };
    let mut frame = vec![
        SOX,
        MANF[0],
        MANF[1],
        MANF[2],
        MODEL_ML10X,
        0x00,
        0x01,
        mask_lo,
        mask_hi,
        device_id as u8,
        0x00,
        op_code,
        0x00,
        0x00,
        0x00,
        EOX,
    ];
    let cs = checksum(&frame);
    frame[14] = cs;
    encode_hex(&frame)
}

/// Build newline-separated ML10X bank-select (P2=22) and preset-select (P2=18) frames.
/// `bank`: 1..=4, `preset`: 0..=127.
pub fn ml10x_select(bank: i64, preset: i64) -> String {
    if !(1..=4).contains(&bank) {
        return format!("error: ML10X bank {bank} out of range 1..=4");
    }
    if !(0..=127).contains(&preset) {
        return format!("error: ML10X preset {preset} out of range 0..=127");
    }
    let mut f_bank = Vec::with_capacity(18);
    push_header(&mut f_bank, MODEL_ML10X, [0x00, 22, (bank - 1) as u8, 0, 0, 0, 0, 0]);
    let mut f_preset = Vec::with_capacity(18);
    push_header(&mut f_preset, MODEL_ML10X, [0x00, 18, preset as u8, 0, 0, 0, 0, 0]);
    format!("{}\n{}", encode_hex(&finalize(f_bank)), encode_hex(&finalize(f_preset)))
}

// ---------------------------------------------------------------------------
// MC8 Pro (model 0x08, firmware v3.14.0)
// ---------------------------------------------------------------------------

pub fn mc8_connect() -> String {
    let mut out = Vec::with_capacity(18);
    push_header(&mut out, MODEL_PROBE, [0x00, 0x1B, 0, 0, 0, 0, 0, 0]);
    encode_hex(&finalize(out))
}

pub fn mc8_disconnect() -> String {
    let mut out = Vec::with_capacity(18);
    push_header(&mut out, MODEL_MC8PRO, [0x00, 0x1C, 0, 0, 0, 0, 0, 0]);
    encode_hex(&finalize(out))
}

pub fn mc8_select_preset(preset: i64) -> String {
    if !(0..=23).contains(&preset) {
        return format!("error: MC8 Pro preset {preset} out of range 0..=23 (A..X)");
    }
    let mut out = Vec::with_capacity(18);
    push_header(&mut out, MODEL_MC8PRO, [0x00, 0x1D, preset as u8, 0, 0, 0, 0, 0]);
    encode_hex(&finalize(out))
}

pub fn mc8_select_exp(exp: i64) -> String {
    if !(1..=4).contains(&exp) {
        return format!("error: MC8 Pro expression {exp} out of range 1..=4");
    }
    let mut out = Vec::with_capacity(18);
    push_header(&mut out, MODEL_MC8PRO, [0x00, 0x1E, (exp - 1) as u8, 0, 0, 0, 0, 0]);
    encode_hex(&finalize(out))
}

fn empty_mc8_slot(idx: u8) -> [u8; 23] {
    let mut rec = [0u8; 23];
    rec[0] = idx;
    rec[5] = 0x01;
    rec[7] = 0x02;
    rec
}

fn build_mc8_06_11(bank_zero: u8, slot: u8, is_exp: u8, name: &str, slots: &[[u8; 23]; 32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(1030);
    push_header(&mut out, MODEL_MC8PRO, [0x06, 0x11, bank_zero, slot, is_exp, 0, 0, 0]);

    // seg 00 (6 bytes): 7F 00 03 01 <slot> <is_exp>
    push_seg(&mut out, 0x00, &[0x01, slot, is_exp]);

    // 32 x 26-byte message segments: 7F 01 17 <23 bytes>
    for rec in slots {
        push_seg(&mut out, 0x01, rec);
    }

    // seg 02: Short Name (32B), seg 03: Toggle Name (32B), seg 04: Long Name (32B)
    let mut name32 = Vec::with_capacity(32);
    push_ascii_padded(&mut name32, name, 32);
    let spaces32 = [b' '; 32];
    push_seg(&mut out, 0x02, &name32);
    push_seg(&mut out, 0x03, &spaces32);
    push_seg(&mut out, 0x04, &spaces32);

    // seg 05 (MC8 Pro 06 11 write quirk): header declares len=0x20 (32) followed by 31 bytes!
    out.push(SEG_MARK);
    out.push(0x05);
    out.push(0x20);
    let mut flags31 = [0u8; 31];
    flags31[8] = 0x07;
    flags31[9] = 0x07;
    flags31[10] = 0x07;
    out.extend_from_slice(&flags31);

    // seg 06: Shift Name (32B)
    push_seg(&mut out, 0x06, &spaces32);

    finalize(out)
}

/// Build an exact 1030-byte MC8 Pro `06 11` preset write SysEx.
///
/// - `bank`: 1..=128
/// - `preset`: 0..=23 (A=0 .. X=23)
/// - `name`: up to 32 ASCII characters
/// - `messages`: newline-separated message specs (any combination, up to 32 total slots):
///   - `sysex:<hex>` (strips F0/F7, auto-chunks into 18-value `0x06` slots, up to 128 body bytes)
///   - `pc:<ch>:<program>` (1..=16, 0..=127)
///   - `cc:<ch>:<cc>:<value>` (1..=16, 0..=127, 0..=127)
///   - `ml10x:<op>:<loops>:<device_id>` (e.g. `ml10x:set:a_tip,a_ring:0`)
pub fn mc8_preset_write(bank: i64, preset: i64, name: &str, messages: &str) -> String {
    if !(1..=128).contains(&bank) {
        return format!("error: MC8 Pro bank {bank} out of range 1..=128");
    }
    if !(0..=23).contains(&preset) {
        return format!("error: MC8 Pro preset {preset} out of range 0..=23 (A..X)");
    }

    let mut slots: [[u8; 23]; 32] = std::array::from_fn(|i| empty_mc8_slot(i as u8));
    let mut cursor = 0usize;

    for raw_line in messages.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        if let Some(hex) = line.strip_prefix("sysex:") {
            let mut bytes = match decode_hex(hex) {
                Ok(b) => b,
                Err(e) => return format!("error: bad sysex hex: {e}"),
            };
            if bytes.first() == Some(&SOX) {
                bytes.remove(0);
            }
            if bytes.last() == Some(&EOX) {
                bytes.pop();
            }
            if bytes.is_empty() || bytes.len() > 128 {
                return format!(
                    "error: MC8 Pro SysEx body length {} out of range 1..=128",
                    bytes.len()
                );
            }
            let mut stream = Vec::with_capacity(1 + bytes.len());
            stream.push(bytes.len() as u8);
            for b in bytes {
                stream.push(b & 0x7F);
            }
            let needed = stream.len().div_ceil(18);
            if cursor + needed > 32 {
                return format!(
                    "error: preset exceeds 32 MC8 Pro message slots (need {} more at slot {cursor})",
                    needed
                );
            }
            for chunk in stream.chunks(18) {
                let mut padded = [0u8; 18];
                padded[..chunk.len()].copy_from_slice(chunk);
                let mut rec = [0u8; 23];
                rec[0] = cursor as u8;
                rec[1] = 0x06; // M_SYSEX
                rec[2] = padded[0];
                rec[3] = padded[1];
                rec[4] = padded[2];
                rec[5] = 0x01;
                rec[6] = 0x01; // Press
                rec[7] = 0x02; // Pos Both
                rec[8..23].copy_from_slice(&padded[3..18]);
                slots[cursor] = rec;
                cursor += 1;
            }
        } else if let Some(rest) = line.strip_prefix("pc:") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() != 2 {
                return format!("error: pc message {line:?} must be pc:<ch>:<program>");
            }
            let (Ok(ch), Ok(prog)) = (parts[0].trim().parse::<u8>(), parts[1].trim().parse::<u8>())
            else {
                return format!("error: invalid numbers in {line:?}");
            };
            if !(1..=16).contains(&ch) || prog > 127 {
                return format!("error: pc values out of range in {line:?}");
            }
            if cursor >= 32 {
                return "error: preset exceeds 32 MC8 Pro message slots".to_string();
            }
            let mut rec = [0u8; 23];
            rec[0] = cursor as u8;
            rec[1] = 0x01; // M_PCMSG
            rec[2] = prog;
            rec[5] = ch;
            rec[6] = 0x01; // Press
            rec[7] = 0x02; // Pos Both
            slots[cursor] = rec;
            cursor += 1;
        } else if let Some(rest) = line.strip_prefix("cc:") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() != 3 {
                return format!("error: cc message {line:?} must be cc:<ch>:<cc>:<value>");
            }
            let (Ok(ch), Ok(cc), Ok(val)) = (
                parts[0].trim().parse::<u8>(),
                parts[1].trim().parse::<u8>(),
                parts[2].trim().parse::<u8>(),
            ) else {
                return format!("error: invalid numbers in {line:?}");
            };
            if !(1..=16).contains(&ch) || cc > 127 || val > 127 {
                return format!("error: cc values out of range in {line:?}");
            }
            if cursor >= 32 {
                return "error: preset exceeds 32 MC8 Pro message slots".to_string();
            }
            let mut rec = [0u8; 23];
            rec[0] = cursor as u8;
            rec[1] = 0x02; // M_CCMSG
            rec[2] = cc;
            rec[3] = val;
            rec[5] = ch;
            rec[6] = 0x01; // Press
            rec[7] = 0x02; // Pos Both
            slots[cursor] = rec;
            cursor += 1;
        } else if let Some(rest) = line.strip_prefix("ml10x:") {
            let parts: Vec<&str> = rest.split(':').collect();
            if parts.len() != 3 {
                return format!(
                    "error: ml10x message {line:?} must be ml10x:<op>:<loops>:<device_id>"
                );
            }
            let op_code = match parse_ml10x_op(parts[0]) {
                Ok(v) => v,
                Err(e) => return format!("error: {e}"),
            };
            let (mask_lo, mask_hi) = match parse_ml10x_loop_mask(parts[1]) {
                Ok(m) => m,
                Err(e) => return format!("error: {e}"),
            };
            let Ok(dev_id) = parts[2].trim().parse::<u8>() else {
                return format!("error: invalid device_id in {line:?}");
            };
            if dev_id > 16 {
                return format!("error: ML10X device_id {dev_id} out of range 0..=16");
            }
            if cursor >= 32 {
                return "error: preset exceeds 32 MC8 Pro message slots".to_string();
            }
            let mut rec = [0u8; 23];
            rec[0] = cursor as u8;
            rec[1] = 0x27; // M_ML10X (39)
            rec[2] = mask_lo;
            rec[3] = mask_hi;
            rec[4] = dev_id;
            rec[5] = op_code;
            rec[6] = 0x01; // Press
            rec[7] = 0x02; // Pos Both
            slots[cursor] = rec;
            cursor += 1;
        } else {
            return format!(
                "error: unknown message spec {line:?} (expected sysex:, pc:, cc:, or ml10x:)"
            );
        }
    }

    let frame = build_mc8_06_11((bank - 1) as u8, preset as u8, 0x00, name, &slots);
    encode_hex(&frame)
}

/// Build an exact 1030-byte MC8 Pro `06 11` Expression Preset write SysEx (`P5 = 0x01`).
///
/// - `bank`: 1..=128
/// - `exp`: 1..=4 (Omniport expression pedal 1..4)
/// - `assignments`: newline-separated `cc:<ch>:<cc>:<min>:<max>` (e.g. `cc:2:2:0:127`)
pub fn mc8_exp_write(bank: i64, exp: i64, assignments: &str) -> String {
    if !(1..=128).contains(&bank) {
        return format!("error: MC8 Pro bank {bank} out of range 1..=128");
    }
    if !(1..=4).contains(&exp) {
        return format!("error: MC8 Pro expression {exp} out of range 1..=4");
    }

    let mut slots: [[u8; 23]; 32] = std::array::from_fn(|i| empty_mc8_slot(i as u8));
    let mut cursor = 0usize;

    for raw_line in assignments.lines() {
        let line = raw_line.trim();
        if line.is_empty() {
            continue;
        }
        let Some(rest) = line.strip_prefix("cc:") else {
            return format!(
                "error: expression assignment {line:?} must be cc:<ch>:<cc>:<min>:<max>"
            );
        };
        let parts: Vec<&str> = rest.split(':').collect();
        if parts.len() != 4 {
            return format!(
                "error: expression assignment {line:?} must be cc:<ch>:<cc>:<min>:<max>"
            );
        }
        let (Ok(ch), Ok(cc), Ok(min_v), Ok(max_v)) = (
            parts[0].trim().parse::<u8>(),
            parts[1].trim().parse::<u8>(),
            parts[2].trim().parse::<u8>(),
            parts[3].trim().parse::<u8>(),
        ) else {
            return format!("error: invalid numbers in {line:?}");
        };
        if !(1..=16).contains(&ch) || cc > 127 || min_v > 127 || max_v > 127 {
            return format!("error: expression CC values out of range in {line:?}");
        }
        if cursor >= 32 {
            return "error: expression preset exceeds 32 slots".to_string();
        }
        let mut rec = [0u8; 23];
        rec[0] = cursor as u8;
        rec[1] = 0x01; // Expression CC
        rec[2] = cc;
        rec[3] = min_v;
        rec[4] = max_v;
        rec[5] = ch;
        rec[6] = 0x00;
        rec[7] = 0x02; // Pos Both
        slots[cursor] = rec;
        cursor += 1;
    }

    let frame = build_mc8_06_11((bank - 1) as u8, (exp - 1) as u8, 0x01, "EMPTY", &slots);
    encode_hex(&frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ml10x_simple_live_and_save_match_real_captures_byte_for_byte() {
        let edges = "input_tip>a_tip;a_tip>b_tip;b_tip>output_tip;input_ring>a_ring;a_ring>b_ring;b_ring>output_ring";

        // capture-20261130-074217.jsonl seq 212 (LIVE P3=00, 111 bytes, cs=0x15)
        let expected_live = concat!(
            "f0002124070006000000000000000000",
            "7f0602067f7f0b020b7f7f0702077f7f0c020c7f7f0802087f7f0d020d7f",
            "7f00030004007f04030405007f0503050200",
            "7f00030109007f0903090a007f0a030a0300",
            "7f10017f7f11017f7f1401007f200c6d6c3130782d73696d706c6515f7"
        );
        assert_eq!(ml10x_simple(edges, "ml10x-simple", false), expected_live);

        // capture-20261130-074217.jsonl seq 213 (SAVE P3=7F, 111 bytes, cs=0x6A)
        let expected_save = concat!(
            "f0002124070006007f00000000000000",
            "7f0602067f7f0b020b7f7f0702077f7f0c020c7f7f0802087f7f0d020d7f",
            "7f00030004007f04030405007f0503050200",
            "7f00030109007f0903090a007f0a030a0300",
            "7f10017f7f11017f7f1401007f200c6d6c3130782d73696d706c656af7"
        );
        assert_eq!(ml10x_simple(edges, "ml10x-simple", true), expected_save);
    }

    #[test]
    fn ml10x_advanced_save_matches_real_capture_byte_for_byte() {
        let edges = "input_tip>a_tip;input_ring>a_ring;a_tip>b_tip;a_ring>b_ring;b_tip>output_tip;b_ring>output_ring";
        // capture-20261130-074217.jsonl seq 224 (72 bytes, cs=0x7B)
        let expected = concat!(
            "f0002124070006027f00000000000000",
            "7f0401007f0901017f0501047f0a01097f0201057f03010a",
            "7f10017f7f11017f7f1201007f13037f7f00",
            "7f20096d6c3130782d6164767bf7"
        );
        assert_eq!(ml10x_advanced(edges, "ml10x-adv", true), expected);
    }

    #[test]
    fn ml10x_ctrl_matches_real_mc8_emitted_sysex() {
        // capture-20261130-071740.jsonl seq 162 (A+B+C Tip/Ring, Omni, Set Loops)
        assert_eq!(
            ml10x_ctrl("set", "a_tip,a_ring,b_tip,b_ring,c_tip,c_ring", 0),
            "f00021240700013f78000001000035f7"
        );
        // capture-20261130-062202.jsonl seq 486 (A Tip/Ring, Device ID 16, Engage Loops)
        assert_eq!(
            ml10x_ctrl("engage", "a_tip,a_ring", 16),
            "f0002124070001037810000200001af7"
        );
    }

    #[test]
    fn mc8_sysex_1rec_and_3rec_match_real_captures_byte_for_byte() {
        // capture-20261130-080353.jsonl seq 109 (1030 bytes, cs=0x6F)
        let h1 = mc8_preset_write(1, 0, "mc8-sysex-1rec", "sysex:f0002010010203f7");
        let b1 = decode_hex(&h1).unwrap();
        assert_eq!(b1.len(), 1030);
        assert_eq!(b1[1028], 0x6F);
        assert_eq!(
            &b1[25..48],
            &[0x00, 0x06, 0x06, 0x00, 0x20, 0x01, 0x01, 0x02, 0x10, 0x01, 0x02, 0x03, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );

        // capture-20261130-080353.jsonl seq 121 (39B Meris Polymoon, 1030 bytes, cs=0x52)
        let polymoon = "f0002010000102260150655d000000053f0004003e7f0000004c50616f4f6900123f0008003ef7";
        let h3 = mc8_preset_write(1, 2, "mc8-sysex-3rec", &format!("sysex:{polymoon}"));
        let b3 = decode_hex(&h3).unwrap();
        assert_eq!(b3.len(), 1030);
        assert_eq!(b3[1028], 0x52);
        assert_eq!(
            &b3[25..48],
            &[0x00, 0x06, 0x25, 0x00, 0x20, 0x01, 0x01, 0x02, 0x10, 0x00, 0x01, 0x02, 0x26, 0x01, 0x50, 0x65, 0x5D, 0x00, 0x00, 0x00, 0x05, 0x3F, 0x00]
        );
        assert_eq!(
            &b3[51..74],
            &[0x01, 0x06, 0x04, 0x00, 0x3E, 0x01, 0x01, 0x02, 0x7F, 0x00, 0x00, 0x00, 0x4C, 0x50, 0x61, 0x6F, 0x4F, 0x69, 0x00, 0x12, 0x3F, 0x00, 0x08]
        );
        assert_eq!(
            &b3[77..100],
            &[0x02, 0x06, 0x00, 0x3E, 0x00, 0x01, 0x01, 0x02, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn mc8_exp_and_ml10x_slot_match_real_captures() {
        // capture-20261130-080353.jsonl seq 136 (Exp 1, CC#2, 0..127, ch 2)
        let he = mc8_exp_write(1, 1, "cc:2:2:0:127");
        let be = decode_hex(&he).unwrap();
        assert_eq!(be.len(), 1030);
        assert_eq!(be[10], 0x01); // P5 = is_exp
        assert_eq!(&be[16..22], &[0x7F, 0x00, 0x03, 0x01, 0x00, 0x01]);
        assert_eq!(
            &be[25..33],
            &[0x00, 0x01, 0x02, 0x00, 0x7F, 0x02, 0x00, 0x02]
        );

        // capture-20261130-071740.jsonl seq 131 (M_ML10X A Tip/Ring, Omni, Set Loops)
        let hm = mc8_preset_write(1, 0, "ML10X Device ID 16  A Tip/Ring", "ml10x:set:a_tip,a_ring:0");
        let bm = decode_hex(&hm).unwrap();
        assert_eq!(bm.len(), 1030);
        assert_eq!(
            &bm[25..33],
            &[0x00, 0x27, 0x03, 0x78, 0x00, 0x01, 0x01, 0x02]
        );
    }

    #[test]
    fn clean_edges_and_per_macro_mc8_builders() {
        assert_eq!(
            clean_edges(" input_tip>a_tip; a_tip>output_tip|bad=1\n "),
            "input_tip>a_tip, a_tip>output_tipbad1"
        );
        assert_eq!(clean_text(" lead;1|a=b\n "), "lead 1 a b");

        // Comma-separated edges match semicolon-separated ML10X advanced encoding byte-for-byte
        let comma_edges = "input_tip>a_tip,input_ring>a_ring,a_tip>b_tip,a_ring>b_ring,b_tip>output_tip,b_ring>output_ring";
        let semi_edges = "input_tip>a_tip;input_ring>a_ring;a_tip>b_tip;a_ring>b_ring;b_tip>output_tip;b_ring>output_ring";
        assert_eq!(
            ml10x_advanced(comma_edges, "ml10x-adv", false),
            ml10x_advanced(semi_edges, "ml10x-adv", false)
        );

        let polymoon = "f0002010000102260150655d000000053f0004003e7f0000004c50616f4f6900123f0008003ef7";
        let user_macros = format!(
            "Ambient|2={polymoon};5=130;12=1;35=17;45=20;55=100;60=2;61=3;62=1;63=1;64=advanced;65=input_tip>a_tip,a_tip>output_tip\n"
        );
        // Channels: Enzo=0 (off), Hedra=2, Polymoon=3, Mercury7=0 (off), Ottobit=0 (off), Mobius=6
        let channels = "000203000006";
        let msgs = build_macro_mc8_messages(&user_macros, "Ambient", channels, 16, "");
        let lines: Vec<&str> = msgs.lines().collect();
        assert_eq!(lines.len(), 6);
        assert_eq!(lines[0], "cc:2:14:0"); // Hedra bypassed
        assert_eq!(lines[1], format!("sysex:{polymoon}")); // Polymoon active
        assert_eq!(lines[2], "cc:6:102:127"); // Mobius engaged
        assert_eq!(lines[3], "cc:6:0:1"); // Mobius bank 1
        assert_eq!(lines[4], "pc:6:2"); // Mobius program 2 (130 = 128 + 2)
        // Embedded ML10X Advanced routing uses P3=7F (v1.2.0 ignores 06 02 00), falling back to macro name "Ambient"
        assert_eq!(
            lines[5],
            format!("sysex:{}", ml10x_advanced("input_tip>a_tip,a_tip>output_tip", "Ambient", true))
        );
        // 1 (Hedra CC) + 3 (Polymoon 39B) + 3 (Mobius) + 3 (Advanced 51B) = 10 slots
        assert_eq!(mc8_message_slot_count(&msgs), 10);

        // Default ML10X mode (key 64 absent) uses Simple RAM-only live routing (06 00 00)
        let simple_macro = "Clean|63=1;65=input_tip>a_tip,a_tip>output_tip;66=SimpA\n";
        let simple_msgs = build_macro_mc8_messages(simple_macro, "Clean", "000000000000", 16, "");
        assert_eq!(
            simple_msgs,
            format!("sysex:{}", ml10x_simple("input_tip>a_tip,a_tip>output_tip", "SimpA", false))
        );
        assert_eq!(mc8_message_slot_count(&simple_msgs), 6);
        // Live recall returns Simple RAM SysEx (06 00 00), never Advanced flash save (06 02 7F)
        assert_eq!(
            build_macro_ml10x_recall_sysex(simple_macro, "Clean"),
            ml10x_simple("input_tip>a_tip,a_tip>output_tip", "SimpA", false)
        );
        assert_eq!(build_macro_ml10x_recall_sysex(&user_macros, "Ambient"), "");

        // ML10X Preset PC (key 67) emits pc:<ml10x_ch>:<pc> BEFORE embedded Advanced 06 02 7F so target slot is selected first
        let pc_and_adv = "Lead|63=1;64=advanced;65=input_tip>a_tip,a_tip>output_tip;67=5\n";
        let pc_adv_msgs = build_macro_mc8_messages(pc_and_adv, "Lead", "000000000000", 16, "");
        let pc_adv_lines: Vec<&str> = pc_adv_msgs.lines().collect();
        assert_eq!(pc_adv_lines.len(), 2);
        assert_eq!(pc_adv_lines[0], "pc:16:5");
        assert!(pc_adv_lines[1].starts_with("sysex:f0002124070006027f"));

        // Resulting MC8 Pro 06 11 frame must be valid 1030-byte hex (no error)
        let frame_hex = mc8_preset_write(2, 3, "Ambient", &msgs);
        assert!(!frame_hex.starts_with("error:"), "unexpected error: {frame_hex}");
        assert_eq!(decode_hex(&frame_hex).unwrap().len(), 1030);

        // Verify 4-slot (60B Advanced 06 02 7F) and 6-slot (100B Simple 06 00 00) ML10X frames
        // confirmed emitted intact on MC8 Pro v3.14.0 (capture-20261130-183254.jsonl seq 25, 26).
        let adv4 = ml10x_advanced(
            "input_tip>a_tip;a_tip>output_tip;input_ring>a_ring;a_ring>output_ring",
            "AdvSt",
            true,
        );
        assert_eq!(decode_hex(&adv4).unwrap().len(), 60);
        let simp6 = ml10x_simple("input_tip>a_tip;a_tip>output_tip", "SimpA", false);
        assert_eq!(decode_hex(&simp6).unwrap().len(), 100);
        assert_eq!(decode_hex(&mc8_preset_write(1, 5, "F: ADV4 SAVE", &format!("sysex:{adv4}"))).unwrap().len(), 1030);
        assert_eq!(decode_hex(&mc8_preset_write(1, 6, "G: SIMP6 LIVE", &format!("sysex:{simp6}"))).unwrap().len(), 1030);

        // Expression: Polymoon excluded (12=1), Mobius mapped to CC 17 range 20..100
        let exps = build_macro_mc8_exp(&user_macros, "Ambient", channels);
        assert_eq!(exps, "cc:6:17:20:100");
    }

    #[test]
    fn ml10x_loop_mapping_chain_builder_and_slot_budget() {
        let mut loops = String::new();
        assert_eq!(ml10x_loop_get(&loops, 0), "NONE");
        loops = ml10x_loop_set(&loops, 0, "A");
        loops = ml10x_loop_set(&loops, 2, "B+");
        loops = ml10x_loop_set(&loops, 5, "C");
        assert_eq!(loops, "A,NONE,B TIP,NONE,NONE,C");
        assert_eq!(ml10x_loop_pedal_label(&loops, "", "A"), "A: ENZO");
        assert_eq!(ml10x_loop_pedal_label(&loops, "", "B"), "B: POLYMOON");
        assert_eq!(ml10x_loop_pedal_label(&loops, "", "B TIP"), "B TIP: POLYMOON");
        assert_eq!(ml10x_loop_pedal_label(&loops, "", "D"), "D");

        // Build chain from active pedals in macro (Enzo=A, Polymoon=B TIP, Mobius=C)
        let polymoon = "f0002010000102260150655d000000053f0004003e7f0000004c50616f4f6900123f0008003ef7";
        let um = format!("Swirl|0={polymoon};2={polymoon};5=12;63=1\n");
        let edges = ml10x_chain_from_pedals(&loops, "", &um, "Swirl", "010203040506");
        assert_eq!(ml10x_chain_count(&edges), 3);
        assert_eq!(ml10x_chain_loop_at(&edges, 0), "A");
        assert_eq!(ml10x_chain_loop_at(&edges, 1), "B TIP");
        assert_eq!(ml10x_chain_loop_at(&edges, 2), "C");
        assert!(ml10x_chain_has(&edges, "A"));
        assert!(ml10x_chain_has(&edges, "B"));

        // Move step 2 ("C") left, toggle bypass, toggle loop D in/out
        let moved = ml10x_chain_move(&edges, 2, -1);
        assert_eq!(ml10x_chain_loop_at(&moved, 1), "C");
        assert_eq!(ml10x_chain_loop_at(&moved, 2), "B TIP");
        let bypassed = ml10x_chain_toggle_bypass(&moved, 0);
        assert!(ml10x_chain_bypassed_at(&bypassed, 0));
        assert!(bypassed.contains("a_tip>c_tip:bypass"));
        let added = ml10x_chain_toggle(&bypassed, "D");
        assert_eq!(ml10x_chain_count(&added), 4);
        let removed = ml10x_chain_toggle(&added, "D");
        assert_eq!(ml10x_chain_count(&removed), 3);

        // Parallel split produces a non-linear graph (chain_count == -1) with valid ML10X edges
        let par = ml10x_chain_make_parallel(&ml10x_chain_toggle(&ml10x_chain_toggle("", "A"), "B"));
        assert_eq!(ml10x_chain_count(&par), -1);
        assert_eq!(ml10x_edges_error(&par), "");
        assert!(!ml10x_advanced(&par, "ParAB", true).starts_with("error:"));

        // Draft slot summary & invalid edge detection
        let summary = mc8_draft_slot_summary(&um, "Swirl", "010203040506", 16, "", &edges, "");
        assert!(summary.contains("MC8 SLOTS:"), "got {summary}");
        assert!(!mc8_draft_over_limit(&um, "Swirl", "010203040506", 16, "", &edges, ""));
        assert!(mc8_draft_over_limit(&um, "Swirl", "010203040506", 16, "", "not_an_edge", ""));
    }

    #[test]
    fn custom_non_midi_distortion_loops_chain_and_ctrl() {
        // CRUD: add, duplicate ignore, step, rename, remove
        let mut custom = String::new();
        custom = custom_loop_add(&custom, "RAT", "A+");
        custom = custom_loop_add(&custom, "Big Muff", "A-");
        custom = custom_loop_add(&custom, "rat", "B+"); // case-insensitive duplicate rejected
        custom = custom_loop_add(&custom, "Plumes", "B+");
        assert_eq!(custom_loop_count(&custom), 3);
        assert_eq!(custom_loop_name_at(&custom, 0), "RAT");
        assert_eq!(custom_loop_id_at(&custom, 0), "A TIP");
        assert_eq!(custom_loop_name_at(&custom, 1), "Big Muff");
        assert_eq!(custom_loop_id_at(&custom, 1), "A RING");

        // Labels and dynamic split loop buttons: A and B split into TIP/RING; C, D, E stay stereo
        let loops = ml10x_loop_set("", 1, "C");
        assert_eq!(ml10x_loop_pedal_label(&loops, &custom, "A TIP"), "A TIP: RAT");
        assert_eq!(ml10x_loop_pedal_label(&loops, &custom, "A RING"), "A RING: BIG MUFF");
        assert_eq!(ml10x_loop_pedal_label(&loops, &custom, "A"), "A: RAT/BIG MUFF");
        assert_eq!(ml10x_loop_pedal_label(&loops, &custom, "C"), "C: HEDRA");
        assert_eq!(ml10x_loop_button_count(&loops, &custom, ""), 7); // A TIP, A RING, B TIP, B RING, C, D, E
        assert_eq!(ml10x_loop_button_at(&loops, &custom, "", 0), "A TIP");
        assert_eq!(ml10x_loop_button_at(&loops, &custom, "", 1), "A RING");
        assert_eq!(ml10x_loop_button_at(&loops, &custom, "", 4), "C");

        // Toggle custom loops into macro (key 68) and build FROM PEDALS chain
        let hedra = "f00020100001042601000060606e740000002a557f7f003f0034000060606e740000532a557ff7";
        let mut um = format!("Heavy|1={hedra}\nClean|\n");
        um = macro_custom_toggle(&um, "Heavy", "RAT");
        um = macro_custom_toggle(&um, "Heavy", "Big Muff");
        assert!(macro_custom_has(&um, "Heavy", "RAT"));
        assert!(macro_custom_has(&um, "Heavy", "Big Muff"));
        assert!(!macro_custom_has(&um, "Heavy", "Plumes"));

        // Mono-in-series chain: A TIP (RAT) -> A RING (Big Muff) -> C (Hedra stereo)
        let edges = ml10x_chain_from_pedals(&loops, &custom, &um, "Heavy", "000200000000");
        assert_eq!(ml10x_chain_count(&edges), 3);
        assert_eq!(ml10x_chain_loop_at(&edges, 0), "A TIP");
        assert_eq!(ml10x_chain_loop_at(&edges, 1), "A RING");
        assert_eq!(ml10x_chain_loop_at(&edges, 2), "C");
        assert!(edges.contains("input_tip>a_tip, a_tip>a_ring, a_ring>c_tip, c_tip>output_tip"), "got {edges}");

        // Reordering A RING before A TIP actually changes the mono tip path!
        let swapped = ml10x_chain_move(&edges, 1, -1);
        assert_eq!(ml10x_chain_loop_at(&swapped, 0), "A RING");
        assert_eq!(ml10x_chain_loop_at(&swapped, 1), "A TIP");
        assert!(swapped.contains("input_tip>a_ring, a_ring>a_tip"), "got {swapped}");

        // Parallel split of two mono distortion loops splits & sums on input_tip / output_tip
        let mono_two = ml10x_chain_toggle(&ml10x_chain_toggle("", "A+"), "A-");
        let par_dirt = ml10x_chain_make_parallel(&mono_two);
        assert_eq!(par_dirt, "input_tip>a_tip, a_tip>output_tip, input_tip>a_ring, a_ring>output_tip");

        // Non-embedded MC8 Pro messages: emit ml10x:engage for active custom loops + ml10x:bypass for inactive
        let msgs = build_macro_mc8_messages(&um, "Heavy", "000200000000", 16, &custom);
        let mlines: Vec<&str> = msgs.lines().collect();
        assert!(mlines.contains(&"ml10x:engage:a_tip,a_ring:0"), "got {mlines:?}");
        assert!(mlines.contains(&"ml10x:bypass:b_tip:0"), "got {mlines:?}");
        // 3 (Hedra) + 1 (engage) + 1 (bypass) = 5 slots
        assert_eq!(mc8_message_slot_count(&msgs), 5);
        let summary = mc8_draft_slot_summary(&um, "Heavy", "000200000000", 16, &custom, "", "");
        assert!(summary.contains("5 / 32") && summary.contains("INCL. CUSTOM LOOPS"), "got {summary}");

        // Clean macro has no active custom loops -> bypasses all 3 custom loops in 1 slot
        let clean_msgs = build_macro_mc8_messages(&um, "Clean", "000000000000", 16, &custom);
        assert_eq!(clean_msgs, "ml10x:bypass:a_tip,a_ring,b_tip:0");

        // Live recall SysEx for custom loops (when routing not embedded)
        assert_eq!(
            build_macro_custom_loop_engage_sysex(&custom, &um, "Heavy"),
            ml10x_ctrl("engage", "a_tip,a_ring", 0)
        );
        assert_eq!(
            build_macro_custom_loop_bypass_sysex(&custom, &um, "Heavy"),
            ml10x_ctrl("bypass", "b_tip", 0)
        );
        assert_eq!(
            build_all_custom_loops_bypass_sysex(&custom),
            ml10x_ctrl("bypass", "a_tip,a_ring,b_tip", 0)
        );

        // When full ML10X routing IS embedded, skip redundant ml10x:engage/bypass
        let um_embed = format!("Heavy|1={hedra};63=1;65={edges};68=RAT,Big Muff\n");
        let embed_msgs = build_macro_mc8_messages(&um_embed, "Heavy", "000200000000", 16, &custom);
        assert!(!embed_msgs.contains("ml10x:engage:"), "got {embed_msgs}");
        assert_eq!(build_macro_custom_loop_engage_sysex(&custom, &um_embed, "Heavy"), "");
        assert_eq!(build_macro_custom_loop_bypass_sysex(&custom, &um_embed, "Heavy"), "");

        // Rename & remove propagation across macros
        custom = custom_loop_rename(&custom, "Big Muff", "Green Muff");
        um = macro_custom_rename_all(&um, "Big Muff", "Green Muff");
        assert!(macro_custom_has(&um, "Heavy", "Green Muff"));
        assert!(!macro_custom_has(&um, "Heavy", "Big Muff"));

        custom = custom_loop_remove(&custom, "RAT");
        um = macro_custom_remove_all(&um, "RAT");
        assert_eq!(custom_loop_count(&custom), 2);
        assert!(!macro_custom_has(&um, "Heavy", "RAT"));
        assert!(macro_custom_has(&um, "Heavy", "Green Muff"));
    }

    #[test]
    fn nux_looper_slot6_ml10x_mapping_and_buttons() {
        assert_eq!(ml10x_loop_get("", 6), "NONE");
        assert_eq!(ml10x_loop_button_count("", "", ""), 5);
        let loops = ml10x_loop_set("", 6, "E RING");
        assert_eq!(loops, "NONE,NONE,NONE,NONE,NONE,NONE,E RING");
        assert_eq!(ml10x_loop_get(&loops, 6), "E RING");
        assert_eq!(ml10x_loop_pedal_label(&loops, "", "E RING"), "E RING: NUX");
        assert_eq!(ml10x_loop_pedal_label(&loops, "", "E"), "E: NUX");
        // Split loop E into E TIP and E RING when slot 6 is assigned to E RING
        assert_eq!(ml10x_loop_button_count(&loops, "", ""), 6);
        assert_eq!(ml10x_loop_button_at(&loops, "", "", 4), "E TIP");
        assert_eq!(ml10x_loop_button_at(&loops, "", "", 5), "E RING");
        // Clearing slot 6 collapses cleanly back to 6-slot CSV and 5 stereo buttons
        let cleared = ml10x_loop_set(&loops, 6, "NONE");
        assert_eq!(cleared, "NONE,NONE,NONE,NONE,NONE,NONE");
        assert_eq!(ml10x_loop_get(&cleared, 6), "NONE");
        assert_eq!(ml10x_loop_button_count(&cleared, "", ""), 5);
    }
}
