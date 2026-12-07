#![allow(dead_code)]
//! A Meris pedal's sysex as hex, for bindings/meris.rb (`rust_file "meris.rs", as: :meris_rt`): every pedal's
//! 39-byte message end to end, pedal `slot` at bytes slot * 39 onward. The Ruby bodies there are the reference; its
//! examples run against these in `cargo test`.

fn bytes(hex: &str) -> Vec<i64> {
    let digits: Vec<char> = hex.chars().filter(|c| !c.is_whitespace()).collect();
    digits.chunks(2).map(|p| i64::from_str_radix(&p.iter().collect::<String>(), 16).unwrap_or(0)).collect()
}

fn hex(b: &[i64]) -> String {
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn byte(hex: &str, i: i64) -> i64 {
    usize::try_from(i).ok().and_then(|i| bytes(hex).get(i).copied()).unwrap_or(0)
}

pub fn put(hex_in: &str, i: i64, v: i64) -> String {
    let mut b = bytes(hex_in);
    if let Some(x) = usize::try_from(i).ok().and_then(|i| b.get_mut(i)) {
        *x = v.clamp(0, 127);
    }
    hex(&b)
}

pub fn at(sysex: &str, slot: i64, i: i64) -> i64 {
    byte(sysex, slot * 39 + i)
}

pub fn set(sysex: &str, slot: i64, i: i64, v: i64) -> String {
    put(sysex, slot * 39 + i, v)
}

pub fn knob(sysex: &str, slot: i64, cc: i64, expression: i64) -> i64 {
    let heel = at(sysex, slot, cc - 7);
    heel + ((at(sysex, slot, cc + 10) - heel) * expression).div_euclid(127)
}

pub fn turn(sysex: &str, slot: i64, cc: i64, v: i64, expression: i64) -> String {
    set(sysex, slot, if expression <= 63 { cc - 7 } else { cc + 10 }, v)
}

pub fn message(sysex: &str, slot: i64) -> String {
    let b = bytes(sysex);
    match usize::try_from(slot) {
        Ok(s) if s * 39 < b.len() => hex(&b[s * 39..(s * 39 + 39).min(b.len())]),
        _ => String::new(),
    }
}

pub fn with_message(sysex: &str, slot: i64, message: &str) -> String {
    let mut b = bytes(sysex);
    if let Ok(s) = usize::try_from(slot) {
        if s * 39 < b.len() {
            let end = (s * 39 + 39).min(b.len());
            b.splice(s * 39..end, bytes(message));
        }
    }
    hex(&b)
}
