# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/validated82.txt, SHA-256 e0e33101ef725459a9cf372bb9afba0243a8307e8748d0e607a7482311307349

**Verdict:** sound as a protocol check, but it does not reach the measured saving. Narrow the claim or add a cross-call carrier before implementing.

## Direction and cost
- **Wrong lifetime:** the 22–23% is on a *prepared* graph solved repeatedly. The trial binds facts to one function's parameter slots and rejects foreign sources, so every exported entry still scans.
- **Rust control:** a private `Prepared<'a>` newtype carries the fact across calls for free. "One versus repeated validation" then compares against Rust validating zero times per solve.
- **Size:** only geometry is in scope, about 3.4% integrated. K stays 1.5–3.4% behind matched and specialized Rust, and nothing here closes that.
- **Real second consumer:** `quick`. `affordable`/`pass_limit` and `solve` each re-derive geometry. Validate once there and make both private bodies obligated.

## Critical alternate paths
1. **Linkage:** `emit_fn_sig` gives a non-export function external linkage unless `static_internal` or a pointer width is set. `header_inline` copies it into every includer, and a comment cites Wasm export-all. Make non-internal emission of an obligated helper a hard error.
2. **Joined Beam:** `elaborate_joined_k` puts the Beam suffix in the same module, and `check_grouped` is bounded by `k_end`; non-K elaboration passes `None`. If the new check inherits that scope, Beam calls the helper unproven. Check every call site by callee identity, including aliases, script entries and function values.
3. **Pass order:** drops, field-read lowering, site ids and inlining run after the laws check. Prove they add or move no calls, or recheck final IR.
4. **Region harness:** `compare_inner` replays the helper alone, so a plain region sample is standalone entry. Admit obligated regions only through `caller_sample`, and have Pilot rerun the validator on each recorded call's origins.

## Making it useful, and beating Rust
Safe Rust cannot turn the newtype invariant into erased checks without `unsafe` and human review. K can, without an optimizer:

- **Closed postconditions:** let the validator declare a tiny fixed set (successor is a row offset in range, handler target in range), replayed by the checker against its loop.
- **One erasure site:** consume them only through a row accessor such as `g.row(a)` inside obligated functions. That gives four words with no guard and no inference elsewhere.
- **Handwritten regions:** the same postconditions become a stated precondition that Pilot enforces per recorded call.
- **Cross-call reuse:** add a K-constructed, generation-bound prepared handle. It is not foreign evidence, and it also covers locally built graphs, which parameter-only binding excludes.

Rust controls should be the private newtype in safe code and the same with `get_unchecked`, with admission charged on both sides.
