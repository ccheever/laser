# LLP 0043, Keeping K simple at application scale — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-15
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Exact3.ANQppM/panel/hostlink415.txt, SHA-256 dc86b4ace2f6a621b450d105dc0a684993033c217e0d75ecc811f3e5eed0e9da

### Ranked approaches

1. **Reuse owner graph checking.** Allow leading sibling imports in `lower_host`. Lower once, retain the source map, and inject `$host` only into root elaboration. Thread `target.width()` through every graph elaboration. Reuse the public-record-only closure check and emit the checked root through existing `HostUnit` validation. Preserve nominal origins, binding identity, ownership and effects. No new syntax or record transport.
2. **Allow mixed providers selectively.** Check the entire provider normally, expose only imported records and emit no sibling code. Test the pair cursor before accepting this additional complexity.
3. **Link executable helpers.** Defer until a workload needs actual calls. Distinguish sibling calls from host effects and propagate reachability across modules before checking `no_gc` and fuel.
4. **Manual joining.** Retain as the fallback and experimental control.

### Independent comparisons

First compare identical scalar-entry paragraph bodies with local versus sibling records. Compare generated instructions independently of binding hashes. Measure compilation time and peak memory separately.

Then compare request/reply and synchronous drivers in both K and optimized Rust with identical setup, provider, boundary crossings and observable traces. Measure shipping Rust separately. Its synchronous retry loop already avoids the adapter’s round trips. K could win by scalarizing local cursor state, eliminating redundant copies and hoisting invariant checks while preserving poll order and refusal behavior.

### Keep or withdraw

Test both widths, missing/private/unused imports, cycles, executable grandchildren, shadowing, stale bindings after provider moves or same-size edits, and illegal host reachability. Withdraw on any missed rejection, trace divergence or weakened guarantee. Keep the experiment only for demonstrated composition benefits with bounded overhead. Require paired timing uncertainty and memory evidence before adoption.
