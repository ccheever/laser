# LLP 0046, Direct control in Laser K — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/fieldscode46.txt, SHA-256 2b6447b7e32b7c7f223cef43e3fb1eb46a133190eaf88d7b8a2951f82b666fc5

**Substantive Findings**

1. **Lean model (`FixedFields.lean`) silently initializes non-`x0` registers and omits `XZR`/`Z`:** `run` sets `fun i => if i == 0 then a else b`, and `step` neither treats `31` as `XZR` nor models the `Z` flag (`eq`/`ne`/`hi`/`ls`). A sample reading an uninitialized register or writing `x31` would diverge from hardware. *Remedy:* Model registers as `Option Word` with `31` read-as-zero/write-discarded, and track `(Z, C)` so all six `csel` conditions are representable.

2. **Domain oracle (`domain.py`) omits `fixed`/`--asm`, linked-word checks, and aliasing:** `domain.py` builds only `arm64 block` with `--check-asm` and skips `llvm-objdump` word verification. Despite LLP 0046.014 citing destination aliasing, neither `domain.py` (`adds`/`subs x15, x0, x1`; `csel x0, x2, x3`) nor `bits.lsrk` tests `adds`/`subs` overwriting a source or `csel` aliasing its `m` operand. *Remedy:* Add aliasing cases (`adds x0, x0, x1`, `csel x0, x1, x0, cc`), test `fixed` and `--asm`, and verify linked words.

3. **Negative oracle (`direct.rs`) conflates parse and validator failures:** `fixed_immediates_and_selects_are_typed_before_selection` only checks `!log.contains("expected_word")`; mutations like `"if b<a: return a\n  if sum<a:"` can fail parsing before reaching `has_total_exit`. *Remedy:* Assert the expected parser/validator diagnostic per mutation.

4. **Rust comparison (`main.rs`):** Handicapping Rust with `#[inline(never)] extern "C"`, indirect `black_box(job)` calls, and per-16B bounds/out-pointer overhead does not test shipping Rust (which inlines, hoists bounds checks, and auto-vectorizes). To beat shipping Rust with equal guarantees, K must inline verified register blocks into K loops with hoisted slice-bounds proofs and multi-chunk SIMD/decode schedules, removing the C-ABI bridge.
