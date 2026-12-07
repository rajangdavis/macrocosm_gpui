//! Colours from one seed, for bindings/palette.rb (`rust_file "palette.rs", as: :palette_rt`): OKLab (Björn Ottosson,
//! 2020, https://bottosson.github.io/posts/oklab/) and WCAG relative luminance. The Ruby bodies there are the
//! reference; its examples run against these in `cargo test`.

#![forbid(unsafe_code)]

fn linear(c: i64) -> [f64; 3] {
    [16, 8, 0].map(|s| {
        let v = ((c >> s) & 255) as f64 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    })
}

fn oklab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.4122214708 * r + 0.5363325363 * g + 0.0514459929 * b).cbrt();
    let m = (0.2119034982 * r + 0.6806995451 * g + 0.1073969566 * b).cbrt();
    let s = (0.0883024619 * r + 0.2817188376 * g + 0.6299787005 * b).cbrt();
    [
        0.2104542553 * l + 0.7936177850 * m - 0.0040720468 * s,
        1.9779984951 * l - 2.4285922050 * m + 0.4505937099 * s,
        0.0259040371 * l + 0.7827717662 * m - 0.8086757660 * s,
    ]
}

fn rgb([ll, a, bb]: [f64; 3]) -> [f64; 3] {
    let l = (ll + 0.3963377774 * a + 0.2158037573 * bb).powi(3);
    let m = (ll - 0.1055613458 * a - 0.0638541728 * bb).powi(3);
    let s = (ll - 0.0894841775 * a - 1.2914855480 * bb).powi(3);
    [
        4.0767416621 * l - 3.3077115913 * m + 0.2309699292 * s,
        -1.2684380046 * l + 2.6097574011 * m - 0.3413193965 * s,
        -0.0041960863 * l - 0.7034186147 * m + 1.7076147010 * s,
    ]
}

fn pack(lin: [f64; 3]) -> i64 {
    let [r, g, b] = lin.map(|v| {
        let c = if v <= 0.0031308 { 12.92 * v } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
        (c.clamp(0.0, 1.0) * 255.0).round() as i64
    });
    (r << 16) | (g << 8) | b
}

pub fn on(seed: i64) -> i64 {
    let [r, g, b] = linear(seed);
    let y = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    if 1.05 / (y + 0.05) >= (y + 0.05) / 0.05 { 0xffffff } else { 0x000000 }
}

pub fn shade(seed: i64, amount: i64) -> i64 {
    let [l, a, b] = oklab(linear(seed));
    let d = amount as f64 / 100.0;
    pack(rgb([(if l > 0.6 { l - d } else { l + d }).clamp(0.0, 1.0), a, b]))
}

fn luminance(c: i64) -> f64 {
    let [r, g, b] = linear(c);
    0.2126 * r + 0.7152 * g + 0.0722 * b
}

fn contrast(c1: i64, c2: i64) -> f64 {
    let (a, b) = (luminance(c1), luminance(c2));
    (a.max(b) + 0.05) / (a.min(b) + 0.05)
}

pub fn shade_to(seed: i64, ratio: f64) -> i64 {
    (0..=100).map(|a| shade(seed, a)).find(|&c| contrast(c, seed) >= ratio).unwrap_or_else(|| shade(seed, 100))
}

pub fn turn(seed: i64, degrees: i64) -> i64 {
    let [l, a, b] = oklab(linear(seed));
    let t = (degrees as f64).to_radians();
    pack(rgb([l, a * t.cos() - b * t.sin(), a * t.sin() + b * t.cos()]))
}

#[derive(Clone, Copy)]
struct ThemeTokens {
    canvas: i64,
    panel: i64,
    recess: i64,
    mono_body: i64,
    ink: i64,
    muted: i64,
    border: i64,
    border_strong: i64,
    accent: i64,
    accent_ink: i64,
    signal: i64,
    hover: i64,
}

