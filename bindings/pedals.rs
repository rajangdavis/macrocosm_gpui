//! The pedals table for bindings/pedals.rb (`rust_file "pedals.rs", as: :pedals_rt`): names, enclosure colours,
//! art folders, and Meris factory presets, matching the Ruby reference.

const NAMES: [&str; 6] = ["Enzo", "Hedra", "Polymoon", "Mercury7", "Ottobit Jr", "Mobius"];
const BODIES: [i64; 6] = [0xdeae1b, 0xcfcfcf, 0xfcfcfc, 0x286bb3, 0x000000, 0x000000];
const ART: [&str; 6] = ["meris_enzo", "meris_hedra", "meris_polymoon", "meris_mercury7", "meris_ottobit_jr", "strymon_mobius"];

/// (slot, name, message) for every factory preset.
const PRESETS: &[(i64, &str, &str)] = &[
    (0, "PolySwell", "f00020100001032601067b7f217b3900547f0066007f007f007f407b7f217b3900547f006600f7"),
    (0, "PolyRing", "f000201000010326023e00653b0413002c004437007f007f007f005a7f3b1c6507253f000079f7"),
    (0, "SparkArp", "f000201000010326033a5a53513f0000007f0048007f005f7f08007b7f7f3f00000024004800f7"),
    (0, "MonoEcho", "f00020100001032604444c3e002c3900547f0058597f003f7f3f007f7f35783500544200663bf7"),
    (0, "PolyGlide", "f00020100001032605055a7f52470066005d001d007f007f007f057f7f52433c660052001d00f7"),
    (0, "DarkArp", "f00020100001032606002d7f7f2b7900007f0036007f005f7f2103607f7f3f00000022002900f7"),
    (0, "MonoTyrell", "f000201000010326073e7f7f7f3f7f00545e311e547f7f3f003f007f7f21603500541200662bf7"),
    (0, "ShiftTrem", "f00020100001032608597f2821003000007011003f7f0000003f3d7f7f21001100007000003ff7"),
    (0, "BellLab", "f0002010000103260961007f62005810367f6658247f0000002a75007f622c5873337f004f24f7"),
    (0, "Woodwind", "f0002010000103260a78337f7f41390000660000537f0000003f7f337f7f4139000066000053f7"),
    (0, "RileyCurve", "f0002010000103260b445d7f7f3f00004b380000007f005f0008445d7f7f3f39004b7f000000f7"),
    (0, "PondBass", "f0002010000103260c077f5a6b787f2a547f005c507f003f000c417f5a6b782c2a547f005c50f7"),
    (0, "Starland", "f0002010000103260d407b7f7f7a3961547f6e62007f007f7f35747b7f7f7a1f61547f006200f7"),
    (0, "FormantRing", "f0002010000103260e1d227f7f00000031207f7b1f7f0000006d2031777f000500351d7f7f22f7"),
    (0, "LinkArp", "f0002010000103260f7b7f7f7f490000353a002f007f005f7f190b7f7f7f0005000022002900f7"),
    (0, "ExpSweep", "f000201000010326105a7f52006000004b5100003f7f7f0000223c557f005e00004d00007000f7"),
    (1, "SeriesSequence", "f00020100001042601000060606e740000002a557f7f003f0034000060606e740000532a557ff7"),
    (1, "PitchEcho", "f000201000010426020022713f3f740000722a687f7f7f5f00340022713f767f00007f2a687ff7"),
    (1, "MicroFall", "f000201000010426030044713f00000000540b557f7f0000000d0044710000430000540b5512f7"),
    (1, "MicroChorus", "f000201000010426040023654242400000200006077f005f7f0d002365420840000020000607f7"),
    (1, "HardTuneTriplet", "f0002010000104260500007f3f4b5d003700003f7f7f003f001200007f3f4e5d023700003f7ff7"),
    (1, "StereoOctave", "f000201000010426067f0075040127001d000000007f7f5f001a00066b4b5b6700006b1f457ff7"),
    (1, "CarlePlaceShred", "f000201000010426077f00766b00597f00003f557f7f005f00157f00766b00597f5a613f557ff7"),
    (1, "ExpressionSteel", "f000201000010426080000715a646e0000000000007f00007f340000715a6465000000000000f7"),
    (1, "TickTock", "f000201000010426097f00711e086200005f407f117f003f7f347f00711d2d6200005b407f11f7"),
    (1, "Layers", "f0002010000104260a00006e07627100006a40407f7f7f5f7f3600006e32004d00006a40407ff7"),
    (1, "ExpressionShift", "f0002010000104260b7f007150002b0000002a557f7f005f7f007f00717500090000002a557ff7"),
    (1, "PentatonicCorrect", "f0002010000104260c00007f3f52687f32000000007f0000001600007f3f52687f3200003f7ff7"),
    (1, "InfiniteArcade", "f0002010000104260d7f007100004a00007f2a557f7f000000077f007100003700007f2a557ff7"),
    (1, "MirrorGlide", "f0002010000104260e007367623e53007f6a2c2a7f7f7f5f001a00737f080d07007f6a2c2a7ff7"),
    (1, "BumbleTrail", "f0002010000104260f7f0062363d490000002a557f7f003f00137f0062494d530000002a557ff7"),
    (1, "FoldingIntervals", "f0002010000104261000007123546c007c3a2a557f7f00007f150000716d2f12007f312a557ff7"),
    (2, "MultiplyOne", "f0002010000102260150655d000000053f0004003e7f0000004c50616f4f6900123f0008003ef7"),
    (2, "MultiMem", "f000201000010226027f334f2b002805407f057f527f000000787f66710f002805407f057f52f7"),
    (2, "LateShift", "f000201000010226037f5f735a01000c3f7f7700777f0000007840656b7f68020c3f7f77003ff7"),
    (2, "DarkMod", "f000201000010226044c45642e001d001a00007f597f000000484c66642e001d001a00007f59f7"),
    (2, "TogglePhase", "f000201000010226055b0e5f00002d1e3f006800007f005f7f56140e5f00002d1e3f7f680000f7"),
    (2, "DarkDimension", "f00020100001022606515f627f3933000e00177f3f7f0000004d28776c7f6f20003f00177f3ff7"),
    (2, "PhaserPan", "f0002010000102260752412110005f093f00080a3f7f007f004d527f6d10003a093f7f080a3ff7"),
    (2, "ShiftFlange", "f000201000010226087f001d25005a6b3f7f1a7f007f00007f787f0067385b7f6b3f7f1b7f00f7"),
    (2, "SpectralDecay", "f000201000010226097f6f747f6d57063f1c0500007f000000787f5c747f6d5706141c050000f7"),
    (2, "Elevate", "f0002010000102260a7f78597c00755d3f0b087f017f00007f787f5b597c00755d150b087f01f7"),
    (2, "SlowPhase", "f0002010000102260b244d68000000133f7f0000007f003f00227f5f735a01000c3f7f770077f7"),
    (2, "DynamicEcho", "f0002010000102260c504c50351e35143f7f06083f7f0000004c7f696749655a5e3f7f060837f7"),
    (2, "NativeFlange", "f0002010000102260d2c646300005805407f1e01007f003f7f2a147f7f7f00220b22401e0325f7"),
    (2, "GravityHarp", "f0002010000102260e7f5a656465584d5e7f0e7f187f003f0078597f657f5c5b4d417f0e7f18f7"),
    (2, "DimensionChorus", "f0002010000102260f5000207f7f1d053f00047f567f0000004c507e207f7f1d053f00047f56f7"),
    (2, "FlangeEcho", "f000201000010226102c241d00003405270004053d7f0000002a7f4a392d003405270004053df7"),
    (3, "UltraPlate", "f00020100001012601500c4d7f007f0015587f3f007f000000007f7f7f7f007f7f00587f3f00f7"),
    (3, "OctaveUp", "f000201000010126027f1b4d657f7f0029587f3f007f000000007f1b4d657f7f0029007f3f00f7"),
    (3, "DownShift", "f00020100001012603700c4d7f217f0015587f3f007f007f0000700c4d7f497f001558003f00f7"),
    (3, "BloomVibe", "f00020100001012604100c4d7f007f0015587f3f7f7f007f00007f0c7e7f007f0015587f3f7ff7"),
    (3, "ExpSustain", "f000201000010126053f045f7f007f0015587f3f007f0000000070045f7f007f0015587f3f00f7"),
    (3, "Drift", "f00020100001012606653f700000297f0058003f007f007f0000653f700000297f0000003f7ff7"),
    (3, "UpLift", "f000201000010126077f1b4d655f7f00291b7f3f007f000000007f1b7f655f7f00291b7f3f00f7"),
    (3, "PitchSwell", "f000201000010126087f50707f3f7f0004587f3f007f7f0000005850707f507f0004007f3f00f7"),
    (3, "SubTerra", "f000201000010126097f007049297f001b587f3f007f7f7f00007f007f49027f001b587f3f00f7"),
    (3, "ResoVerb", "f0002010000101260a007f707f7f7f001b00003f007f007f0000007f707f7f7f001b7f003f7ff7"),
    (3, "ParasiticDecay", "f0002010000101260b3f7f217f7f3f7f007f007f007f007f00003f7f217f7f3f7f7f7f007f00f7"),
    (3, "GlassRegen", "f0002010000101260c653f70005f297f0058003f007f007f0000653f70005f297f00007f3f00f7"),
    (3, "SmallHall", "f0002010000101260d3f0c703f003f0000587f3f007f000000007f0c707f007f0000587f3f00f7"),
    (3, "SpatialSustain", "f0002010000101260e70045f7f007f0015587f3f007f0000000070295f7f007f0015587f3f00f7"),
    (3, "PianoBass", "f0002010000101260f00007e7f027f001b58003f007f007f000000007f7f027f001b58003f7ff7"),
    (3, "FadedOctave", "f000201000010126107f007e7f027f001b58003f007f7f7f00007f007e7f027f001b58003f7ff7"),
    (4, "CycleArp", "f000201000010026017f7f7f007f32261a0366573f00000000153f3f3a007f32261a0366573ff7"),
    (4, "JumpSeq", "f000201000010026027f5a7f3b672c07253f5865797f0000001c7f5a7f3b670007253f586579f7"),
    (4, "FilterSeq", "f000201000010026037f433a607f0e792b12020a297f007f00197f2900607f0e792b12020a29f7"),
    (4, "StutterBits", "f00020100001002604773b366a0d1d2557634300007f00000027767f366a0d1d255763430000f7"),
    (4, "OutRun", "f000201000010026057b4521004a237c013f7009007f000000187c1921004a237c013f700900f7"),
    (4, "TripleOctave", "f00020100001002606417f7f007f2e777705043f417f00000017797f7f007f2e777705043f41f7"),
    (4, "NoCoast", "f000201000010026077f49264f22373e301e1100007f000000217f1b204e25313e301e110000f7"),
    (4, "Ghost", "f000201000010026083d7f7f0047345b69503500007f0000000b3d7f7f107f345b6950350000f7"),
    (4, "ExpFilterBass", "f000201000010026097f1331005b170803404100007f000000177f5a31005b17080340410000f7"),
    (4, "ExpFuzzBit", "f0002010000100260a7f42240000220a1c283f58667f000000557f15240000220a1c283f5866f7"),
    (4, "ExpBassSeq", "f0002010000100260b7f2f336a4e214030512654657f000000147f54336a4e21403051265465f7"),
    (4, "TriggeredTrem", "f0002010000100260c7f7f7f012a35407f3e7f00007f0000001a7f7f7f32432e427f087f407ff7"),
    (4, "AutoArp", "f0002010000100260d7f4536007f082f3f596e5a3e7f000000097f1836007f082f3f596e5a3ef7"),
    (4, "StutterSub", "f0002010000100260e7f7f7f6c00445578062427417f00000016474328007f44557806242741f7"),
    (4, "FuzzFilter", "f0002010000100260f7f572b007f1412310d5807757f007f00237f572b007f7f12310d580775f7"),
    (4, "Quest", "f000201000010026107f7f7f007f1e517f515e573f7f000000157f7f7f007f48517f515e573ff7"),
];

