# LLP 0047.010.003, Register placements — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/decision105.txt, SHA-256 694b80333f284d73a0898596ddca09826f99c823279e9a28c495b24a148ee9e7

**Assessment — retain as a test-only experiment.** The revised claim is appropriately narrow. Ordered operands and reaching names catch errors that initialized-register checks miss. The XOR-to-OR counterexample exposes the remaining semantic boundary. The joint proof still assumes block-entry values and excludes the scalar exchange.

**Containment risks.** Parser-supplied identities and native caller mappings remain trusted. The expensive Lean tests are ignored by default, creating a regression risk. Require pinned replay in experimental CI, including negative mutations and a release-build check that placement cannot influence production selection. Measure proof time and peak memory repeatedly before expanding coverage.

**Rust challenge.** The original algorithm’s 21–22% full-call disadvantage includes allocation differences and a private benchmark hook. Shipping integration remains unmeasured. Dense matched Rust loses narrowly, but tuned safe Rust beats K by 3.4–4.6% full-call and roughly 32–34% on prepared rows. Specialized Rust has weaker obligations. Register reassignment offers no durable saving.

To beat tuned Rust, test separate first and subsequent passes, suppress unchanged stores, and exploit validated runs of adjacent successors without handlers. Preserve partial-limit behavior, self-edges, ownership, charging and refusal semantics. Give Rust identical construction facts and charge both for deriving them. Measure each application and order independently.

**Decisive next experiment.** Extract a real, non-inlined handler call with two equal-width results and live scalar and vector state across it. Independently specify ordered result identities, preserved locations, clobbers and continuation targets. Replay both linked bodies and every return edge. Reject a swapped destination with unchanged masks, a cold-path clobber and a wrong continuation. Require differential execution with distinguishable results and unchanged public caller behavior.
