# Morningstar MC8 Pro & ML10X SysEx Protocol Reference

Verified against live MIDI SysEx captures on real hardware:
- **MC8 Pro** — firmware **v3.14.0** (upgraded from v3.13.6)
- **ML10X rev B** — firmware **v1.2.0** (cross-checked against [ragb/ml10x-access-rs](https://github.com/ragb/ml10x-access-rs))

Covers byte-for-byte verified MC8 Pro raw SysEx encoding, MC8 Pro Expression Preset assignment, MC8 Pro ML10X control messages, and ML10X live RAM vs. flash routing.

See also [`docs/morningstar-external-sysex-updated.md`](./morningstar-external-sysex-updated.md) for a complete, submission-ready update to Morningstar's official [SysEx Documentation for External Applications](https://help.morningstar.io/en/article/sysex-documentation-for-external-applications-1n7gb7c) (fixing `op2: 05h` `F7`→`7F` EOX bug, `op2: 30h` return opcode typo, PRO 32-slot range, and adding the verified `06 11` & ML10X v1.2.0 specs + full PRO color chart).

---

## 1. Shared Morningstar Framing

Both MC8 Pro (`model = 0x08`) and ML10X (`model = 0x07`) use the same 16-byte SysEx header, `0x7F` typed body segments, and 7-bit XOR checksum:

```text
idx   field             value / notes
----  ----------------  --------------------------------------------------------
0     SOX               0xF0
1..3  Manufacturer ID   0x00 0x21 0x24 (Morningstar Engineering)
4     Model ID          0x00=PROBE, 0x06=MC6PRO, 0x07=ML10X, 0x08=MC8PRO
5     Version / Dir     0x00 outbound (host->device); 0x04 inbound on MC8 Pro
6..13 P1..P8            8 function / parameter bytes (each masked to 7 bits)
14    LEN_MSB           0x00 outbound; inbound = ((total_len >> 7) & 0x3F) | (flag << 6)
15    LEN_LSB           0x00 outbound; inbound = total_len & 0x7F
16..  Body segments     zero or more segments: 0x7F <seg_id> <len> <data[0..len]>
N-2   Checksum          XOR of bytes[0..N-2] (including 0xF0), masked & 0x7F
N-1   EOX               0xF7
```

### Checksum
```rust
fn checksum(frame: &[u8]) -> u8 {
    frame[..frame.len() - 2].iter().fold(0u8, |acc, &b| acc ^ b) & 0x7F
}
```

### Data segments
Each segment is encoded as `7F <seg_id> <len> <payload...>` with all payload bytes masked to 7 bits (`& 0x7F`).

---

## 2. MC8 Pro (Firmware v3.14.0, Model `0x08`)

### 2.1 Session Envelope (Editor Internal Protocol)

Unlike the documented `0x70` External API (which only writes RAM), persistent flash writes use the internal editor protocol:

| Step | Dir | Frame (hex) | Meaning |
| --- | --- | --- | --- |
| Connect | E→D | `F0 00 21 24 00 00 00 1B 00 00 00 00 00 00 00 00 6E F7` | Enter editor mode (`model=00 P2=1B`) |
| Connected | D→E | `F0 00 21 24 08 04 00 7D 01 00 00 00 00 00 00 12 17 F7` | Editor mode active (`ver=04`) |
| Ack (editor) | E→D | `F0 00 21 24 08 00 00 7F <rx_cs> 00 00 00 00 00 00 00 <cs> F7` | Editor echoes received frame checksum in `P3` |
| Select Preset | E→D | `F0 00 21 24 08 00 00 1D <preset> 00 00 00 00 00 00 00 <cs> F7` | `preset` = `0..23` (A..X); device replies `06 01` (1032B) |
| Select Exp | E→D | `F0 00 21 24 08 00 00 1E <exp> 00 00 00 00 00 00 00 <cs> F7` | `exp` = `0..3` (Omniport 1..4); device replies `06 01` (1032B) |
| Write Preset | E→D | `06 11` — **1030 bytes** (see §2.2) | Persists Preset or Expression Preset to flash |
| Write Ack | D→E | `F0 00 21 24 08 04 01 10 00 00 00 00 00 00 00 12 7A F7` | Internal write accepted & persisted |
| Disconnect | E→D | `F0 00 21 24 08 00 00 1C 00 00 00 00 00 00 00 00 61 F7` | Exit editor mode |
| Disconnected | D→E | `F0 00 21 24 08 04 00 7D 00 00 00 00 00 00 00 12 16 F7` | Back in live performance mode |

### 2.2 Whole-Preset & Expression-Preset Write Frame (`06 11`, 1030 bytes)

Exact byte map confirmed across live MC8 Pro v3.14.0 hardware captures:

| Byte offset | Len | Content |
| --- | --- | --- |
| `0..16` | 16 | Header: `F0 00 21 24 08 00  06 11 <bank> <slot> <is_exp> 00 00 00  00 00` |
| `16..22` | 6 | `seg 00`: `7F 00 03  01 <slot> <is_exp>` |
| `22..854` | 832 | 32 × 26-byte message segments: `7F 01 17 <23-byte record>` (`msg_idx = 0..31`) |
| `854..889` | 35 | `seg 02`: `7F 02 20` + 32-byte ASCII **Short Name** (space-padded) |
| `889..924` | 35 | `seg 03`: `7F 03 20` + 32-byte ASCII **Toggle Name** (space-padded) |
| `924..959` | 35 | `seg 04`: `7F 04 20` + 32-byte ASCII **Long Name** (space-padded) |
| `959..993` | **34** | `seg 05`: `7F 05 20` + **31 bytes** preset flags/colors *(see quirk below!)* |
| `993..1028` | 35 | `seg 06`: `7F 06 20` + 32-byte ASCII **Shift Name** (space-padded) |
| `1028` | 1 | XOR checksum |
| `1029` | 1 | `0xF7` |

Total = `16 + 6 + 832 + 35 + 35 + 35 + 34 + 35 + 2 = 1030` bytes.

**Header fields:**
- `bank` (byte 8): 0-based bank index (`0` = Bank 1 .. `127` = Bank 128).
- `slot` (byte 9): for normal presets, `0..23` = Preset A..X; for expression presets, `0..3` = Exp 1..4.
- `is_exp` (byte 10 and `seg 00[2]`): `0x00` = normal switch preset, `0x01` = expression preset.

**CRITICAL FIRMWARE / EDITOR QUIRK (`seg 05`):**
- On **write** (`06 11`, 1030 bytes), `seg 05` writes header `7F 05 20` (declaring length `0x20 = 32`) **followed by only 31 data bytes** (`bytes 962..992`), and immediately begins `seg 06` (`7F 06 20`) at byte `993`.
- On **read** (`06 01`, 1032 bytes), `seg 00` is 4 bytes (`00 <slot> <is_exp> 00`) and `seg 05` has all 32 data bytes — accounting for the 2-byte length difference (`1032` vs `1030`).
- Inside `seg 05` data (`962..992`): default flags are all `0x00` except bytes `8..10` (frame offsets `970..972`) which carry `07 07 07` (default text/LED/bg color indices) or `00 00 00`.

### 2.3 Message Slot Layout (`seg 01`, 23 payload bytes)

Every message slot `0..31` is `7F 01 17 <data[0..23]>`:

```text
data[0]     msg_idx     0x00..0x1F (0..31)
data[1]     msg_type    Morningstar qG message type (0x00=EMPTY, 0x01=PC/ExpCC, 0x02=CC, 0x06=SYSEX, 0x27=ML10X)
data[2..4]  d1, d2, d3  first 3 parameter bytes
data[5]     d4 / ch     MIDI channel (1..16) or parameter 4
data[6]     action      Action ID (0x00=None, 0x01=Press, 0x02=Release, ...)
data[7]     toggle_pos  Toggle position (0x00=Pos1, 0x01=Pos2, 0x02=Both, 0x03=Shift)
data[8..22] ext[0..15]  15 extended parameter bytes (PRO series; zero for short message types)
```

- **Empty slot** (normal & expression presets):
  `[idx, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x02, 0x00×15]`

### 2.4 Raw SysEx Message Encoder (`msg_type = 0x06`) — Verified Byte-for-Byte

MC8 Pro supports raw SysEx messages up to **128 body bytes** (excluding `F0` and `F7`), spread across consecutive message slots with the same `action` and `toggle_pos`:

1. Strip leading `0xF0` and trailing `0xF7` → `body` (`1..=128` bytes, each masked to 7 bits).
2. Prepend the body length as a single byte: `stream = [body.len() as u8, ...body]`.
3. Split `stream` into **18-byte chunks** (zero-pad the last chunk to 18 bytes).
   - 1–17 body bytes → **1 slot**
   - 18–35 body bytes → **2 slots**
   - 36–53 body bytes (including all **39-byte Meris** presets, body = 37 bytes) → **3 slots**
   - 72-byte ML10X Advanced routing (body = 70 bytes) → **4 slots**
   - 111-byte ML10X Simple routing (body = 109 bytes) → **7 slots**
4. For each chunk `k`, populate slot `start_idx + k`:
   - `data[0] = start_idx + k`
   - `data[1] = 0x06` (`M_SYSEX`)
   - `data[2..5] = chunk[0..3]`
   - `data[5] = 0x01` (channel/port placeholder; constant `0x01` in editor captures)
   - `data[6] = action` (`0x01` = Press)
   - `data[7] = toggle_pos` (`0x02` = Both)
   - `data[8..23] = chunk[3..18]` (15 bytes)

#### Verified Hardware Capture Test Vectors

- **1-record (`seq 109`, `mc8-sysex-1rec`)** — input `F0 00 20 10 01 02 03 F7` (6 body bytes):
  - slot 0: `00 06  06 00 20  01 01 02  10 01 02 03 00 00 00 00 00 00 00 00 00 00 00`
- **2-record (`seq 115`, `mc8-sysex-2rec`)** — 22 body bytes (`0x16`):
  - slot 0: `00 06  16 00 20  01 01 02  10 01 02 03 00 20 10 01 02 03 00 20 10 01 02`
  - slot 1: `01 06  03 00 20  01 01 02  10 01 00 00 00 00 00 00 00 00 00 00 00 00 00`
- **3-record (`seq 121`, `mc8-sysex-3rec`)** — 39-byte Meris Polymoon SysEx (37 body bytes = `0x25`):
  - slot 0: `00 06  25 00 20  01 01 02  10 00 01 02 26 01 50 65 5D 00 00 00 05 3F 00`
  - slot 1: `01 06  04 00 3E  01 01 02  7F 00 00 00 4C 50 61 6F 4F 69 00 12 3F 00 08`
  - slot 2: `02 06  00 3E 00  01 01 02  00 00 00 00 00 00 00 00 00 00 00 00 00 00 00`

### 2.5 Expression Preset Messages (`is_exp = 0x01`) — Verified

Stored in `06 11` with `P5 = 0x01` and `seg 00 = [0x01, exp_idx, 0x01]`.
Expression CC slot (`msg_type = 0x01`):

```text
[idx, 0x01, cc_num, min_val, max_val, channel, 0x00, toggle_pos, 0x00×15]
```

Verified vectors (MC8 Pro v3.14.0):
- `seq 130`: `00 01  01 00 7F  01 00 02  00×15` → CC #1, range 0..127, Channel 1, Pos Both
- `seq 133`: `00 01  01 00 7F  02 00 02  00×15` → CC #1, range 0..127, Channel 2, Pos Both
- `seq 136`: `00 01  02 00 7F  02 00 02  00×15` → CC #2, range 0..127, Channel 2, Pos Both

### 2.6 Built-in Morningstar ML10X Message Type (`msg_type = 0x27 = 39`) — Verified

Stored in `seg 01` of `06 11`:
```text
[idx, 0x27, mask_lo, mask_hi, device_id, ml10x_op, action, toggle_pos, 0x00×15]
```

When triggered, the MC8 Pro emits a **16-byte** SysEx message:
```text
F0 00 21 24 07 00 01 <mask_lo> <mask_hi> <device_id> 00 <ml10x_op> 00 00 <cs> F7
```

- `mask_lo` (7 bits): loops A Tip (bit 0), A Ring (bit 1), B Tip (bit 2), B Ring (bit 3), C Tip (bit 4), C Ring (bit 5), D Tip (bit 6).
  - Observed: `0x03` = A Tip+Ring, `0x0F` = A+B Tip+Ring, `0x3F` = A+B+C Tip+Ring.
- `mask_hi`: bits 0..2 = D Ring, E Tip, E Ring; bits 3..6 (`0x78`) = Input Tip, Input Ring, Output Tip, Output Ring.
- `device_id`: `0x00` = Omni, `0x01..0x10` = Device ID 1..16.
- `ml10x_op` sub-types:
  - `0x01` = **Set Loops** (Simple presets only: engage selected, bypass unselected)
  - `0x02` = **Engage Selected Loops** (Simple presets only)
  - `0x03` = **Disengage / Bypass Selected Loops**, `0x04` = **Toggle Selected Loops**
  - `0x06` = **Scroll Up**, `0x07` = **Scroll Down**
  - `0x08` = **Select Bank & Preset** (direct values: `P1 = bank 0..3`, `P2 = preset 0..127`; works on both Simple & Advanced presets, verified over 5-pin DIN: `F0 00 21 24 07 00 01 00 03 00 00 08 00 00 78 F7`)
  - `0x09..0x0C` = **Set / Cut / Restore / Toggle Output on Loops**

Verified vectors (`062202.jsonl` & `071740.jsonl`):
- `F0 00 21 24 07 00 01 03 78 00 00 01 00 00 09 F7` (A Tip/Ring, Omni, Set Loops)
- `F0 00 21 24 07 00 01 0F 78 00 00 01 00 00 05 F7` (A+B Tip/Ring, Omni, Set Loops)
- `F0 00 21 24 07 00 01 3F 78 00 00 01 00 00 35 F7` (A+B+C Tip/Ring, Omni, Set Loops)
- `F0 00 21 24 07 00 01 03 78 10 00 02 00 00 1A F7` (A Tip/Ring, Device ID 16, Engage Loops)

---

## 3. ML10X rev B (Firmware v1.2.0, Model `0x07`)

### 3.1 Hardware & Transport Constraints (Critical)
- **9V–18V DC power required for DIN MIDI & audio switching**: powering via USB-C alone disables switching and 5-pin DIN MIDI IN. Unplug USB-C and power-cycle on 9V DC for DIN MIDI operation.
- **5-pin DIN is unidirectional** (MIDI IN + MIDI THRU, no MIDI OUT), so the ML10X web editor requires USB-C (or MC8 Pro USB Host with MIDI Thru).
- **MC8 Pro 7-pin DIN OUT**: center the 5-pin plug carefully in the middle of the 7-pin socket.
- **MC8 Pro 1/4" Omniports do NOT transmit SysEx** — connect ML10X via 5-pin DIN OUT, 3.5mm TRS OUT (Type A), or USB Host.

### 3.2 Handshake & Navigation
- **Connect handshake** (4 frames, ~12 ms apart): `P1=00` with `P2 = 0x00 (probe), 0x18 (open), 0x13, 0x15`.
  - Device replies with `01 00` (connected), `11 00` (UUID, 53B), `11 01` (firmware `v1.2.0`, 37B), `06 01` (controller settings, 935B), `06 00` (active preset, 225B simple / 173B advanced), `06 02` (preset names).
- **Select Bank**: `P1=00 P2=16 (22) P3=<bank 0..3>`
- **Select Preset**: `P1=00 P2=12 (18) P3=<preset 0..127>`
- **Save Ack**: `F0 00 21 24 07 00 01 02 00 00 00 00 00 00 00 12 63 F7`

### 3.3 Connector IDs (Verified)

| ID | Connector | ID | Connector |
| --- | --- | --- | --- |
| `0x00` | Input Tip | `0x07` | D Tip |
| `0x01` | Input Ring | `0x08` | E Tip |
| `0x02` | Output Tip | `0x09` | A Ring |
| `0x03` | Output Ring | `0x0A` | B Ring |
| `0x04` | A Tip | `0x0B` | C Ring |
| `0x05` | B Tip | `0x0C` | D Ring |
| `0x06` | C Tip | `0x0D` | E Ring |

`0x7F` = unconnected / none.

### 3.4 RAM-Only LIVE Routing (`P3 = 0x00`) vs. Flash Save (`P3 = 0x7F`)

Confirmed in live ML10X v1.2.0 and MC8 Pro USB-C Host → ML10X USB-C hardware captures:
- **Simple mode (`06 00`)**:
  - **`P3 = 0x00`**: updates the ML10X's active routing **in RAM immediately** (zero flash wear, no `01 02` ack). Verified live via 100B (6-slot) MC8 Pro `M_SYSEX` over USB-C Host!
  - **`P3 = 0x7F`**: commits the exact same payload **to flash** for the currently selected preset slot and replies with `01 02` ack.
- **Advanced mode (`06 02`)**:
  - **`P3 = 0x00` is IGNORED by ML10X firmware v1.2.0** (verified: 51B `06 02 00` produces no routing or OLED change).
  - **`P3 = 0x7F` is REQUIRED** for Advanced mode (verified: both 51B 3-slot and 60B 4-slot `06 02 7F` update and save the active ML10X slot over USB-C Host).

#### Simple Mode (`P1 = 0x06, P2 = 0x00, P3 = 0x00|0x7F`)
Segments:
- Unconnected connectors: `7F <id> 02 <id> 7F`
- Connected hops in chain order: `7F <seg_id> 03 <from> <to> <bypass>` (`seg_id = 0x00` for Input Tip/Ring starts, else `from`; `bypass = 0x00` engaged, `0x01` bypassed)
- `seg 16` (`0x10`, len 1): Output Tip spillover (`0x7F` = none, `0..9` = loop)
- `seg 17` (`0x11`, len 1): Output Ring spillover (`0x7F` = none)
- `seg 20` (`0x14`, len 1): `0x00`
- `seg 32` (`0x20`, len 1..12): preset name ASCII (trailing spaces trimmed)

Verified capture (`seq 213`, 111 bytes — `I+→A+→B+→O+` and `I-→A-→B-→O-`, name `"ml10x-simple"`):
```text
F0 00 21 24 07 00 06 00 7F 00 00 00 00 00 00 00
  7F 06 02 06 7F  7F 0B 02 0B 7F  7F 07 02 07 7F  7F 0C 02 0C 7F  7F 08 02 08 7F  7F 0D 02 0D 7F
  7F 00 03 00 04 00  7F 04 03 04 05 00  7F 05 03 05 02 00
  7F 00 03 01 09 00  7F 09 03 09 0A 00  7F 0A 03 0A 03 00
  7F 10 01 7F  7F 11 01 7F  7F 14 01 00
  7F 20 0C 6D 6C 31 30 78 2D 73 69 6D 70 6C 65
6A F7
```
*(Change `P3` byte 8 from `7F` → `00` and recompute checksum `6A` → `15` for RAM-only live update — exact match to `seq 212`!)*

#### Advanced Mode (`P1 = 0x06, P2 = 0x02, P3 = 0x00|0x7F`) — Compact (~72 bytes!)
Segments:
- One 4-byte segment per directed edge: `7F <dst_id> 01 <src_id>`
- `seg 16` (`0x10`, len 1): Output Tip spillover (`0x7F` = none)
- `seg 17` (`0x11`, len 1): Output Ring spillover (`0x7F` = none)
- `seg 18` (`0x12`, len 1): `0x00`
- `seg 19` (`0x13`, len 3): `7F 7F 00` (loop bypass status bitmap on v1.2.0; all unbypassed)
- `seg 32` (`0x20`, len 1..12): preset name ASCII (trimmed)

Verified capture (`seq 224`, 72 bytes — `I+→A+→B+→O+` and `I-→A-→B-→O-`, name `"ml10x-adv"`):
```text
F0 00 21 24 07 00 06 02 7F 00 00 00 00 00 00 00
  7F 04 01 00  7F 09 01 01  7F 05 01 04  7F 0A 01 09  7F 02 01 05  7F 03 01 0A
  7F 10 01 7F  7F 11 01 7F  7F 12 01 00  7F 13 03 7F 7F 00
  7F 20 09 6D 6C 31 30 78 2D 61 64 76
7B F7
```

### 3.5 Live Hardware Test Findings (2026-11-30)

Verified against live MC8 Pro (v3.14.0 over Bluetooth) + ML10X (v1.2.0, Ch 16, 9V DC) hardware captures:

#### What Works (Verified)
- **Wireless MC8 Pro `06 11` flashing over Bluetooth (`MC8 PRO ... Bluetooth`)**:
  - Macrocosm's per-macro `PUSH` button wrote and persisted presets (including multi-pedal presets with 5×39B Meris SysEx + Mobius bypass = 16 slots), confirmed by MC8 Pro `01 10` write acks and `09 01` / `06 01` readbacks.
  - `00 1B` (Enter Editor Mode) is **strictly required**: sending a bare `06 11` frame without `00 1B` is ignored by firmware.
  - **BLE latency (~6.5s per session)**: `00 1B` triggers a ~12 KB (~35-frame) state dump from the MC8 Pro over BLE before it processes `00 1C` and returns `00 7D 00` (live mode). USB Port 1 completes in ~0.2s.
  - **Stale BLE CoreMIDI handles**: `midi_rig.rbst` (`r2r-midir` `send_session`) drops any cached handle and opens a fresh CoreMIDI connection per session with 300ms inter-frame pacing so BLE reconnects do not stall.
- **MC8 Pro Bluetooth → 5-pin DIN MIDI Thru (Channel Messages)**:
  - Raw Program Change on Channel 16 (`CF 03` via `midi_send_pc`, and `CF 06`) immediately switched the ML10X preset over 5-pin DIN.
  - **SysEx is NOT forwarded** over MC8 Pro BLE → 5-pin DIN Thru (even verbatim 16-byte `ml10x_ctrl` `F0 00 21 24 07 00 01 3F 78 00 00 01 00 00 35 F7` produced zero activity on ML10X).
- **Per-macro UI & dedicated channels**:
  - `macrocosm_gpui` stores per-macro MC8 Pro / ML10X config in `user_macros` keys `60..66`, renders `PUSH <bank><letter>` on `MacroRow` / `MacroRowNarrow`, and configures dedicated `MC8 PRO` (ch 15) / `ML10X` (ch 16) channels in `MAIN MENU` under the single `MIDI OUTPUT`.

#### Resolved Hardware Findings (2026-11-30)
Tested 8 isolated Bank 1 presets (`A..H`) flashed wirelessly to MC8 Pro v3.14.0 over BLE and verified against live MIDI captures:

| Switch | Payload | Size (slots) | 5-pin DIN → ML10X | USB-C Host → ML10X (9V DC) |
| --- | --- | --- | --- | --- |
| **A** | `pc:16:5` | 2B | **Worked** | **Worked** |
| **B** | `00 12 02` (Editor select Preset 2) | 18B (1) | No change | **Worked** |
| **C** | `01 00 03 00 00 08 00 00` (ML10X Msg Type select P3 via `M_SYSEX`) | 16B (1) | **Worked** | **Worked** |
| **D** | `06 02 00` (Advanced LIVE RAM, `AdvA`) | 51B (3) | No change | **No change** (`06 02 00` ignored by v1.2.0) |
| **E** | `06 02 7F` (Advanced SAVE, `AdvB`) | 51B (3) | No change | **Worked** (saved active slot) |
| **F** | `06 02 7F` (Advanced SAVE stereo, `AdvSt`) | 60B (4) | No change | **Worked** (saved active slot) |
| **G** | `06 00 00` (Simple LIVE RAM, `SimpA`) | 100B (6) | No change | **Worked** (live RAM, zero flash wear!) |
| **H** | `00 18` + `06 02 7F` | 18B+51B | No change | **Worked** (`00 18` not required over USB-C) |

**Four definitive conclusions:**
1. **5-pin DIN vs. USB-C Host split**: Over **5-pin DIN**, ML10X v1.2.0 accepts PC/CC and 16-byte `01 ...` ML10X Message Type SysEx (`C`), and ignores all Editor SysEx (`00 12`, `06 00`, `06 02`). Arbitrary routing rewrites (`06 00` / `06 02`) require **MC8 Pro USB-C Host → ML10X USB-C** (with 9V DC on ML10X; no `00 18` handshake needed).
2. **Simple LIVE (`06 00 00`) vs. Advanced SAVE (`06 02 7F`)**: Simple mode supports RAM-only live routing (`06 00 00`, zero flash wear, `G`). Advanced mode **ignores `06 02 00`** (`D`) and requires `P3 = 0x7F` (`06 02 7F`, `E`/`F`). `macrocosm_gpui` now defaults embedded ML10X routing to **Simple (`06 00 00`, RAM)** and automatically sets `P3 = 0x7F` when **Advanced (`06 02 7F`)** is selected.
3. **MC8 Pro `M_SYSEX` > 3 slots verified intact**: live hardware captures confirmed MC8 Pro v3.14.0 emits 4-slot (60B) and 6-slot (100B) `M_SYSEX` frames byte-for-byte intact with zero truncation.
4. **Single-session preset + expression push**: `midi_mcp.rbst` (`mc8_push_macro`) and `macrocosm.rbst` (`push_macro`) now send `00 1B → preset_06_11 → [exp_06_11] → 00 1C` in **one** session so BLE pushes with `EXP SLOT > 0` never collide.
5. **Macrocosm ML10X routing UI, recall & pre-push validation**:
   - Optional per-pedal ML10X loop wiring (`A`–`E` stereo or `A+`–`E-` mono in `MAIN MENU`) powers an interactive Signal Chain builder (`FROM PEDALS`, `PARALLEL SPLIT`, reorder `<`/`>`, Simple `:bypass`) in `MacroDialog` while keeping the raw `EDGES` input editable for custom Advanced graphs.
   - Per-macro `ML10X PC` (`user_macros` key `67`, `0..127` on `@ml10x_channel`) sends a 1-slot PC on `recall_macro` and on MC8 Pro push (ordered *before* any embedded `06 02 7F` Advanced write so the target ML10X slot is selected first).
   - `recall_macro` also sends live RAM-only `06 00 00` Simple routing when enabled (never silently issuing `06 02 7F` flash writes on live recall), and `MacroDialog` / `push_macro` enforce the MC8 Pro 32-slot budget and edge syntax up front.

### 3.6 Live `0x70` External API Verification (2026-11-30)

Verified systematically over `Morningstar Proxy` → `MC8 PRO ... Bluetooth` (firmware `3.14.0.100`, zero flash writes; RAM overrides immediately restored):

- **Inbound header**: every `0x70` reply carries `byte[5] = 0x04` and `bytes[14..16] = total_len` (`00 12` ack, `00 1B` info, `00 2A` toggle states, `00 32` 32-char name), not `00` / `00 00`.
- **`op2 = 32h` (Controller Info, `seq 49`)**: `op4 = 0x00` (official doc says `0x09`); payload `08 03 0E 00 64 20 20 20 20` = MC8 PRO, FW `3.14.0.100`, 32 msgs/preset, 32-char Short/Long/Bank names.
- **`op2 = 30h` (Bank Name, `seq 50, 95`)**: returns `op2 = 30` (confirming official doc's `21` is a typo).
- **`op2 = 31h` (Toggle States, `seq 54`)**: `op4 = 0x18` (24 presets, A..X).
- **`op2 = 05h` (Other Data, `seq 60..61, 70..71, 85, 96`)**: accepts **4B** (legacy) or **13B** (PRO with **`7F = IGNORE`**, confirming official doc's `F7` is an illegal MIDI EOX bug); 14B returns `03 WRONG PAYLOAD SIZE`.
- **`op2 = 04h` (Preset Message, `seq 62..64, 72..76, 83..84, 101..102, 107..108`)**: PRO slots `0x00..0x1F` (32 slots) all return `00 SUCCESS`; validates exact payload lengths (PC = 4B, CC = 5B, NOTHING = 0B; wrong len → `03`); out-of-range `msg_num = 0x20` silently returns `00`.
- **Error codes & fire-and-forget**: `WRONG CHECKSUM (0x02)` **IS returned** (`seq 48→55`, contradicting official doc's CheckSum prose); `WRONG MODEL ID (0x01)` is silently ignored (`seq 47`); `op2 = 00h` (Bank Up/Down/Toggle Page, 3-page cycle) and `op2 = 11h` (LCD Display) emit no ack frame.

### 3.7 Next-Session Hardware Walkthrough Checklist

1. **GPUI Loop Wiring & Visual Chain**: open `MAIN MENU` → connect `MC8 PRO` (or `Morningstar Proxy`) → assign MIDI pedals & custom non-MIDI distortion loops to ML10X loops (`A`–`E` stereo / `A TIP`–`E RING` mono; 10 TRS-to-dual-TS splitters across 5 Send + 5 Return jacks) → `EDIT MACRO` → click `FROM PEDALS`, reorder `<`/`>`, verify live `MC8 SLOTS: N / 32` counter.
   - *Board & UX note*: NUX pedal is on order. After testing on the wired board, revisit `EDIT MACRO → ML10X` routing UX — current routing flow feels unintuitive and should be streamlined.
2. **Live `recall_macro` Test**: set `ML10X PC` (e.g. `1`) on a macro and click it in Macrocosm to verify PC on ch 16 switches ML10X over 5-pin DIN / BLE Thru (and Simple `06 00 00` RAM update when ML10X is on USB).
3. **Single-Session `PUSH` (`mc8_push_macro`)**: configure a macro with Meris SysEx + `EXP SLOT > 0` + embedded Simple `06 00 00` (or `ML10X PC` + Advanced `06 02 7F` parallel split) and click `PUSH <bank><letter>` to verify single-session `00 1B → preset → exp → 00 1C` write acks over BLE and live execution over MC8 Pro USB-C Host → ML10X USB-C.
4. **Submit Doc Update**: share `docs/morningstar-external-sysex-updated.md` with Morningstar Engineering (or copy corrections into feedback on `help.morningstar.io`).
