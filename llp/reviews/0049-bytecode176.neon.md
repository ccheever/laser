# LLP 0049.017.010.001, Byte inputs and register schedules — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bytecode176.txt, SHA-256 35844570f802569efff89a9bd9356da2abbf28d2544dc3d3573a91c445931bc3

**Verdict:** Sound experimental patch and proof; no soundness bugs or production authority leaks found.

**Production authority:** Clean. `ldrb` is restricted to `query entry` (`selectable: false`, `proved: false`), and `tests.rs` confirms `--proof-input --with-source` and offline selection reject byte-slice signatures. In Lean, `ArmBlock.next` returns `none` and `Replay.reads` returns `false` for `.loadByte`, so word-only proofs cannot step through byte reads.

**Permissions, byte reads, and shared memory:** Sound.
- `decode.rs` (`w & 0xffe0fc00 == 0x38606800`, `d,a,b < 18`) admits only unshifted `LDRB Wt,[Xn,Xm]`. `flow.rs` enforces `Root::Bytes` ↔ `m.bytes == 1`, blocks stores to read-only roots, and `upper()` rejects dirty index registers.
- `ByteAccess.lean` models `atByte` as a little-endian word projection with `p < 2^64`, zero-extending into `d`. `Ranges` separates writable `d` and the 8-byte `e.output` slot from both immutable views and each other; `Controls.lean` exercises out-of-bounds and aliasing counterexamples.

**Proof-to-linked identity:** Solid. `trial.py` checks all 9 schedules against the linked binary with `--require-linked-entries`, verifies a symbol-swap refusal, and proves `matchesPlan` in `Plans.lean` for the exact linked words.

**Actionable issues:**
1. **Measurement bias (`trial.py` / `compare.rs`):** Only `plans.o` symbols are alignment-randomized across the 4 relinks (`matched.o` and `portable/libk.a` are not independently jittered). Also, `apply()` compares `extern "C"` arms (`0..=11`) against inlined Rust arms (`12..=14`) without ABI/status overhead.
2. **Brittle proof assembly (`model.py`):** `Access.lean` is built by substring-slicing `entry/*.lean`; safe (Lean typechecks it) but fragile to upstream edits.

**Missing future work (not errors):** `permits` hardcodes base registers `0`/`4` (no copied-base tracking in Lean); `Plans.lean` proves `matchesPlan` without explicitly instantiating `LinkedWalk.decoder` per symbol.
