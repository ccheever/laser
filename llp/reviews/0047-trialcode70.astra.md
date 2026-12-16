# LLP 0047, Compiler alternatives — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/trialcode70.txt, SHA-256 fec9dca855e921ce52ecb5a74823f54d05616c9cf35251730ec10eea6ab8428f

1. **High — The optimized Rust comparison leaves avoidable work in Rust.** `trial` calls `g.valid()` and then traverses rows again to establish `forward`. K’s `skip` collects that fact during validation. Rust’s `passes::<1>` also expresses a four-word handler load and dynamic mask where narrow K reads one word and tests `reg < 64`. Fuse Rust’s validation and classification, specialize its narrow handler, and inspect generated instructions. Repeat both comparisons using the strongest checked Rust schedule. `live_equal` favors K by 3.8–4.8%, yet `live_schedule` favors Rust by 0.7–1.0%. The choice of control already reverses the conclusion.

2. **High — Memory results misidentify implementations.** `pairs::pair` always records the left side as `"Rust"` and the right as `"K"`. Consequently `live_copy` attributes Rust’s forced copy to K, `rows_joint` attributes baseline K to Rust, and `rows_vector` attributes C to K. Pass explicit implementation names through the harness and regenerate memory results. Label row measurements as incremental allocation because `rows()` constructs scratch before recording begins. The allocator also measures a conservative realloc peak.

3. **Medium — Exceptional-register tests miss high-word masking errors.** In `cases()`, the exceptional edge reads row 0, whose only populated word is word zero. Setting row 2’s high bit selects the wide implementation without supplying a high bit to that edge. An implementation ignoring masks for registers 64–255 could pass these fixtures. Populate the targeted word in row 0, retain neighboring bits, and assert the exact exceptional contribution at each prefix. Add a mutation that ignores high-register masks. Lean’s `project` accepts an already constructed mask, so it cannot establish register decoding.

4. **Medium — Partial private controls lose coverage of their remaining obligations.** `cases()` excludes `built` and `fresh` from both rejection loops. `built` still owes dirty-scratch rejection. `fresh` still owes malformed-graph rejection. Test each under its actual premises, including unchanged outputs on failure. Add malformed edge spans and misaligned handler targets.

**Next performance experiment.** For validated forward-only graphs, use the existing nonempty-use fact to determine the logical pass count and eliminate change accumulation and old-output reads while preserving exhaustion and writes. Give Rust the identical transformation. The private fused comparison shows a promising 0.4–1.3% advantage over its matched Rust control. The roughly 28% saving against the shipping rebuild includes algorithm and representation changes. Neither establishes production parity for arbitrary input.
