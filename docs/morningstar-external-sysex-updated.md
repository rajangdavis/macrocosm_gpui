# SysEx Documentation for External Applications (Proposed Update)

> **Source article:** [Morningstar Help Center — SysEx Documentation for External Applications](https://help.morningstar.io/en/article/sysex-documentation-for-external-applications-1n7gb7c) *(version updated 27/11/2026, marked "Work in progress")*
>
> **Hardware-verified against:**
> - **MC8 PRO** — firmware **v3.14.0** (also tested on v3.13.6; USB Port 1 & Bluetooth MIDI)
> - **ML10X rev B** — firmware **v1.2.0** (USB-C, MC8 Pro USB-C Host, and 5-pin DIN)

---

## Summary of Corrections & Additions vs. the 27/11/2026 Article

Every correction below was **live-captured on real MC8 PRO v3.14.0.100 & ML10X rev B v1.2.0 hardware**:

1. **Bug fix in `[op2: 05h] Other Data Preset` (`seq 60..61, 70..71, 85, 96`):**
   - The 9 PRO color bytes listed `F7 = IGNORE`. **`0xF7` is MIDI `EOX` (End of SysEx)** and prematurely terminates the SysEx frame! Verified live: MC8 PRO strictly accepts **4-byte** (non-PRO) or **13-byte** (PRO using **`7F = IGNORE`**) payloads (`70 7F 00 SUCCESS`), and rejects other lengths (e.g. 14B → `70 7F 03 WRONG PAYLOAD SIZE`).
   - Fixed copy-pasted header comments on `Opcode 4` and `Opcode 5` (preset-level metadata does not take a Message Number / Message Type).
2. **Typo fix in `[op2: 30h] Get Current Bank Name` Return SysEx (`seq 42→50, 82→95`):**
   - Live MC8 PRO returns `op2 = 30` (confirming the published `21` is a copy-paste typo).
3. **Inbound `0x70` header bytes & `[op2: 32h]` `op4` mismatch on PRO firmware (`seq 49..55`):**
   - All MC8 PRO v3.14.0 replies set **byte 5 = `0x04`** (not `0x00`) and populate **bytes 14..15 with total frame length** (e.g. `00 12` = 18B ack, `00 1B` = 27B info, `00 2A` = 42B toggle states, `00 32` = 50B 32-char name), not `00 00`.
   - `[op2: 32h] Get Controller Information` returns **`op4 = 0x00`** (not `0x09`), while still carrying the 9-byte payload (`len = 00 1B`).
4. **Return-code contradiction & fire-and-forget opcodes (`seq 47..48, 55, 65, 103..106`):**
   - **`0x02 WRONG CHECKSUM` IS returned** by MC8 PRO v3.14.0 (`F0 00 21 24 08 04 70 7F 02 00 00 00 00 <txn> 00 12 <cs> F7`), contradicting the CheckSum prose claiming invalid checksums are silently ignored.
   - **`0x01 WRONG MODEL ID` is NOT returned** on MC8 PRO v3.14.0 when a different Model ID (e.g. `0x04`) is sent — the frame is silently ignored (standard multi-device bus behavior).
   - **`0x03 WRONG PAYLOAD SIZE` IS returned** for wrong lengths on `01h`, `04h` (PC ≠ 4B, CC ≠ 5B), and `05h` (≠ 4B and ≠ 13B).
   - `op2 = 00h` (Bank Up / Bank Down / Toggle Page) and `op2 = 11h` (Display Message on LCD) are **fire-and-forget** and emit no `70 7F` ack.
5. **PRO 32-slot support & persistence caveats (`seq 62..63, 72..73, 75, 83, 102, 108`):**
   - `[op2: 04h] Update Preset Message` works across all **32 PRO slots (`0x00 - 0x1F`)**, not just `0x00 - 0x0F`, and `op5 = 0x00` (`NOTHING`) with a 0-byte payload returns `SUCCESS`. Out-of-bounds `msg_num >= 0x20` silently returns `00 SUCCESS` — callers must bounds-check.
   - Observed MC8 PRO v3.13.6–v3.14.0 persistence caveat: `op1 = 0x70 op2 = 01h` with `op4 = 7F` replies `SUCCESS (00)` but updates RAM only and reverts on power cycle; persistent whole-preset flash writes use the Editor Internal Protocol (`06 11`, §6).
6. **Expanded Glossary & New Hardware-Verified Protocol Sections:**
   - Added `PROBE = 0x00` and `ML10X = 0x07` to Device Model IDs; added `SYSEX = 0x06` and `ML10X = 0x27` to Message Types.
   - Added full **MC8 PRO v3.14.0 Editor Internal Protocol (`06 11` / `06 01`)** and **ML10X rev B v1.2.0 (`06 00` / `06 02` / `01 ...`)** specifications.

---

## 1. Overview & Saving vs. Temporary Override

It is possible to interact with Morningstar MIDI controllers and the ML10X via SysEx messages to update preset and bank parameters, retrieve controller state, push whole presets, or reconfigure ML10X audio routing.

There are two protocol layers:

1. **External Application API (`Op1 = 0x70`)** — lightweight single-parameter reads/writes for MIDI controllers (works over USB and Bluetooth).
   - Most write commands accept `0x7F` in their save-flag opcode to save to memory, or any other 7-bit value (typically `0x00`) for a temporary RAM override that reverts on bank change.
   - *Verified firmware caveat (MC8 PRO v3.13.6 / v3.14.0):* `0x70 op2=01h` with `op4=0x7F` replies `SUCCESS (00)` but only writes RAM and reverts after power cycle. Use the Editor Internal Protocol (`06 11`, §6) for guaranteed flash persistence on MC8 PRO.
2. **Editor Internal Protocol (`Op1 = 0x00 / 0x06`)** — full preset/expression flash writes (`06 11`, 1030 bytes) on PRO controllers and live/flash routing writes (`06 00` / `06 02`) on ML10X.

---

## 2. Shared Morningstar SysEx Framing

All Morningstar devices share the same 16-byte header and 7-bit XOR checksum:

```text
idx   field             value / notes
----  ----------------  --------------------------------------------------------
0     SOX               0xF0  -- SysEx Start
1..3  Manufacturer ID   0x00 0x21 0x24 (Morningstar Engineering)
4     Device Model ID   0x00=PROBE, 0x03=MC6, 0x04=MC8, 0x05=MC3, 0x06=MC6PRO,
                        0x07=ML10X, 0x08=MC8PRO, 0x09=MC4PRO
5     Version / Dir     0x00 outbound (host -> device); 0x04 inbound on MC8 PRO
6     Opcode 1 (P1)     0x70 = External API; 0x00 / 0x01 / 0x06 = Internal / ML10X
7     Opcode 2 (P2)     Function / sub-opcode
8..12 Opcode 3..7       Parameters (each masked to 7 bits: 0x00..0x7F)
13    Opcode 8 / Txn ID Transaction ID in 0x70 API (echoed in reply; 0x00 if unused)
14    LEN_MSB / Ignore  0x00 outbound; inbound = ((total_len >> 7) & 0x3F) | (flag << 6)
15    LEN_LSB / Ignore  0x00 outbound; inbound = total_len & 0x7F
16..  Payload           External API: raw payload bytes (pointer index 16, 1-based 17)
                        Internal protocol: typed segments 0x7F <seg_id> <len> <data...>
N-2   CheckSum          XOR of bytes[0..N-2] (including 0xF0), masked & 0x7F
N-1   EOX               0xF7  -- SysEx End
```

### CheckSum

XOR every byte from `0xF0` (index `0`) through the last payload byte (index `len - 3`), then mask with `0x7F`:

```cpp
uint8_t calculateChecksum(uint16_t len, const uint8_t *ptr) {
    uint8_t cSum = ptr[0];
    for (uint16_t i = 1; i < len - 2; i++) {
        cSum ^= ptr[i];
    }
    return cSum & 0x7F;
}
```

### Transaction ID (`0x70` API)

Byte 13 (`Opcode 8`) carries a 7-bit Transaction ID (`0x00..0x7F`). When the controller sends a reply or error frame, it echoes the same Transaction ID so the caller can match responses to requests. Leave as `0x00` if unused.

---

## 3. External API (`Op1 = 0x70`) Return Codes *(Hardware-Verified)*

```text
F0 00 21 24 <model> <ver> 70 7F <ack_code> 00 00 00 00 <txn_id> <len_hi> <len_lo> <cs> F7
```

*(On MC8 PRO v3.14.0, `<ver> = 0x04` and `<len_hi> <len_lo> = 0x00 0x12` = 18 bytes.)*

| Ack Code | Meaning | Observed on MC8 PRO v3.14.0 |
| --- | --- | --- |
| `0x00` | `SUCCESS` | Returned by `01h`, `02h`, `03h`, `04h`, `05h`, `10h` (not `00h` or `11h`) |
| `0x01` | `WRONG MODEL ID` | Silently ignored on MC8 PRO when another Model ID (e.g. `0x04`) is sent |
| `0x02` | `WRONG CHECKSUM` | **Returned** with echoed `<txn_id>` (not silently ignored!) |
| `0x03` | `WRONG PAYLOAD SIZE` | Returned on `01h` (≠ 32B), `04h` (PC ≠ 4B, CC ≠ 5B), `05h` (≠ 4B and ≠ 13B) |

---

## 4. External API (`Op1 = 0x70`) Functions

### `[op2: 00h]` Controller Functions

*(Fire-and-forget: emits no `70 7F` return frame. Note: MC8 PRO cycles across **3 pages**: A–H → I–P → Q–X → A–H.)*

| `op3` | Function | Frame |
| --- | --- | --- |
| `0x00` | Controller Bank Up | `F0 00 21 24 <id> 00 70 00 00 00 00 00 00 00 00 00 <cs> F7` |
| `0x01` | Controller Bank Down | `F0 00 21 24 <id> 00 70 00 01 00 00 00 00 00 00 00 <cs> F7` |
| `0x02` | Controller Toggle Page | `F0 00 21 24 <id> 00 70 00 02 00 00 00 00 00 00 00 <cs> F7` |

### `[op2: 01h / 02h / 03h]` Update Preset Short / Toggle / Long Name

Payload length **must** match the model's exact name length limit (§8.5), right-padded with ASCII spaces (`0x20`).

```text
F0 00 21 24 <id> 00  70 <op2> <preset> <save> 00 00 00 <txn>  00 00  <ascii_name...>  <cs> F7
```

- `op2`: `0x01` = Short Name, `0x02` = Toggle Name, `0x03` = Long Name
- `preset` (`op3`): 0-based preset index (`A = 0x00, B = 0x01, ...`; MC8 PRO `0x00..0x17` for A..X)
- `save` (`op4`): `0x7F` = Save to memory *(see MC8 PRO persistence caveat in §1)*; `0x00` = RAM override

### `[op2: 04h]` Update Preset Message

```text
F0 00 21 24 <id> 00  70 04 <preset> <msg_num> <msg_type> <save> 00 <txn>  00 00  <payload...>  <cs> F7
```

- `preset` (`op3`): `A = 0x00, B = 0x01, ...`
- `msg_num` (`op4`): `0x00..0x0F` (0–15) on MKII/MC3/MC6/MC8; **`0x00..0x1F` (0–31) on MC4/MC6/MC8 PRO**
- `msg_type` (`op5`): Message Type ID (§8.3)
- `save` (`op6`): `0x7F` = Save, `0x00` = Override

#### Payload by `op5` *(Length-Validated on MC8 PRO v3.14.0)*
- **`[op5: 00h]` Nothing (clear slot):** 0 bytes (empty payload)
- **`[op5: 01h]` Program Change (4 bytes):** `<action_type> <toggle_type> <pc_num> <midi_channel>`
- **`[op5: 02h]` Control Change (5 bytes):** `<action_type> <toggle_type> <cc_num> <cc_value> <midi_channel>`

*(Note: Out-of-range `msg_num >= 0x20` silently returns `00 SUCCESS` without an error code; callers must bounds-check `0x00..0x1F`.)*

*(Note: For raw SysEx messages (`0x06`), Expression Presets, or ML10X messages (`0x27`) on PRO controllers, use the `06 11` whole-preset write in §6.)*

### `[op2: 05h]` Update Preset Other Data *(Corrected)*

```text
F0 00 21 24 <id> 00  70 05 <preset> 00 00 <save> 00 <txn>  00 00  <payload...>  <cs> F7
```

Payload bytes:
```text
pp[0]  Preset Toggle              7F = ON, 00 = OFF, other (7-bit) = IGNORE
pp[1]  Preset Blink               7F = ON, 00 = OFF, other (7-bit) = IGNORE
pp[2]  Preset Message Scroll      7F = ON, 00 = OFF, other (7-bit) = IGNORE
pp[3]  Global Toggle Group        00 = Independent, 01..10 = Groups 1..16, other = IGNORE

[PRO models only — omit on non-PRO controllers]
pp[4]  Pos 1 LED Color            0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[5]  Pos 2 LED Color            0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[6]  Shift LED Color            0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[7]  Pos 1 Text Color           0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[8]  Pos 2 Text Color           0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[9]  Shift Text Color           0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[10] Pos 1 Background Color     0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[11] Pos 2 Background Color     0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
pp[12] Shift Background Color     0x00..0x7E = Color Chart (§8.6), 7F = IGNORE  (corrected from F7!)
```

> **Important correction:** Never place `0xF7` inside a SysEx payload — `0xF7` is MIDI `EOX` and truncates the message. All SysEx data bytes must be 7-bit (`0x00..0x7F`). Note also that Solid `LIGHT GRAY` is `0x2D` (45) and Dim `LIGHT GRAY` is `0x7F` (127) in the color table, so avoid `0x7F` if setting an explicit color via `op2: 05h`.

### `[op2: 10h]` Update Current Bank Name

```text
F0 00 21 24 <id> 00  70 10 00 <save> 00 00 00 <txn>  00 00  <ascii_bank_name...>  <cs> F7
```

### `[op2: 11h]` Display Message on LCD

Displays up to 20 ASCII characters on the controller LCD. `op4` sets duration in increments of 100 ms (e.g. `0x0A` = 1000 ms).

```text
F0 00 21 24 <id> 00  70 11 00 <duration_100ms> 00 00 00 00  00 00  <ascii_msg_max_20...>  <cs> F7
```

### `[op2: 21h / 22h / 23h]` Get Preset Short / Toggle / Long Name

- **Request:** `F0 00 21 24 <id> 00  70 <op2> <preset> 00 00 00 00 <txn>  00 00  <cs> F7`
- **Return:** `F0 00 21 24 <id> 00  70 <op2> <preset> <len> 00 00 00 <txn>  00 00  <ascii_name...>  <cs> F7`

### `[op2: 30h]` Get Current Bank Name *(Corrected)*

- **Request:** `F0 00 21 24 <id> 00  70 30 00 00 00 00 00 <txn>  00 00  <cs> F7`
- **Return:** `F0 00 21 24 <id> 00  70 30 00 <len> 00 00 00 <txn>  00 00  <ascii_bank_name...>  <cs> F7` *(corrected `op2` from `21` → `30`)*

### `[op2: 31h]` Get Toggle State of All Presets in Current Bank

- **Request:** `F0 00 21 24 <id> 00  70 31 00 00 00 00 00 <txn>  00 00  <cs> F7`
- **Return:** `F0 00 21 24 <id> 00  70 31 00 <preset_count> 00 00 00 <txn>  00 00  <state[0..N]>  <cs> F7`
  - Each payload byte is `0x00` (not toggled) or `0x7F` (toggled), indexed `0 = Preset A, 1 = Preset B, ...`.

### `[op2: 32h]` Get Controller Information *(Hardware-Verified)*

- **Request:** `F0 00 21 24 <id> 00  70 32 00 00 00 00 00 <txn>  00 00  <cs> F7`
- **Return (MC8 PRO v3.14.0):** `F0 00 21 24 08 04  70 32 00 00 00 00 00 <txn>  00 1B  <9 payload bytes>  <cs> F7`
  - *Note:* MC8 PRO v3.14.0 returns `op4 = 0x00` (not `0x09` as shown in the official article); payload length is always 9 bytes (`total_len = 0x001B = 27`).
  - Live capture (`seq 49`): `08 03 0E 00 64 20 20 20 20` → Model `0x08` (MC8 PRO), FW `3.14.0.100`, `32` messages/preset, `32`-char Short/Long/Bank name limits.
  - Payload fields: `[Model ID, FW1, FW2, FW3, FW4, Total Messages/Preset, Preset Name Size, Preset Long Name Size, Bank Name Size]`

---

## 5. Transport & Hardware Notes (Verified on MC8 PRO v3.14.0 & ML10X v1.2.0)

| Path / Interface | Channel Messages (PC / CC) | 16B ML10X Msg Type (`01 ...`) | Editor SysEx (`06 00` / `06 02` / `06 11`) |
| --- | --- | --- | --- |
| **Host USB → MC8 PRO Port 1** | Yes | Yes | Yes (~0.2 s per `06 11` session) |
| **Host BLE → MC8 PRO Bluetooth** | Yes | Yes | Yes (~6.5 s per `06 11` session; open fresh handle + ~300 ms pacing) |
| **Host BLE → MC8 PRO → 5-pin DIN Thru** | Yes | **No** (SysEx not forwarded over BLE→DIN Thru) | **No** |
| **MC8 PRO 5-pin DIN → ML10X DIN IN (9V DC)** | Yes | **Yes** | **No** (ML10X ignores `00 12`, `06 00`, `06 02` on DIN) |
| **MC8 PRO USB-C Host → ML10X USB-C (9V DC)** | Yes | **Yes** | **Yes** (no `00 18` handshake required) |
| **MC8 PRO 1/4" Omniports** | Yes | **No** (Omniports do not emit SysEx) | **No** |

- **ML10X Power Requirement:** 9V–18V DC power is required for audio relay switching and 5-pin DIN MIDI IN. USB-C bus power alone disables switching and DIN MIDI.
- **ML10X 5-pin DIN is unidirectional** (MIDI IN + MIDI THRU, no MIDI OUT), so bidirectional editor reads require USB-C.

---

## 6. MC8 PRO Editor Internal Protocol (v3.14.0, Model `0x08`)

For persistent whole-preset writes (including 32 message slots, multi-slot raw SysEx up to 128 body bytes, Expression Presets, and ML10X messages), wrap one or more `06 11` frames in an editor session:

### 6.1 Session Envelope

| Step | Dir | Frame (hex) | Notes |
| --- | --- | --- | --- |
| Enter Editor Mode | Host→Dev | `F0 00 21 24 00 00 00 1B 00 00 00 00 00 00 00 00 6E F7` | **Required** (`06 11` is ignored without `00 1B`) |
| Connected | Dev→Host | `F0 00 21 24 08 04 00 7D 01 00 00 00 00 00 00 12 17 F7` | Device enters editor mode (`ver = 0x04`) |
| Ack (editor) | Host→Dev | `F0 00 21 24 08 00 00 7F <rx_cs> 00 00 00 00 00 00 00 <cs> F7` | Optional echo of received frame checksum |
| Select Preset | Host→Dev | `F0 00 21 24 08 00 00 1D <preset> 00 00 00 00 00 00 00 <cs> F7` | `0..23` (A..X); replies `06 01` (1032B) |
| Select Exp | Host→Dev | `F0 00 21 24 08 00 00 1E <exp> 00 00 00 00 00 00 00 <cs> F7` | `0..3` (Exp 1..4); replies `06 01` (1032B) |
| Write Preset / Exp | Host→Dev | `06 11` (**1030 bytes**, see §6.2) | Persists Preset or Expression Preset to flash |
| Write Ack | Dev→Host | `F0 00 21 24 08 04 01 10 00 00 00 00 00 00 00 12 7A F7` | Write accepted & committed to flash |
| Exit Editor Mode | Host→Dev | `F0 00 21 24 08 00 00 1C 00 00 00 00 00 00 00 00 61 F7` | Return to live performance mode |
| Disconnected | Dev→Host | `F0 00 21 24 08 04 00 7D 00 00 00 00 00 00 00 12 16 F7` | Live mode active |

*(Tip: Over Bluetooth MIDI, combine preset `06 11` and optional expression `06 11` inside a single `00 1B → ... → 00 1C` session to avoid ~6.5 s reconnect stalls.)*

### 6.2 Whole-Preset & Expression Write Frame (`06 11`, 1030 bytes)

Body uses typed segments `7F <seg_id> <len> <data...>` (all data bytes 7-bit):

| Byte offset | Len | Content |
| --- | --- | --- |
| `0..16` | 16 | Header: `F0 00 21 24 08 00  06 11 <bank> <slot> <is_exp> 00 00 00  00 00` |
| `16..22` | 6 | `seg 00`: `7F 00 03  01 <slot> <is_exp>` |
| `22..854` | 832 | 32 × 26-byte message segments: `7F 01 17 <23-byte record>` (`idx = 0..31`) |
| `854..889` | 35 | `seg 02`: `7F 02 20` + 32-byte ASCII **Short Name** (space-padded) |
| `889..924` | 35 | `seg 03`: `7F 03 20` + 32-byte ASCII **Toggle Name** (space-padded) |
| `924..959` | 35 | `seg 04`: `7F 04 20` + 32-byte ASCII **Long Name** (space-padded) |
| `959..993` | **34** | `seg 05`: `7F 05 20` + **31 bytes** preset flags/colors *(write quirk below!)* |
| `993..1028` | 35 | `seg 06`: `7F 06 20` + 32-byte ASCII **Shift Name** (space-padded) |
| `1028..1030` | 2 | `<checksum> F7` |

- `bank`: `0..127` (Bank 1..128)
- `slot`: `0..23` (A..X) when `is_exp = 0x00`; `0..3` (Exp 1..4) when `is_exp = 0x01`
- **Critical `seg 05` write quirk:** On **write (`06 11`, 1030B)**, `seg 05` declares length `0x20` (32) followed by **31 data bytes** (`962..992`), with `seg 06` starting immediately at byte `993`. On **read (`06 01`, 1032B)**, `seg 00` is 4 bytes (`00 <slot> <is_exp> 00`) and `seg 05` has all 32 bytes.

### 6.3 Message Slot Layout (`seg 01`, 23 bytes)

```text
data[0]     msg_idx     0x00..0x1F (0..31)
data[1]     msg_type    0x00=EMPTY, 0x01=PC/ExpCC, 0x02=CC, 0x06=SYSEX, 0x27=ML10X
data[2..4]  d1, d2, d3  first 3 parameter bytes
data[5]     d4 / ch     MIDI channel (1..16) or parameter 4
data[6]     action      Action ID (§8.2; 0x01=Press, 0x00 for Expression CC)
data[7]     toggle_pos  Toggle position (§8.4; 0x02=Pos Both)
data[8..22] ext[0..15]  15 extended bytes (PRO series)
```

- **Empty slot:** `[idx, 0x00, 0x00, 0x00, 0x00, 0x01, 0x00, 0x02, 0x00×15]`
- **Expression CC slot (`is_exp = 0x01`, `msg_type = 0x01`):**
  `[idx, 0x01, cc_num, min_val, max_val, channel, 0x00, toggle_pos, 0x00×15]`
- **Built-in ML10X slot (`msg_type = 0x27`):**
  `[idx, 0x27, mask_lo, mask_hi, device_id, ml10x_op, action, toggle_pos, 0x00×15]`

### 6.4 Multi-Slot Raw SysEx Encoder (`msg_type = 0x06`)

MC8 PRO stores raw SysEx messages of **1..128 body bytes** (excluding `F0` and `F7`) across consecutive slots (verified intact up to 6 slots / 100B on v3.14.0):

1. Strip leading `0xF0` and trailing `0xF7` → `body` (each byte `& 0x7F`).
2. Prepend length byte: `stream = [body.len() as u8, ...body]`.
3. Split `stream` into **18-byte chunks** (zero-pad final chunk to 18 bytes).
4. For chunk `k` at slot `start + k`:
   - `data[0] = start + k`, `data[1] = 0x06`, `data[2..5] = chunk[0..3]`, `data[5] = 0x01`, `data[6] = action`, `data[7] = toggle_pos`, `data[8..23] = chunk[3..18]`.

Example (39-byte Meris Polymoon preset = 37 body bytes = `0x25`, spans 3 slots):
- Slot 0: `00 06  25 00 20  01 01 02  10 00 01 02 26 01 50 65 5D 00 00 00 05 3F 00`
- Slot 1: `01 06  04 00 3E  01 01 02  7F 00 00 00 4C 50 61 6F 4F 69 00 12 3F 00 08`
- Slot 2: `02 06  00 3E 00  01 01 02  00 00 00 00 00 00 00 00 00 00 00 00 00 00 00`

---

## 7. ML10X rev B SysEx Protocol (v1.2.0, Model `0x07`)

### 7.1 16-Byte Loop & Preset Control (`P1 = 0x01`) — Works on 5-pin DIN & USB-C

```text
F0 00 21 24 07 00 01 <mask_lo> <mask_hi> <device_id> 00 <ml10x_op> 00 00 <cs> F7
```

- `mask_lo` bits 0..6: A Tip, A Ring, B Tip, B Ring, C Tip, C Ring, D Tip
- `mask_hi` bits 0..2: D Ring, E Tip, E Ring; bits 3..6 (`0x78`): Input/Output Tip & Ring
- `device_id`: `0x00` = Omni, `0x01..0x10` = Device ID 1..16
- `ml10x_op`: `0x01` Set Loops, `0x02` Engage, `0x03` Bypass, `0x04` Toggle (Simple presets only); `0x06`/`0x07` Scroll Up/Down; `0x08` Select Bank & Preset (direct `mask_lo = bank 0..3`, `mask_hi = preset 0..127`, works on Simple & Advanced); `0x09..0x0C` Output Cut/Restore/Toggle

### 7.2 Navigation & Connector IDs (USB-C Editor Protocol)

- **Select Bank:** `P1=00 P2=16 (22) P3=<bank 0..3>`
- **Select Preset:** `P1=00 P2=12 (18) P3=<preset 0..127>`
- **Save Ack (from ML10X):** `F0 00 21 24 07 00 01 02 00 00 00 00 00 00 00 12 63 F7`
- **Connector IDs:** `0x00` Input Tip, `0x01` Input Ring, `0x02` Output Tip, `0x03` Output Ring, `0x04..0x08` A..E Tip, `0x09..0x0D` A..E Ring, `0x7F` unconnected.

### 7.3 Simple Routing (`06 00`) vs. Advanced Routing (`06 02`)

- **Simple Mode (`P1=06, P2=00, P3=0x00|0x7F`):**
  - **`P3 = 0x00`**: immediate **RAM-only live routing update** (zero flash wear, no `01 02` ack).
  - **`P3 = 0x7F`**: saves to the active preset slot in flash and replies `01 02`.
  - Segments: unconnected connectors `7F <id> 02 <id> 7F`; connected hops `7F <seg_id> 03 <from> <to> <bypass>` (`seg_id = 0x00` for inputs, else `from`; `bypass = 0|1`); `7F 10 01 7F` (O+ spillover); `7F 11 01 7F` (O- spillover); `7F 14 01 00`; `7F 20 <len> <name[1..12]>`.
- **Advanced Mode (`P1=06, P2=02, P3=0x7F`):**
  - **Firmware v1.2.0 requirement:** `P3 = 0x00` is **ignored**; **`P3 = 0x7F` is required** (updates and saves the active ML10X slot). Send a Program Change (or `00 12 <slot>`) first if you need to target a specific slot.
  - Segments: directed edges `7F <dst_id> 01 <src_id>` (supports splits/merges); `7F 10 01 7F`; `7F 11 01 7F`; `7F 12 01 00`; `7F 13 03 7F 7F 00` (loop bypass bitmap); `7F 20 <len> <name[1..12]>`.

---

## 8. Complete Glossary

### 8.1 Device Model IDs

```text
PROBE   0x00  (Session probe / enter editor mode)
MC6     0x03
MC8     0x04
MC3     0x05
MC6PRO  0x06
ML10X   0x07  (Added)
MC8PRO  0x08
MC4PRO  0x09
```

### 8.2 Action Types

```text
NOTHING                 0x00
PRESS                   0x01
RELEASE                 0x02
LONG PRESS              0x03
LONG PRESS RELEASE      0x04
DOUBLE TAP              0x05
DOUBLE TAP RELEASE      0x06
DOUBLE TAP LONG         0x07
DOUBLE TAP LONG RELEASE 0x08
RELEASE ALL             0x09
LONG PRESS SCROLL       0x0A
ON DISENGAGE            0x0B
ON FIRST ENGAGE         0x0C
```

### 8.3 Message Types

```text
NOTHING                 0x00
PC MESSAGE / EXP CC     0x01
CC MESSAGE              0x02
RAW SYSEX (MULTI-SLOT)  0x06  (Added — 06 11 internal protocol)
ML10X CONTROL           0x27  (Added — 39 decimal, emits 16B 01... SysEx)
```

### 8.4 Preset Message Toggle Positions

```text
POS 1                   0x00
POS 2                   0x01
POS BOTH                0x02
SHIFT                   0x03
```

### 8.5 Name Length Limits

| Controller | Short Name | Toggle Name | Long Name | Bank Name | Messages / Preset |
| --- | --- | --- | --- | --- | --- |
| **MC3** | 10 | 10 | 16 | 16 | 16 |
| **MC6 MKII** | 8 | 8 | 24 | 24 | 16 |
| **MC8** | 10 | 10 | 24 | 24 | 16 |
| **MC4 PRO** | 32 | 32 | 32 | 32 | 32 |
| **MC6 PRO** | 32 | 32 | 32 | 32 | 32 |
| **MC8 PRO** | 32 | 32 | 32 | 32 | 32 |
| **ML10X** | 12 (preset) | — | — | — | — |

### 8.6 PRO Series Color Chart

| Color | Solid | Dim | Color | Solid | Dim |
| --- | --- | --- | --- | --- | --- |
| INDIAN RED | 0 (`0x00`) | 119 (`0x77`) | PALE PURPLE | 26 (`0x1A`) | 75 (`0x4B`) |
| SALMON | 1 (`0x01`) | 120 (`0x78`) | GREEN | 27 (`0x1B`) | 63 (`0x3F`) |
| RED | 2 (`0x02`) | 71 (`0x47`) | FOREST GREEN | 28 (`0x1C`) | 105 (`0x69`) |
| FIRE BRICK | 3 (`0x03`) | 121 (`0x79`) | DARK GREEN | 29 (`0x1D`) | 76 (`0x4C`) |
| DARK RED | 4 (`0x04`) | 122 (`0x7A`) | PALE GREEN | 30 (`0x1E`) | 74 (`0x4A`) |
| LIGHT PINK | 5 (`0x05`) | 123 (`0x7B`) | OLIVE | 31 (`0x1F`) | 106 (`0x6A`) |
| HOT PINK | 6 (`0x06`) | 124 (`0x7C`) | DARK SEA GREEN | 32 (`0x20`) | 104 (`0x68`) |
| DARK PINK | 7 (`0x07`) | 73 (`0x49`) | TEAL | 33 (`0x21`) | 103 (`0x67`) |
| PALE VIOLET RED | 8 (`0x08`) | 125 (`0x7D`) | BLUE | 34 (`0x22`) | 64 (`0x40`) |
| LIGHT SALMON | 9 (`0x09`) | 115 (`0x73`) | AQUA | 35 (`0x23`) | 93 (`0x5D`) |
| TOMATO | 10 (`0x0A`) | 116 (`0x74`) | TURQUOISE | 36 (`0x24`) | 94 (`0x5E`) |
| ORANGE RED | 11 (`0x0B`) | 117 (`0x75`) | CADET BLUE | 37 (`0x25`) | 95 (`0x5F`) |
| DARK ORANGE | 12 (`0x0C`) | 118 (`0x76`) | STEEL BLUE | 38 (`0x26`) | 96 (`0x60`) |
| ORANGE | 13 (`0x0D`) | 70 (`0x46`) | LIGHT STEEL BLUE | 39 (`0x27`) | 97 (`0x61`) |
| GOLD | 14 (`0x0E`) | 111 (`0x6F`) | LIGHT BLUE | 40 (`0x28`) | 72 (`0x48`) |
| YELLOW | 15 (`0x0F`) | 66 (`0x42`) | CORNSILK | 41 (`0x29`) | 100 (`0x64`) |
| LIGHT YELLOW | 16 (`0x10`) | 114 (`0x72`) | TAN | 42 (`0x2A`) | 98 (`0x62`) |
| KHAKI | 17 (`0x11`) | 112 (`0x70`) | BROWN | 43 (`0x2B`) | 99 (`0x63`) |
| DARK KHAKI | 18 (`0x12`) | 113 (`0x71`) | MAROON | 44 (`0x2C`) | 101 (`0x65`) |
| LAVENDER | 19 (`0x13`) | 102 (`0x66`) | LIGHT GRAY | 45 (`0x2D`) | 127 (`0x7F`) |
| THISTLE | 20 (`0x14`) | 109 (`0x6D`) | GRAY | 46 (`0x2E`) | 68 (`0x44`) |
| PINK | 21 (`0x15`) | 67 (`0x43`) | SLATE GRAY | 47 (`0x2F`) | 126 (`0x7E`) |
| REBECCA PURPLE | 22 (`0x16`) | 110 (`0x6E`) | WHITE | 48 (`0x30`) | 69 (`0x45`) |
| BLUE VIOLET | 23 (`0x17`) | 108 (`0x6C`) | BLACK | 49 (`0x31`) | — |
| PURPLE | 24 (`0x18`) | 65 (`0x41`) | | | |
| INDIGO | 25 (`0x19`) | 107 (`0x6B`) | | | |