const BIO_DARK: ThemeTokens = ThemeTokens {
    canvas: 0x050a07,
    panel: 0x0a140e,
    recess: 0x101e16,
    mono_body: 0x0c1711,
    ink: 0xecf8ef,
    muted: 0x8fb49a,
    border: 0x1f3a28,
    border_strong: 0x568566,
    accent: 0xa8ff2e,
    accent_ink: 0x041107,
    signal: 0xff6e8e,
    hover: 0x172b1f,
};

const BIO_LIGHT: ThemeTokens = ThemeTokens {
    canvas: 0xf4f1e8,
    panel: 0xfbf9f4,
    recess: 0xe9e4d6,
    mono_body: 0xe6e1d3,
    ink: 0x141821,
    muted: 0x4a5466,
    border: 0xc7c0ae,
    border_strong: 0x5b6475,
    accent: 0x0b57d0,
    accent_ink: 0xffffff,
    signal: 0xb42e17,
    hover: 0xded8c7,
};

const TOKYO_DARK: ThemeTokens = ThemeTokens {
    canvas: 0x0b0c0e,
    panel: 0x131519,
    recess: 0x1b1e24,
    mono_body: 0x16181d,
    ink: 0xf2f4f7,
    muted: 0x9ba3b0,
    border: 0x2c313a,
    border_strong: 0x707887,
    accent: 0xff5a3c,
    accent_ink: 0x0b0c0e,
    signal: 0xffb84d,
    hover: 0x232730,
};

const TOKYO_LIGHT: ThemeTokens = ThemeTokens {
    canvas: 0xefede8,
    panel: 0xf8f7f4,
    recess: 0xe3e0d8,
    mono_body: 0xdcd9d0,
    ink: 0x121316,
    muted: 0x4c5059,
    border: 0xc2beb3,
    border_strong: 0x575b66,
    accent: 0xb82914,
    accent_ink: 0xffffff,
    signal: 0x8a4200,
    hover: 0xd6d2c8,
};

const ORBITAL_DARK: ThemeTokens = ThemeTokens {
    canvas: 0x060914,
    panel: 0x0c1224,
    recess: 0x131c36,
    mono_body: 0x0f172e,
    ink: 0xeef4ff,
    muted: 0x93a8cc,
    border: 0x223259,
    border_strong: 0x5c78ad,
    accent: 0x4cc9f0,
    accent_ink: 0x040b17,
    signal: 0xc89eff,
    hover: 0x1a2647,
};

const ORBITAL_LIGHT: ThemeTokens = ThemeTokens {
    canvas: 0xedf1f7,
    panel: 0xf7f9fc,
    recess: 0xe0e6f0,
    mono_body: 0xd8e0ec,
    ink: 0x101726,
    muted: 0x45536b,
    border: 0xbcc7d9,
    border_strong: 0x52627d,
    accent: 0x1e4db7,
    accent_ink: 0xffffff,
    signal: 0x5b31b5,
    hover: 0xd2dbe9,
};

fn theme(mode: &str, appearance: &str) -> ThemeTokens {
    let light = appearance.trim().eq_ignore_ascii_case("light");
    match mode.trim().to_ascii_lowercase().as_str() {
        "tokyo" => if light { TOKYO_LIGHT } else { TOKYO_DARK },
        "orbital" => if light { ORBITAL_LIGHT } else { ORBITAL_DARK },
        _ => if light { BIO_LIGHT } else { BIO_DARK },
    }
}

pub fn canvas(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).canvas }
pub fn panel(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).panel }
pub fn recess(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).recess }
pub fn mono_body(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).mono_body }
pub fn ink(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).ink }
pub fn muted(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).muted }
pub fn border(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).border }
pub fn border_strong(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).border_strong }
pub fn accent(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).accent }
pub fn accent_ink(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).accent_ink }
pub fn signal(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).signal }
pub fn hover(mode: &str, appearance: &str) -> i64 { theme(mode, appearance).hover }

pub fn mode_label(mode: &str) -> String {
    match mode.trim().to_ascii_lowercase().as_str() {
        "tokyo" => "TOKYO RACK".to_string(),
        "orbital" => "ORBITAL".to_string(),
        _ => "BIO-WIRED".to_string(),
    }
}