pub fn slot(name: &str) -> i64 {
    NAMES.iter().position(|n| *n == name).map_or(-1, |i| i as i64)
}

pub fn body(slot: i64) -> i64 {
    usize::try_from(slot).ok().and_then(|i| BODIES.get(i).copied()).unwrap_or(0x000000)
}

pub fn art(slot: i64) -> String {
    usize::try_from(slot).ok().and_then(|i| ART.get(i)).copied().unwrap_or("").to_string()
}

pub fn names(slot: i64) -> Vec<String> {
    PRESETS.iter().filter(|p| p.0 == slot).map(|p| p.1.to_string()).collect()
}

pub fn preset(slot: i64, name: &str) -> String {
    PRESETS.iter().find(|(s, n, _)| *s == slot && *n == name).map_or("", |p| p.2).to_string()
}

pub fn name_of(slot: i64, message: &str) -> String {
    PRESETS.iter().find(|(s, _, m)| *s == slot && *m == message).map_or("", |p| p.1).to_string()
}

/// The tiles' order, by slot.
const TILES: [usize; 6] = [1, 0, 5, 2, 3, 4];

pub fn first_on(channels: &str) -> String {
    let on = |s: usize| channels.get(s * 2..s * 2 + 2).and_then(|h| u8::from_str_radix(h, 16).ok()).is_some_and(|c| c > 0);
    TILES.iter().find(|&&s| on(s)).map_or("", |&s| NAMES[s]).to_string()
}

