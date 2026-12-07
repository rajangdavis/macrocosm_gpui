//! Your macros, for bindings/macros.rb (`rust_file "macros.rs", as: :macros_rt`): one string, a line
//! "name|slot=message;slot=message" each. The Ruby bodies there are the reference.

use std::collections::BTreeMap;

type Row = (String, BTreeMap<i64, String>);

fn rows(macros: &str) -> Vec<Row> {
    macros
        .lines()
        .filter_map(|l| {
            let (n, rest) = l.split_once('|')?;
            let m = rest
                .split(';')
                .filter(|e| !e.is_empty())
                .map(|e| {
                    let (s, m) = e.split_once('=').unwrap_or((e, ""));
                    (s.parse().unwrap_or(0), m.to_string())
                })
                .collect();
            Some((n.to_string(), m))
        })
        .collect()
}

fn joined(rows: &[Row]) -> String {
    rows.iter()
        .map(|(n, m)| format!("{n}|{}\n", m.iter().map(|(s, x)| format!("{s}={x}")).collect::<Vec<_>>().join(";")))
        .collect()
}

fn taken(macros: &str, name: &str) -> bool {
    rows(macros).iter().any(|r| r.0 == name)
}

fn free(macros: &str, base: &str) -> String {
    let mut n = 1;
    loop {
        let c = if n == 1 { base.to_string() } else { format!("{base} {n}") };
        if !taken(macros, &c) {
            return c;
        }
        n += 1;
    }
}

pub fn count(macros: &str) -> i64 {
    rows(macros).len() as i64
}

pub fn name_at(macros: &str, i: i64) -> String {
    usize::try_from(i).ok().and_then(|i| rows(macros).get(i).map(|r| r.0.clone())).unwrap_or_default()
}

pub fn new_name(macros: &str) -> String {
    free(macros, "New macro")
}

pub fn clone_name(macros: &str, name: &str) -> String {
    let mut base = name;
    if let Some(i) = name.rfind(" copy") {
        let rest = &name[i + 5..];
        if rest.is_empty() || (rest.len() > 1 && rest.starts_with(' ') && rest[1..].bytes().all(|b| b.is_ascii_digit())) {
            base = &name[..i];
        }
    }
    free(macros, &format!("{base} copy"))
}

pub fn add(macros: &str, name: &str) -> String {
    let clean = name.replace(['|', '\n'], " ").trim().to_string();
    if clean.is_empty() || taken(macros, &clean) {
        return macros.to_string();
    }
    let mut r = rows(macros);
    r.push((clean, BTreeMap::new()));
    joined(&r)
}

pub fn put(macros: &str, name: &str, slot: i64, message: &str) -> String {
    let r: Vec<Row> = rows(macros)
        .into_iter()
        .map(|(n, mut m)| {
            if n == name {
                m.insert(slot, message.to_string());
            }
            (n, m)
        })
        .collect();
    joined(&r)
}

pub fn message(macros: &str, name: &str, slot: i64) -> String {
    rows(macros).into_iter().find(|r| r.0 == name).and_then(|r| r.1.get(&slot).cloned()).unwrap_or_default()
}

pub fn number(macros: &str, name: &str, slot: i64) -> i64 {
    let m = message(macros, name, slot);
    if !m.is_empty() && m.bytes().all(|b| b.is_ascii_digit()) { m.parse().unwrap_or(-1) } else { -1 }
}

pub fn without(macros: &str, name: &str, slot: i64) -> String {
    let r: Vec<Row> = rows(macros)
        .into_iter()
        .map(|(n, mut m)| {
            if n == name {
                m.remove(&slot);
            }
            (n, m)
        })
        .collect();
    joined(&r)
}

pub fn without_pedal(macros: &str, name: &str, slot: i64) -> String {
    [0, 10, 20, 30, 40, 50].iter().fold(macros.to_string(), |m, k| without(&m, name, slot + k))
}

pub fn setting(macros: &str, name: &str, key: i64, default: i64) -> i64 {
    let n = number(macros, name, key);
    if n < 0 { default } else { n }
}

pub fn scaled(macros: &str, name: &str, slot: i64, v: i64) -> i64 {
    let heel = setting(macros, name, slot + 40, 0);
    heel + ((setting(macros, name, slot + 50, 127) - heel) * v).div_euclid(127)
}

pub fn values() -> Vec<String> {
    (0..128).map(|n| n.to_string()).collect()
}

pub fn rename(macros: &str, old: &str, new: &str) -> String {
    let clean = new.replace(['|', '\n'], " ").trim().to_string();
    if clean.is_empty() || (clean != old && taken(macros, &clean)) {
        return macros.to_string();
    }
    let r: Vec<Row> = rows(macros).into_iter().map(|(n, m)| if n == old { (clean.clone(), m) } else { (n, m) }).collect();
    joined(&r)
}

pub fn copy(macros: &str, name: &str, new: &str) -> String {
    let mut r = rows(macros);
    match r.iter().find(|x| x.0 == name).map(|x| x.1.clone()) {
        Some(m) if !taken(macros, new) => {
            r.push((new.to_string(), m));
            joined(&r)
        }
        _ => macros.to_string(),
    }
}

pub fn remove(macros: &str, name: &str) -> String {
    let r: Vec<Row> = rows(macros).into_iter().filter(|x| x.0 != name).collect();
    joined(&r)
}