fn read_be_u16(bytes: &[u8], off: usize) -> Option<u16> {
    let s = bytes.get(off..off.checked_add(2)?)?;
    Some(u16::from_be_bytes([s[0], s[1]]))
}

fn read_be_u32(bytes: &[u8], off: usize) -> Option<u32> {
    let s = bytes.get(off..off.checked_add(4)?)?;
    Some(u32::from_be_bytes([s[0], s[1], s[2], s[3]]))
}

fn decode_ttf_name(platform_id: u16, raw: &[u8]) -> Option<String> {
    let text = match platform_id {
        0 | 3 => {
            if raw.len() % 2 != 0 {
                return None;
            }
            let units: Vec<u16> = raw.chunks_exact(2).map(|c| u16::from_be_bytes([c[0], c[1]])).collect();
            String::from_utf16(&units).ok()?
        }
        1 => raw.iter().copied().filter(|&b| b != 0).map(char::from).collect(),
        _ => return None,
    };
    let trimmed = text.trim();
    if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
}

/// Pure-Rust TrueType/OpenType `name`-table parser: prefers nameID 16 (Typographic Family),
/// falling back to nameID 1 (Font Family), decoding UTF-16BE (platformID 0/3) or MacRoman (1).
pub fn ttf_family_name_bytes(data: &[u8]) -> Option<String> {
    let num_tables = usize::from(read_be_u16(data, 4)?);
    let mut table = None;
    for i in 0..num_tables {
        let rec = 12usize.checked_add(i.checked_mul(16)?)?;
        if data.get(rec..rec.checked_add(4)?)? == b"name" {
            let off = usize::try_from(read_be_u32(data, rec + 8)?).ok()?;
            let len = usize::try_from(read_be_u32(data, rec + 12)?).ok()?;
            table = Some(data.get(off..off.checked_add(len)?)?);
            break;
        }
    }
    let table = table?;
    let count = usize::from(read_be_u16(table, 2)?);
    let str_base = usize::from(read_be_u16(table, 4)?);
    let mut best_16: Option<(u8, String)> = None;
    let mut best_1: Option<(u8, String)> = None;
    for i in 0..count {
        let rec = 6usize.checked_add(i.checked_mul(12)?)?;
        let platform_id = read_be_u16(table, rec)?;
        let language_id = read_be_u16(table, rec + 4)?;
        let name_id = read_be_u16(table, rec + 6)?;
        if name_id != 16 && name_id != 1 {
            continue;
        }
        let len = usize::from(read_be_u16(table, rec + 8)?);
        let str_off = str_base.checked_add(usize::from(read_be_u16(table, rec + 10)?))?;
        let raw = table.get(str_off..str_off.checked_add(len)?)?;
        let rank = match (platform_id, language_id) {
            (3, 0x0409) => 3,
            (0, _) | (1, 0) => 2,
            (3, _) | (1, _) => 1,
            _ => continue,
        };
        let Some(decoded) = decode_ttf_name(platform_id, raw) else { continue };
        let slot = if name_id == 16 { &mut best_16 } else { &mut best_1 };
        if match slot { Some((r, _)) => rank > *r, None => true } {
            *slot = Some((rank, decoded));
        }
    }
    best_16.or(best_1).map(|(_, s)| s)
}

pub fn ttf_family_name(path: &std::path::Path) -> Option<String> {
    let data = std::fs::read(path).ok()?;
    ttf_family_name_bytes(&data)
}

fn find_font_path(file: &str) -> Option<std::path::PathBuf> {
    let direct = std::path::Path::new("fonts").join(file);
    if direct.is_file() {
        return Some(direct);
    }
    let nested = std::path::Path::new("macrocosm_gpui/fonts").join(file);
    if nested.is_file() {
        return Some(nested);
    }
    if let Some(root) = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .and_then(|p| p.parent())
    {
        let p = root.join("fonts").join(file);
        if p.is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut dir = exe.parent();
        for _ in 0..4 {
            let Some(d) = dir else { break };
            let p1 = d.join("fonts").join(file);
            if p1.is_file() {
                return Some(p1);
            }
            let p2 = d.join("macrocosm_gpui/fonts").join(file);
            if p2.is_file() {
                return Some(p2);
            }
            dir = d.parent();
        }
    }
    None
}

