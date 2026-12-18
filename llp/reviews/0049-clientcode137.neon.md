# LLP 0049.014.003, Composed edits — Google Neon

**Family:** Google Neon
**Provider/runtime:** OpenRouter google/gemini-4-neon
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/clientcode137.txt, SHA-256 338f9fb1320eb9385a7244286c29ad075b13c8280bfb9f5c9ac3ba7913b68897

### Concrete Gaps (Fix Before Relying on This)

1. **Missing IR checks in `clients.rs`:** `client_value_input` omits three checks that `edits.rs::profile` enforces: `f.validated.is_empty()`, `params.len() == f.params.len()` (`zip` silently truncates on mismatch), and `matches!(f.ret_ty, U32 | U64)` (`f.ret_ty == U64` silently emits `wide = false` for any non-`u64` return type).
2. **Unchecked entry-state wiring in Lean:** `EditClient.lean` defines `Client.params : List Mode` but no `Client.start` driven by it. `Construction.lean` (`start`) and `Consumer.lean` (`readAt`) hardcode local/view slots independently of `Table.profiles`, so swapping two parameters in `start` or `readAt` would go undetected by `profiles`.
3. **Fragile mutation attribution in `clients.py`:** `re.findall(r"^theorem (\w+)", before, re.M)[-1]` misattributes errors in `def`, `example`, or `#guard` blocks to the previous theorem. Also, `--controls` only mutates `tree` and does not check that `private_call` rejects mutated clients.

### Trust Boundaries (Explicit, Not Blockers)

- `construct` and `query` are proved only in the portable `K.Cmd` model; Arm64 machine agreement (`Direct.trial.agrees`) covers only `scan` at each `Service` call, while `test-region --caller construct` dynamically checks the private leaf link (not `query` or production codegen).
- K's loan/ownership checker, IR elaboration, quotation, word-heap ABI, and `EditOutcome`'s decoder/register exclusions stay in the TCB as documented.

### Simpler Approaches

- **Fix `K.actual` default:** Have out-of-range indices return `⟨0, 0⟩` instead of `s.views 0` (`order[i]?.getD 0`). This removes the artificial `zero : s.views 0 = d.src` field from `Core` and the dummy fallback in `inputs`.
- **Mode-driven `Client.start`:** Build initial `K.State` from `Client.params` in `EditClient.lean` to eliminate manual slot wiring and `Table.profiles`.
- **Tighten `Table.inspect`:** `inspect` requires `ABI d` (including `src` validity and `src`/`dst` separation) even though `query` never touches `src`. Require only `d.w < limit`, `d.h < limit`, and `Fits d.dst`.

### Rust Comparisons & Speed Opportunities

The RFC rightly avoids new speed claims, but the cited guard-elision opportunity is overstated: `extend` runs once per row (`h - 1` times), so eliding a few scalar checks per row is negligible next to memory bandwidth and NEON throughput. Closing gaps with tuned Rust requires fusion/tiling and production selection; until then, private test-link timings remain apples-to-oranges.