pub fn factory() -> String {
    (0..5).filter_map(|s| PRESETS.iter().find(|p| p.0 == s)).map(|p| p.2).collect()
}

/// Your presets, from the stored string: (slot, name, message) for each "slot|name|message" line.
fn lines(user: &str) -> Vec<(i64, String, String)> {
    user.lines()
        .filter_map(|l| {
            let mut p = l.splitn(3, '|');
            let s = p.next()?.parse().ok()?;
            let n = p.next()?;
            let m = p.next()?;
            Some((s, n.to_string(), m.to_string()))
        })
        .collect()
}

fn joined(rows: &[(i64, String, String)]) -> String {
    rows.iter().map(|(s, n, m)| format!("{s}|{n}|{m}\n")).collect()
}

/// (name, message) for your presets for a pedal.
fn mine(user: &str, slot: i64) -> Vec<(String, String)> {
    lines(user).into_iter().filter(|r| r.0 == slot).map(|(_, n, m)| (n, m)).collect()
}

pub fn count(user: &str, slot: i64) -> i64 {
    (names(slot).len() + mine(user, slot).len()) as i64
}

pub fn name_at(user: &str, slot: i64, i: i64) -> String {
    let all: Vec<String> = names(slot).into_iter().chain(mine(user, slot).into_iter().map(|p| p.0)).collect();
    usize::try_from(i).ok().and_then(|i| all.get(i).cloned()).unwrap_or_default()
}

