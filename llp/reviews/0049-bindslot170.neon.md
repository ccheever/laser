# LLP 0049.017.009, Composition across modules — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/bindslot170.txt, SHA-256 6fe0ae4cabdc5cd69d32c8bc14ae082ab14248eae554bfba7e63c3ec9c37c60a

**Recheck verified; no blocking bugs remain.**

1. **Tail-call output slot & mutations:** `edit_parent` now checks `f.locals.get(dst.0 as usize).is_none_or(|l| l.ty != U32)` before collapsing the tail call. `edit_parent_requires_an_actual_result_slot` tests both a missing slot (`u32::MAX`) and a wrong-type slot (`0`, a slice parameter), confirming both fail with `"wrong edit tail call or return"`.
2. **Changed open-hook refusal:** `mutations` (`ordinal`) swaps `(_hooks 1)` to `(_hooks 0)` while preserving `closed(control) == closed(changed)` and `Bind.lean`, and confirms `Shape.lean` rejects it on `Direct.open0`.
3. **Explicit copy & word demands:** `Copy.lean` pins `copy` independently of provider `Config`, passing `one`/`rebound` and rejecting `two` (`supplies copy`). `Pin.lean` pins `Direct.trial.words` to `one/image` via `decide +kernel`, passing `one` and rejecting `rebound` and `two`.
4. **Rust inlining & Clang LTO controls:** `copy.rs` gates `#[inline(never)]` behind `not(permit_inline)`, and `bench.py` (`variations`) adds both `--cfg permit_inline` (removing the artificial inlining handicap on Rust) and a secondary Clang `-O3 -flto` link of K’s C modules (explicitly excluded from physical demands).

**Readiness to land:** **Ready to land** as an opt-in proof-export trial once the rerunning test suite finishes green. The trust boundaries, negative controls, and scope limits (no linked-application proof, no general records/byte-views, no speed/adoption claims) are accurately enforced and documented.
