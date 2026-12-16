# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/sweeptest63.txt, SHA-256 7b2a225d8b38a9a6f472810bdb57933ee01217401021d81f2e05c8b16ca18fe6

**Independent review — changes recommended.**

1. **The checker relies on unstated shape invariants.** `Terms` reserves eight state words and sixteen memory words. Excess lanes or columns can collide with symbolic identifiers, and `chunks_exact(2)` silently drops an odd lane. Enforce 1–4 columns and exactly 2, 4, 6 or 8 lanes at the validation boundary, or demonstrate that `ReverseLoop` construction makes violations impossible. Add rejection tests.

2. **The Lean theorem has a narrower scope than architectural correctness.** `execute` reconstructs the remaining count from list length and supplies each successive row directly. The step checks support induction, but concrete address progression, untouched surrounding storage and instruction decoding remain trusted. Add a refinement theorem connecting bounded machine cursors and memory to the visitation-order list. Retain the current evidence classification meanwhile.

3. **Invalid-range coverage misses independent column failures.** The differential cases give every column the same length. An omitted individual length check could survive. Shorten each column independently, vary state lengths, and verify complete buffer preservation and absence of leaf entry on rejection.

4. **The performance comparisons conflate several costs.** Exact saves 23–25% against forced-check split portable K, yet costs 24–29% over ordinary unsplit K. Add forced-check unsplit K to isolate splitting from check policy. Rust’s identical hand leaf pays an additional C adapter, runtime dispatch and state materialization, yet still wins. Inspect both callers and measure matched direct vector interfaces. The placement assertion tracks K addresses only. Verify Rust caller and reference-leaf movement too.

**Next performance experiment.** Derive reusable run boundaries during validated preparation, retain vector carry through joins, and inline short runs. Measure crossover by run length, charging metadata construction and storage. Preserve reverse order, exception reads, exclusive edits and exact pass counts.

Report paired uncertainty and integrated results against optimized checked Rust and unchanged shipping Rust separately. The supplied solver ratios establish neither production parity nor an integrated win.
