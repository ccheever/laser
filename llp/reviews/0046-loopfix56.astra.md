# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/loopfix56.txt, SHA-256 af64ee2fd1d1c71863b131d5795e0d49cffd48e36ac89d220c53f671a39d2b4d

**One concrete test defect.** `proof_cases.py`’s aggregate-budget negative control replaces `reverse`’s body with two nodes but retains its original result index `[2]`. Lean rejects that packet even if the aggregate-budget guard is deleted. Set `results := [1]` and require acceptance with 252 bindings and rejection with 253. This independently exercises the 256/257 boundary. I would require this correction before relying on the regression suite.

I found no remaining implementation blocker in the supplied recurrence proofs, ALU separation, slot validation or halfword extraction. The immutable `RegSet` borrow is defensible for the pinned single-field definition and checked size. The `Result` qualification addresses the demonstrated collision. Add compilation coverage for a sum named `Result` and the output-prefix wrapper.

**Performance evidence.** Borrowed K takes 0.56–0.58× the shipping-method traversal time on the applications, but 1.095–1.120× optimized Rust NEON, with intervals excluding parity in both link orders. The shipping comparison exercises a synthetic aggregate consumer. The conversion comparison also exaggerates necessary conversion cost because `pack()` enumerates occupied bits despite the available `words()` accessor. Benchmark four little-endian word copies separately.

**Next experiment.** For aggregate consumers, process two sets per 64-byte guard, combine four `cnt` vectors with a balanced byte-add tree, then perform one `uaddlv`. Prove the lane maximum of 32 and reduction maximum of 512, retaining the existing 32-byte remainder path, immutable borrowing and allocation guarantees. Compare against equally batched Rust NEON and measure the actual engine consumer independently.
