# LLP 0038, Classifying the input — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the class scanner, checked and iterator Rust controls, Lean boundary, tests and measurements. LLP 0038 records the outcomes.
**Input:** Laser-Classes.uiZgey/panel/classes.txt, SHA-256 d14648b2e772d7df11d09323c78a132abadaa8362181600b189690f7206088e1

**Revise and retain the experiment. Keep Rust in production.** The results justify continuing experimental ports. They do not establish adoption parity.

1. **The optimized Rust comparison exposes an architectural gap.** K takes 54–71% longer than iterator Rust on all four primary token workloads. Checked Rust itself takes 40–56% longer than iterator Rust. Much of the opportunity therefore lies in avoiding redundant decoding, intermediate rows and materialization. Benchmark Rust `char_indices` with K’s ASCII fast path, then independently vary decoding, batching and action packing. Retain both optimized Rust comparisons. The plugin results do not isolate compiler effects.

2. **Strengthen the semantic boundary.** The count postcondition establishes capacity alone. The exhaustive row test shares `token_action` through `resolve`, so correlated resolver defects can escape it. Specify successful prefix consumption, scalar identity, action validity, CJ alternatives and predecessor transitions against an independent reference. Include cross-window attachment sequences. Preserve host conversions and checks until stronger guarantees cover them. Explain the three unverified functions.

3. **Preserve the ownership and scheduling design.** Synchronous scratch, exclusive output access and suspension before borrowing are sound design choices. Explicitly distinguish speculative classification from committed work. Document why scanning ahead cannot expose later callbacks or charges, and why ID and NS induce equivalent future attachment decisions. Extend unwind tests across varying initial allowances and ASCII-to-CJ transitions.

4. **Prioritize reusable decoding and compiler improvements over syntax changes.** Extract the duplicated strict decoder. Prototype a borrowed validated UTF-8 view carrying scalar-boundary evidence, with bounded iteration that handles a truncated window safely. Retain the checked byte entry point. Investigate range propagation for guarded cursor arithmetic, redundant checks and cross-module inlining. Generate shared packing constants and accessors before proposing new language syntax.

5. **Complete the evidence record.** The supplied table shows 52 of 85 planned workload rows. Publish the remainder, primary memory measurements for kana and marks, and explicit accounting for the additional 46,848-byte table, 732-byte text increase and 512-byte scratch. Predefine a separate parity criterion and test fresh holdouts. Long, Thai and kana preparation improve against shipping, but every primary preparation comparison against optimized Rust remains unresolved.

Proceed to the next experimental section after recording the outstanding baseline evidence. Keep these performance gaps in LLP 0038 and profile the integrated subsystem separately.
