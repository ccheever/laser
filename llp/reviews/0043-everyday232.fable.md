# LLP 0043, Keeping K simple at application scale — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/everyday232.txt, SHA-256 e293423c8907fb912e867c439938299efbae720093ccd053ad82de27e94ee47b

No ratification. Packet only; nothing run.

| Draft | Ready | Blocker (I = implementation requirement, G = design gap) | Negative test |
|---|---|---|---|
| .000 | Yes | I: helper as a real object with the unit's target features; confirm `--start-lib` on each supported wasm-ld | Optimized helper calling `__multi3`, or a signature-mismatched shim, fails the build |
| .001 | Nearly | G: if Lean rebuilds exit facts, "unchanged Lean acceptance" cannot hold; candidate-limiting order unspecified | Variable changed only on a `continue` path: candidate refused |
| .002 | Yes | None. I: carry u64-max constants exactly | i32 source stays residual |
| .003 | Yes, narrow | G: only `let axis=i%2` fires; inline `2+i%2` stays rejected | Inline `grid[2+i%2]` at length three never certifies |
| .004 | Yes | I: `slice_parameter` lacks `I64`; confirm 8-byte alignment on both targets | Rust `&[u64]` argument and a paged method both refused |
| .005 | No | G: `pub record` versus "no published ABI"; identity key and staleness fingerprint undefined | Swap `x`/`y` under a warm cache: rebuild or reject |
| .014 | After pinning | I: name the base; the two differ on value order. G: no model for tracking or invalidating `q.count` facts | `let q` then `q.buf[0]=1` rejected |

**Lazy archive.** Right shape: one link, no retry, nothing extracted for unaffected modules, and last position lets user objects and archives win. I believe `--start-lib` is recent in wasm-ld, so compare a one-member `.a`. Record which wasm-ld accompanies Apple Clang. wasm-ld treats signature mismatch as a warning; make it fatal. Self-recursion fails at run time, so gate on disassembly per toolchain. Cache the helper by compiler and flags.

**Proof soundness.** .002 and .003 add no trust if Lean proves them from evaluation semantics; .003 is one `strideHyps` case, and `src≠dst` is unnecessary there. .001 is sound only if candidates are ordinary cut invariants under the unchanged checker; say so, and separate a candidate the proposer drops from an invariant Lean rejects.

**Rust comparisons, value order, interoperability.**
- Rust assignment evaluates the right side before the index; K evaluates the index first. Hoist effectful operands into `let`s in controls.
- On wasm32, Rust's `u128` product uses its own `__multi3`; only the small-digit oracle is independent. The original program never exercises the high-limb cross terms; the general-product controls are mandatory.
- Rust `%` checks codegen, not the Lean rule.
- The borrow checker covers Rust callers, not the generated glue.
- "Upper bound ≤ 1" demands superiority; identical programs fail it. Pre-register a non-inferiority margin.

**Faster K, same guarantees.**
- .001 continuity removes the second loop's checks.
- Whole-root exclusivity proves, not infers, that private read records can pass by reference and exclusive edit loans can carry `noalias`.
- Merge adjacent checks where no effect intervenes.
- Use Wasm wide-arithmetic multiplication where enabled.

**Stopping.** .000, .002 and .003 are crisp. Bind .001's "material slowdown" to the 5% verifier threshold. .005's "next consumer" is unnamed, and .014 has no withdrawal condition at all.
