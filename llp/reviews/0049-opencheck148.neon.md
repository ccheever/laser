# LLP 0049.017, Composing checked operations — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/opencheck148.txt, SHA-256 5806f795ba512cc838e4b5e5517ec0cab47f2962a2c90a6356426ef6cc47fa4f

**Verdict: No blockers** against the narrow option-result claim.

**Recheck of previous concerns**
1. **Independent provider wiring:** Resolved. `context.rs` abstracts each direct static call site into a distinct `Calls.siteN` field with a `by rfl` `binding` theorem audited by `replay()`. Both `open_calls.rs` and `replay.py` verify that swapping or merging `site0`/`site1` fails the independent `Score.lean.in` spec even when both sites bind to the same closed provider; `Bitmap.lean.in` likewise distinguishes inner-loop `site1`/`site2` calls.
2. **Pilot:** Resolved. `pilot.rs` independently executes `score` across 625 `(n, m)` combinations with `u32::MAX` inputs, checking contract traps on `n != m || n % 3 != 0` and exact wrapping `u64` results otherwise.
3. **Nested loops:** Resolved. `ForCounted` guards against index shadowing and range mutation (`iv`/`slice`), cleans `iv` from `scope` and `writes` after `loop_body`, and relies on `Body.next` plus post-order emission so inner `_turn` definitions precede outer ones without name collision.
4. **Graph scoping:** Resolved. `Live` scopes open namespaces under `Live.Open.M_<mod>.F_<fn>`, `opening` isolates open-call traversal from closed `used` sets and rejects unmodeled dependencies, and `shared_view32` emits `views32.lean` once when shared between reference and live roots.
5. **Old reference identities:** Resolved. `reference()` keeps `open_calls: false` and `shared_view32: false`, leaving `u64`-only reference scripts untouched; `caller_reference.rs` confirms frozen pins survive `--open-calls`.

**Soundness & scope checks**
- `VIEW32` (`List (BitVec 32)`), `SliceLoad` (`.map BitVec.toNat`), `Cast` (`BitVec.ofNat 64`), `WrapMul` on `Word`, and `ForCounted` (`0..<slice.len` with `< 2^32` entry domain guards) preserve the option-result model without weakening bounds or overflow checks.
- `--open-calls` is CLI-gated to `build --prove-asm --emit-caller`, rejects selected packet roots and call-free callers, and leaves emitted archives and portable masks byte-identical for the measured scalar RGB and paired bitmap builds.
- Scope remains properly bounded to the closed/open Lean option-result model (explicitly fuel-parameterized, non-general, and without machine claims for vectorized K).
