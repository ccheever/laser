# LLP 0049.019.007, Linked callers — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/callcode171.txt, SHA-256 4593c7a3dbac5f953a1fd124189986a8673e288ce8dc3823a3a2f0be10989486

**Linked inspector & symbolic emission (`link.rs`, `caller.rs`, `caller.lean`)**
- Instruction encodings, alignment, entry disjointness, and exact entry-point `b`/`bl` relocations (including negative 26-bit offsets and implicit `word < 2^32` via `word / 2^26`) are sound.
- **Unchecked frame discipline**: Neither `Caller::parse` nor `Caller.checked` enforces that `push`/`pop` are paired with matching sizes, that `x29`/`x30` are saved before `bl` and restored before tail `b`, or that `spill` offsets lie within the allocated frame. A caller that corrupts `sp` or `lr` still passes `callerWords`.
- **Clobber omission**: `link.rs` does not account for `x30` being clobbered by `bl` (nor `x29`/`sp` writes), implicitly assuming valid frame save/restore.
- **Darwin-only assumption**: `caller.rs` hardcodes the `_` symbol prefix and Darwin Mach-O lookup (`expected one Darwin Arm64 caller`), narrowing the RFC’s AAPCS64 framing.

**Mask soundness (`Inputs.lean`, `Replay.lean`)**
- `Same`, `Same.action`, `Same.follow`, and `Inputs.execute` are kernel-checked and sound; splitting `r` and `w` masks properly leaves upper 32-bit halves of narrow inputs arbitrary.
- **Completeness friction (not unsound)**: `needs` conservatively demands 64-bit `m.r` for 32-bit operations (`copy`, `clz`, `adds32`, `subs32`, `and32`, `shr`, `store`, `pairStoreW`, `storePost`), and `csinc` reading `wzr` (reg 31) will be rejected because `m.w 31` is never set.

**`Open.lean` & ABI/Rust claims**
- **Pinned output address**: `readyFor` hardcodes `s.r 6 = 10000` rather than quantifying over arbitrary valid aligned output slots.
- **ABI/Rust challenge**: With unverified caller frame balance, Darwin-only symbol resolution, and `Open.lean` restricted to 4 concrete fixtures at slot `10000`, the current evidence is much narrower than general ABI conformance or bounds-checked Rust.
