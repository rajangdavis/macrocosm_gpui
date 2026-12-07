# NUX Loop Core Stereo + ML10X Recursive & Parallel Routing

Wiring and preset guide for pairing one 2-in/2-out **NUX Loop Core Stereo** with a **Morningstar ML10X (v1.2.0)** in Advanced Mode — using the 10th mono loop (`e_ring`) plus the ML10X's unused stereo I/O (`output_ring` / `input_ring`) as an external 11th mono loop.

This single physical wiring supports:
1. **True recursive L↔R ping-pong looping** through any ML10X effects.
2. **Parallel independent chains** — **Drums + FX Set A** running simultaneously alongside **Guitar + FX Set B**.
3. **Optional live real-time feedback loops** (bypassing the ML10X's acyclic internal graph).

---

## 1. Physical Wiring

Use TRS-to-dual-TS splitter cables on ML10X **Input**, **Output**, and **Loop E** (and keep the ML10X in **Advanced Mode**):

```text
Guitar (mono) ─────────────────────────► ML10X Input Tip   (input_tip)
ML10X Loop E Ring Send  (e_ring) ──────► NUX In L
NUX Out L ─────────────────────────────► ML10X Loop E Ring Return (e_ring)

ML10X Output Ring       (output_ring) ─► NUX In R
NUX Out R ─────────────────────────────► ML10X Input Ring  (input_ring)

ML10X Output Tip        (output_tip) ──► Main Out (amp / end-of-chain stereo FX)
```

### Optional: Keeping Stereo Output with a 1-to-2 Splitter
If you want to keep stereo output from the ML10X, put a **buffered or transformer-isolated 1-in/2-out audio splitter** right after `NUX Out R`:

```text
ML10X Output Tip  (L) ─────────────────────────────────────► Amp / Stereo L
ML10X Output Ring (R) ─► NUX In R ─► NUX Out R ─► [Splitter]
                                                    ├─ Out 1 ─► Amp / Stereo R
                                                    └─ Out 2 ─► ML10X Input Ring
```

- In normal stereo presets, leave `input_ring` disconnected inside the ML10X.
- **Do not** use a passive Y-splitter backwards to combine Guitar + `NUX Out R` into `input_tip` — let the ML10X sum `input_tip` and `input_ring` actively instead.
- If the NUX adds ~1–2 ms DSP latency on R relative to L during normal stereo play, prefer splitting to stereo *after* `output_tip` instead.

---

## 2. Recursive L↔R Ping-Pong Looping

Treat **NUX Channel L** (`e_ring`) as Looper 1 and **NUX Channel R** (`output_ring` → `input_ring`) as Looper 2.

Set the NUX **`AUDIO PATH`** to **`STEREO IN/OUT`** and turn the built-in **drums OFF**.

> **ML10X v1.2.0 note:** Advanced routing (`06 02`) ignores RAM-only `P3=00` and requires `save: true` (`P3=7F`). Save these presets to ML10X slots (via `EDIT MACRO → ML10X` or `ml10x_route`) and switch between them live via **ML10X PC**.

### Preset 1 — Initial Record (Guitar → Track L)
- **Example Macrocosm edges** *(substituting your FX loops for `a_tip`)*:
  ```text
  input_tip>a_tip,a_tip>e_ring,e_ring>output_tip
  ```
- Leave `output_ring` and `input_ring` disconnected.
- Tap **Record** on the NUX, play a phrase, tap **Play**.
- *Result:* Track L holds Generation 1; Track R holds silence of the same loop length.

### Preset 2 — Bounce `L → FX → R`
- **Example Macrocosm edges:**
  ```text
  e_ring>a_tip,a_tip>output_ring,input_ring>output_tip
  ```
- **Feedback safety:** Keep `e_ring`'s input disconnected (`NUX In L` gets silence) and **never** route `input_ring` into FX or `output_ring`.
- **Live audition:** Because the NUX passes `In R` dry-through to `Out R`, you hear `(Track L → FX) + Track R` live through `output_tip` before committing.
- Tap **Overdub** for **1 loop cycle**, then tap **Play**.
- *Result:* Track R now holds `Track L → FX1`; Track L is unchanged.

### Preset 3 — Bounce `R → FX → L` (Recursion)
- **Example Macrocosm edges** *(swapping in a different FX loop `b_tip`)*:
  ```text
  input_ring>b_tip,b_tip>e_ring,e_ring>output_tip
  ```
- **Feedback safety:** Keep `output_ring` disconnected (`NUX In R` gets silence).
- Audition live, then tap **Overdub** for **1 loop cycle** and tap **Play**.
- *Result:* `Track R → FX2` prints back onto Track L. Alternate Presets 2 and 3 indefinitely.

### Optional Preset 4 — Live Real-Time Feedback Loop
Connecting `input_ring → FX → output_ring` (e.g., `input_ring>a_tip,a_tip>output_ring,a_tip>output_tip`) closes a true physical feedback loop outside the ML10X's DAG. Keep pedal mix/level below unity or use a delay/pitch/filter to control runaway oscillation.

### Practical Caveats (One Stereo Looper)
- **Accumulative overdubs:** L and R share one transport, so you cannot clear one side without clearing the other. Keep FX output slightly **below unity (~70–85%)** or shape with filters/reverb/pitch so stacked generations evolve cleanly instead of clipping.
- **Strictly 1 cycle per Overdub:** Leaving Overdub on for extra cycles won't howl (the loop is open), but will double-stack that pass onto the target track.
- **Verify L/R isolation first:** Send audio into `NUX In L` only (with all 4 jacks plugged in, drums OFF, `AUDIO PATH = STEREO IN/OUT`) and confirm zero bleed on `NUX Out R`.

---

## 3. Parallel Chains: Drums + FX Set A & Guitar + FX Set B

ML10X Advanced Mode supports true parallel paths summed actively to `output_tip`:

```text
Path 1 (Drums):  NUX Out R ──► input_ring ──► [FX Set A] ───────────────┐
                                                                        ├──► output_tip
Path 2 (Guitar): Guitar ─────► input_tip  ──► [FX Set B] ──► e_ring ────┘
                                                             (NUX L)
```

**Example Macrocosm edges** *(Drums through `b_tip`, Guitar through `a_tip` + Track L)*:
```text
input_ring>b_tip,b_tip>output_tip,input_tip>a_tip,a_tip>e_ring,e_ring>output_tip
```

- **FX Set A** and **FX Set B** must use **different ML10X loops** (a mono pedal can only live in one chain at a time; a true-stereo pedal with independent L/R channels can process Guitar on its Tip half and Drums on its Ring half simultaneously).

### Option A — Custom Drum Loops via USB WAV (`STEREO IN/OUT`)
The NUX's built-in drum patterns/kits are fixed in firmware and cannot be replaced, **but** you can import custom drum loops into any of the **99 memory slots** over USB:

1. Connect via USB → open the **`NUX LOOPER`** drive → **`NCL-2/WAVE/W001`–`W099`**.
2. Drop in a **44.1 kHz, 32-bit float, stereo WAV** (convert with **NuxFormatConverter** from `nuxaudio.com`).
3. **Hard-pan your drums 100% Right** (Left silent).

- Because `output_ring` (`NUX In R`) is disconnected in this preset, you can hit **Overdub** to loop Guitar + FX Set B onto Track L while your custom drums stay untouched on Track R and run live through FX Set A.
- Trade-off: WAV drum loops have a fixed tempo and set the slot's base loop length — **but** you keep full L↔R recursive ping-pong capability whenever you flip to a bounce preset.

### Option B — Built-In Drum Machine (`SPLIT IN/OUT`)
Set NUX **`AUDIO PATH`** to **`SPLIT IN/OUT`**:
- The NUX automatically routes **guitar/loops to `Out L`** (`e_ring`) and the **built-in drum machine to `Out R`** (`input_ring`), preserving live tap-tempo drums.
- The same parallel ML10X routing works immediately.
- Trade-off: you give up stereo L/R looping (and L↔R recursive bounces) while in `SPLIT IN/OUT`. *(If `NUX In R` isn't needed in this mode, `output_ring` is free again — e.g., route Guitar+FX to `output_tip` [guitar amp] and Drums+FX to `output_ring` [PA / full-range speaker].)*

---

## 4. NUX Loop Core Stereo MIDI CC Reference (MC8 Pro Automation)

All CCs are accepted across channels 1–16 (pair with ML10X PC flips on one MC8 Pro switch to automate recursive bounces):

| Function | MIDI CC | Value |
| --- | --- | --- |
| Track + / Track - (01–99) | CC 40 / CC 41 | `1` |
| Play / Stop | CC 42 | `0` |
| Loop Rec | CC 42 | `2` |
| Loop Dub (Overdub) | CC 42 | `3` |
| Loop Undo / Redo / Clear | CC 42 | `4` / `5` / `6` |
| Loop Level + / - | CC 43 / CC 44 | `0..127` |
| Drum Play / Stop | CC 45 | `0` |
| Tap Tempo | CC 45 | `1` |
| Drum Style + / - | CC 49 / CC 50 | `1` |
| Drum Level + / - | CC 51 / CC 52 | `0..127` |
