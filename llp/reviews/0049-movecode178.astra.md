# LLP 0049.017.010.003, Moving machine control flow — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/movecode178.txt, SHA-256 a2666c93283d20dd1b5fa476a98e570efbe2f55f87e6d78d70b1d8a1e5488081

**Findings**

- **Missing cursor placement premise.** `Relayout.transfer` preserves `Certificate`, whose `Ranges` premise is independent of `ws`. The original image occupies 92 bytes, `flags` and `capacity` occupy 104, and `moved` occupies 108. The theorem supplies no corresponding extension of executable storage or exclusion of writes into the additional instructions. Require target-specific placement and disjointness for a placed-program claim. Willow correctly restricts transfer to equal-sized images.
- **Negative controls need classification.** Replacing `str w9` with `str w10` preserves the stored value because the loop copies `w9` into `w10` before either changes. Its rejection demonstrates checker incompleteness. Classify it alongside the alternate load index, separately from semantic counterexamples and budget exhaustion.
- **Rust parity remains unresolved.** All supplied matched-Rust intervals include unity, with upper bounds reaching 1.120. The four placements cross authored and matched-Rust entry offsets, but the authored variants move together. Reverse-order repeats reuse binaries. Report placement-specific results and retain the distinction between supplied-table Rust, fixed-table controls and integrated decoding. The packet omits `matched.rs`, preventing independent verification of equivalent work.

I found no invalid inference in the finite-execution transfer or flag tracking. The linked-word checks and Willow declaration comparison support the stated research scope.

**Next barrier:** Track register-value equalities across ordinary instructions, including W-write zero extension and invalidation, while preserving byte permissions. The equivalent `w10` substitutions provide concrete acceptance tests.

Keep selection disabled. Paired runs establish empirical observations only.
