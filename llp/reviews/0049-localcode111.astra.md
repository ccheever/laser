# LLP 0049.004, Place ordinary K locals — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/localcode111.txt, SHA-256 37eef062bac45499af85af7edd283e53e375c7a218d624e09f53062f8477aa4d

**No blocker found for retaining the opt-in, test-only projection.** This conclusion is limited to the supplied packet and reported results.

### Findings

- **Medium — Source identity.** `Project::new` converts distinct `LocalId`s into textual handles derived from source names. `choices` rejects ambiguous requested names, but unrequested shadowed locals still reach listing generation. Verify that parsing rejects duplicate placements, including when neither shadowed declaration is pinned. Prefer rejecting ambiguity before emission.
- **Medium — Parameter modes.** `Project::new` describes extra parameters as input scalars but checks their type without explicitly checking their mode. `value_input` represents every nonslice parameter as `.scalar`. Confirm downstream rejection of non-input scalar modes or enforce it locally.
- **Low — Hard demands.** `dedicated` establishes tagged register exclusivity and the existence of reads and writes. It cannot independently establish that every source producer reaches its intended consumer. The numeric expectations substantially strengthen this evidence for both examples.
- **Low — CLI coverage.** Add regression cases for missing `--exact-body` or `--caller`, malformed selectors, incompatible listing flags, and unchanged file-based queries and replay.

### Correctness assessment

The nested-expression allocator preserves live sibling operands, and helper actuals resolve in the caller’s environment before destination writes. I found no operand-clobbering error. The seeded countdown handles zero, short, exact-prefix and longer inputs correctly. Surviving iterations advance once, and early exits preserve preceding writes.

The six linked proofs and exhaustive register-pair tests support different claims. The latter do not establish all-input correctness for every placement. Quotation and digest agreement also leave the checked-IR translation within the trusted boundary.

### Rust comparison

The integration oracle’s two scans and quadratic cross-check provide useful independent correctness evidence. Compiling it with `-O` establishes no competitive performance baseline. Equivalent optimized Rust needs a fused single-pass recurrence, plus a separate shipping-Rust comparison where applicable.

K could eliminate the integration return’s zero materialization and addition using the already decoded register-copy instruction, then explore result coalescing and dependency-aware unrolling. Preserve exact access bounds, early-exit behavior and ownership guarantees. Require paired measurements, uncertainty and memory costs before claiming parity or superiority.

Keep production selection disabled. No ratification.