pub fn clone_name(user: &str, slot: i64, name: &str) -> String {
    let mut base = name;
    if let Some(i) = name.rfind(" copy") {
        let rest = &name[i + 5..];
        if rest.is_empty() || (rest.len() > 1 && rest.starts_with(' ') && rest[1..].bytes().all(|b| b.is_ascii_digit())) {
            base = &name[..i];
        }
    }
    let taken: Vec<String> = names(slot).into_iter().chain(mine(user, slot).into_iter().map(|p| p.0)).collect();
    let mut n = 1;
    loop {
        let c = if n == 1 { format!("{base} copy") } else { format!("{base} copy {n}") };
        if !taken.contains(&c) {
            return c;
        }
        n += 1;
    }
}

pub fn new_name(user: &str, slot: i64) -> String {
    let taken: Vec<String> = names(slot).into_iter().chain(mine(user, slot).into_iter().map(|p| p.0)).collect();
    let mut n = 1;
    loop {
        let c = if n == 1 { "New preset".to_string() } else { format!("New preset {n}") };
        if !taken.contains(&c) {
            return c;
        }
        n += 1;
    }
}

pub fn is_mine(user: &str, slot: i64, i: i64) -> bool {
    i >= names(slot).len() as i64 && i < count(user, slot)
}

pub fn message_for(user: &str, slot: i64, name: &str) -> String {
    mine(user, slot).into_iter().find(|p| p.0 == name).map(|p| p.1).unwrap_or_else(|| preset(slot, name))
}

pub fn name_for(user: &str, slot: i64, message: &str) -> String {
    mine(user, slot).into_iter().find(|p| p.1 == message).map(|p| p.0).unwrap_or_else(|| name_of(slot, message))
}

pub fn mobius_presets() -> Vec<String> {
    (0..200).map(|n| n.to_string()).collect()
}

pub fn all_names(user: &str, slot: i64) -> Vec<String> {
    names(slot).into_iter().chain(mine(user, slot).into_iter().map(|p| p.0)).collect()
}

pub fn save(user: &str, slot: i64, name: &str, message: &str) -> String {
    let clean = name.replace(['|', '\n'], " ").trim().to_string();
    if clean.is_empty() || names(slot).contains(&clean) {
        return user.to_string();
    }
    let mut rows: Vec<_> = lines(user).into_iter().filter(|r| !(r.0 == slot && r.1 == clean)).collect();
    rows.push((slot, clean, message.to_string()));
    joined(&rows)
}

pub fn remove(user: &str, slot: i64, name: &str) -> String {
    let rows: Vec<_> = lines(user).into_iter().filter(|r| !(r.0 == slot && r.1 == name)).collect();
    joined(&rows)
}

pub fn clean_name(name: &str) -> String {
    name.replace(['|', '\n'], " ").trim().to_string()
}

pub fn rename(user: &str, slot: i64, old: &str, new: &str) -> String {
    let clean = clean_name(new);
    let taken = clean != old && mine(user, slot).iter().any(|p| p.0 == clean);
    if clean.is_empty() || names(slot).contains(&clean) || taken {
        return user.to_string();
    }
    let rows: Vec<_> = lines(user)
        .into_iter()
        .map(|(s, n, m)| if s == slot && n == old { (s, clean.clone(), m) } else { (s, n, m) })
        .collect();
    joined(&rows)
}

