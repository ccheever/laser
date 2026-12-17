# LLP 0049.012.005, Fixed views — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/extentcheck126.txt, SHA-256 5213dc2eb25c3bd1001a656b84b167eb3650bdc3ecdf33bcb1e0d9e26c084595

**Remaining review findings**

- **Combined proof coverage is missing.** None of the four tests exercises `--fixed-view` with `--require-model-eq` and a pinned reference. Add a case where both models return `none` at the requested extent. Equality must succeed independently, while publication must fail. Verify that changing extents leaves the frozen reference ID unchanged.
- **Consumer correctness remains untested.** `consume` proves substitution into the same continuation. An inverted branch predicate satisfies that theorem equally well. Test deliberately changed consumers against the intended branch decision at all four Ibex3 sites.
- **Negative tests can hide proof-generation regressions.** The generic `Caller replay inconclusive` assertion also accepts elaboration failures and resource exhaustion. Check the failing obligation and distinguish unfinished goals from malformed generated Lean.

The revised shape-first proof, unrelated private-name handling, local helper specialization and explicit native trust boundary address the earlier concerns. I found no concrete false acceptance of typed-IR totality in this packet.

**Performance**

The previous percentages establish no fixed-view advantage. Compare identical in-place inputs against separately compiled borrowed Rust, optimized inline Rust and unchanged shipping Rust. Inspect linked instructions for redundant loads, calls, status handling and branch materialization. Record paired intervals and memory costs across link orders.

K’s strongest opportunity is to specialize the consumer alongside the predicate, allowing direct branching on the reduction and eliminating the scalar return boundary. Preserve the shared borrow, prove decision equivalence, and retain fail-stop behavior wherever native checks survive.