fn resolve_font_family(candidates: &[&str]) -> String {
    for file in candidates {
        if let Some(path) = find_font_path(file) {
            if let Some(name) = ttf_family_name(&path) {
                return name;
            }
        }
    }
    "Menlo".to_string()
}

pub fn font_display() -> String {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            resolve_font_family(&[
                "GCBarcuda-Regular.ttf",
                "Pixo.ttf",
                "MontaseMono-Regular.ttf",
                "OsamuMono-Regular.ttf",
            ])
        })
        .clone()
}

pub fn font_ui(_mode: &str) -> String {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            resolve_font_family(&[
                "Pixo.ttf",
                "MontaseMono-Regular.ttf",
                "OsamuMono-Regular.ttf",
            ])
        })
        .clone()
}

pub fn font_hud() -> String {
    font_ui("bio")
}

pub fn font_mono() -> String {
    static CACHE: std::sync::OnceLock<String> = std::sync::OnceLock::new();
    CACHE
        .get_or_init(|| {
            resolve_font_family(&[
                "Pixo.ttf",
                "MontaseMono-Regular.ttf",
                "OsamuMono-Regular.ttf",
            ])
        })
        .clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wcag_contrast_all_theme_modes_and_appearances() {
        let modes = ["bio", "tokyo", "orbital"];
        let appearances = ["dark", "light"];
        for mode in modes {
            for app in appearances {
                let surfaces = [
                    ("canvas", canvas(mode, app)),
                    ("panel", panel(mode, app)),
                    ("recess", recess(mode, app)),
                    ("mono_body", mono_body(mode, app)),
                ];
                let fg_ink = ink(mode, app);
                let fg_muted = muted(mode, app);
                let fg_signal = signal(mode, app);
                let b_strong = border_strong(mode, app);
                let acc = accent(mode, app);
                let acc_ink = accent_ink(mode, app);
                let mb = mono_body(mode, app);
                let hv = hover(mode, app);

                for (sname, bg) in surfaces {
                    let c_ink = contrast(fg_ink, bg);
                    assert!(c_ink >= 4.5, "{mode}.{app} ink/{sname} contrast {c_ink:.2} < 4.5");
                    let c_muted = contrast(fg_muted, bg);
                    assert!(c_muted >= 4.5, "{mode}.{app} muted/{sname} contrast {c_muted:.2} < 4.5");
                    let c_sig = contrast(fg_signal, bg);
                    assert!(c_sig >= 4.5, "{mode}.{app} signal/{sname} contrast {c_sig:.2} < 4.5");
                    let c_bdr = contrast(b_strong, bg);
                    assert!(c_bdr >= 3.0, "{mode}.{app} border_strong/{sname} contrast {c_bdr:.2} < 3.0");
                }
                let c_acc = contrast(acc_ink, acc);
                assert!(c_acc >= 4.5, "{mode}.{app} accent_ink/accent contrast {c_acc:.2} < 4.5");
                let c_on_mono = contrast(on(mb), mb);
                assert!(c_on_mono >= 4.5, "{mode}.{app} on(mono_body)/mono_body contrast {c_on_mono:.2} < 4.5");
                let c_hover_ink = contrast(fg_ink, hv);
                assert!(c_hover_ink >= 4.5, "{mode}.{app} ink/hover contrast {c_hover_ink:.2} < 4.5");
                let _ = border(mode, app);
            }
        }
    }

    #[test]
    fn mode_labels_and_safe_fonts() {
        assert_eq!(mode_label("bio"), "BIO-WIRED");
        assert_eq!(mode_label("tokyo"), "TOKYO RACK");
        assert_eq!(mode_label("orbital"), "ORBITAL");
        assert_eq!(mode_label("unknown"), "BIO-WIRED");

        let fd = font_display();
        let fh = font_hud();
        let fm = font_mono();
        let fb = font_ui("bio");
        let ft = font_ui("tokyo");
        let fo = font_ui("orbital");
        assert!(!fd.is_empty());
        assert!(!fh.is_empty());
        assert!(!fm.is_empty());
        assert!(!fb.is_empty());
        assert!(!ft.is_empty());
        assert!(!fo.is_empty());
        assert_eq!(fh, fb);
        assert_eq!(fb, ft);
        assert_eq!(ft, fo);
        assert_eq!(fm, fb);
        for f in [&fd, &fh, &fm, &fb, &ft, &fo] {
            assert!(!f.contains("HN Rowka"), "unexpected HN Rowka font family: {f}");
        }
    }

    fn build_synthetic_ttf(records: &[(u16, u16, u16, &[u8])]) -> Vec<u8> {
        let mut strings = Vec::new();
        let mut rec_bytes = Vec::new();
        for &(platform_id, lang_id, name_id, payload) in records {
            let off = strings.len() as u16;
            let len = payload.len() as u16;
            strings.extend_from_slice(payload);
            rec_bytes.extend_from_slice(&platform_id.to_be_bytes());
            rec_bytes.extend_from_slice(&1u16.to_be_bytes());
            rec_bytes.extend_from_slice(&lang_id.to_be_bytes());
            rec_bytes.extend_from_slice(&name_id.to_be_bytes());
            rec_bytes.extend_from_slice(&len.to_be_bytes());
            rec_bytes.extend_from_slice(&off.to_be_bytes());
        }
        let string_off = (6 + rec_bytes.len()) as u16;
        let mut name_table = Vec::new();
        name_table.extend_from_slice(&0u16.to_be_bytes());
        name_table.extend_from_slice(&(records.len() as u16).to_be_bytes());
        name_table.extend_from_slice(&string_off.to_be_bytes());
        name_table.extend_from_slice(&rec_bytes);
        name_table.extend_from_slice(&strings);

        let table_off = 12u32 + 16u32;
        let mut ttf = Vec::new();
        ttf.extend_from_slice(&[0x00, 0x01, 0x00, 0x00]); // sfntVersion
        ttf.extend_from_slice(&1u16.to_be_bytes()); // numTables
        ttf.extend_from_slice(&[0u8; 6]); // searchRange, entrySelector, rangeShift
        ttf.extend_from_slice(b"name");
        ttf.extend_from_slice(&0u32.to_be_bytes()); // checkSum
        ttf.extend_from_slice(&table_off.to_be_bytes());
        ttf.extend_from_slice(&(name_table.len() as u32).to_be_bytes());
        ttf.extend_from_slice(&name_table);
        ttf
    }

    #[test]
    fn ttf_name_table_prefers_id16_and_falls_back_to_id1() {
        let utf16_id1: Vec<u8> = "Osamu Mono Regular"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();
        let utf16_id16: Vec<u8> = "Osamu Mono"
            .encode_utf16()
            .flat_map(u16::to_be_bytes)
            .collect();

        let with_id16 = build_synthetic_ttf(&[
            (3, 0x0409, 1, &utf16_id1),
            (3, 0x0409, 16, &utf16_id16),
        ]);
        assert_eq!(ttf_family_name_bytes(&with_id16).as_deref(), Some("Osamu Mono"));

        let only_id1 = build_synthetic_ttf(&[(3, 0x0409, 1, &utf16_id1)]);
        assert_eq!(ttf_family_name_bytes(&only_id1).as_deref(), Some("Osamu Mono Regular"));

        let mac_id1 = build_synthetic_ttf(&[(1, 0, 1, b"CS Caleb Mono")]);
        assert_eq!(ttf_family_name_bytes(&mac_id1).as_deref(), Some("CS Caleb Mono"));

        assert_eq!(ttf_family_name_bytes(b"short"), None);
    }
}
