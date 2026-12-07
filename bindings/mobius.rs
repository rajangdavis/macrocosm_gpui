//! The Strymon Mobius' CC state, for bindings/mobius.rb (`rust_file "mobius.rs", as: :mobius_rt`): one byte a CC, CC n
//! at byte n, in unspaced hex. The Ruby bodies there are the reference; its examples run against these in `cargo test`.

const SPREAD: &[&str] = &["Off", "1/4", "Half", "3/4", "Full"];
const OFF_ON: &[&str] = &["Off", "On"];
const LFO: &[&str] = &["Sine", "Triangle", "Square", "Ramp", "Saw", "Random", "Envelope"];
const VOWELS: &[&str] = &["AA", "EE", "EYE", "OH", "OOH", "Random"];

/// The lists, by CC (the same table as the Ruby's `lists`).
const LISTS: &[(&[i64], &[&str])] = &[
    (&[19], &["Chorus", "Flanger", "Rotary", "Vibe", "Phaser", "Filter", "Formant", "Vintage Trem", "Pattern Trem",
              "AutoSwell", "Destroyer", "Quadrature"]),
    (&[28], &["dBucket", "Multi", "Vibrato", "Detune", "Digital"]),
    (&[24], &["Silver", "Grey", "Black +", "Black -", "Zero +", "Zero -"]),
    (&[39, 114, 32], OFF_ON),
    (&[43], &["Vibrato", "Chorus"]),
    (&[44], &["2 Stage", "4 Stage", "6 Stage", "8 Stage", "12 Stage", "16 Stage", "Barber Pole"]),
    (&[46], &["Sine", "Square", "Ramp", "Tri"]),
    (&[47, 69, 115], SPREAD),
    (&[48], &["Low Pass", "Wah", "High Pass"]),
    (&[49], &["Sine", "Triangle", "Square", "Ramp", "Saw", "Random", "Envelope +", "Envelope -"]),
    (&[65, 66], VOWELS),
    (&[67, 56], LFO),
    (&[31], &["Tube", "Harmonic", "Photoresistor"]),
    (&[113], &["Sine", "Triangle", "Square", "Rectangle", "Pulse", "Ramp", "Saw"]),
    (&[58], &["Exponential", "Quadratic", "Ramp", "Logarithmic"]),
    (&[62], &["Off", "Portable Vintage Amp", "Victrola Phonograph", "70s Clock Radio", "Bullhorn Megaphone",
              "Cheerleader's Megaphone", "Antique Telephone", "Cell Phone", "Apartment Intercom"]),
    (&[53], &["AM", "FM", "Freq Shift +", "Freq Shift -"]),
];

/// The stepped knobs' tops (the Ruby's `tops`).
const TOPS: &[(i64, i64)] = &[
    (29, 17), (30, 20), (25, 17), (26, 17), (34, 17), (35, 17), (36, 17), (37, 17), (40, 17), (41, 20), (42, 17),
    (45, 17), (68, 17), (50, 18), (51, 18), (52, 20), (105, 17), (106, 18), (107, 18), (108, 18), (109, 18),
    (110, 18), (111, 18), (112, 18), (57, 22), (59, 20), (61, 20), (63, 18), (64, 20), (54, 17), (55, 20),
];

fn bytes(hex: &str) -> Vec<i64> {
    let digits: Vec<char> = hex.chars().filter(|c| !c.is_whitespace()).collect();
    digits.chunks(2).map(|p| i64::from_str_radix(&p.iter().collect::<String>(), 16).unwrap_or(0)).collect()
}

fn list(cc: i64) -> &'static [&'static str] {
    LISTS.iter().find(|(ccs, _)| ccs.contains(&cc)).map_or(&[], |(_, names)| *names)
}

pub fn value(state: &str, cc: i64) -> i64 {
    if !(0..=127).contains(&cc) {
        return 0;
    }
    bytes(state).get(cc as usize).copied().unwrap_or(0)
}

pub fn set(state: &str, cc: i64, v: i64) -> String {
    let mut b = bytes(state);
    if b.len() < 128 {
        b.resize(128, 0);
    }
    if (0..=127).contains(&cc) {
        b[cc as usize] = v.clamp(0, top(cc));
    }
    b.iter().map(|x| format!("{:02x}", x)).collect()
}

pub fn top(cc: i64) -> i64 {
    let l = list(cc);
    if !l.is_empty() {
        return l.len() as i64 - 1;
    }
    TOPS.iter().find(|(c, _)| *c == cc).map_or(127, |(_, t)| *t)
}

pub fn options(cc: i64) -> Vec<String> {
    list(cc).iter().map(|s| s.to_string()).collect()
}

pub fn choice(state: &str, cc: i64) -> String {
    list(cc).get(value(state, cc) as usize).map_or(String::new(), |s| s.to_string())
}

pub fn index(cc: i64, name: &str) -> i64 {
    list(cc).iter().position(|s| *s == name).map_or(0, |i| i as i64)
}
