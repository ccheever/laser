# LLP 0038, resolving tokens across windows — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the preliminary research, implementation and first comparison. Dispositions are in LLP 0038.
**Input:** Laser-Tokens.iLwx9e/panel/port.txt, SHA-256 6457a1cac55520211ff90e950cdad6c3e3a165f0bf6f05d08179ebc138e73434

**Retain the research example, leave Exact3 on Rust, and proceed to the next experimental port.** No new language sub-RFC is warranted yet. The first run establishes a substantial tokenizer regression and unresolved integrated parity.

### 1. High — The Rust control confounds attribution

`resolve-rust.rs` faithfully mirrors the resolver, but `candidate.rs::decide` differs from K’s transition fast paths, particularly for ZW and HL. The integrated comparison changes both engines simultaneously. Also, both packed tokenizers perform the extra pass, so that pass alone cannot explain K’s 6.4–26.3% deficit against matched Rust.

Keep the optimized Rust control. Add a Rust resolver with K decisions and a K resolver with Rust decisions. Compare inlined Rust, out-of-line Rust through an equivalent ABI, and K. Inspect generated assembly for actual inlining, scratch initialization, bounds checks and redundant loads. Preserve shipping Rust as the independent adoption baseline.

### 2. High — Suspension looks sound, but cancellation evidence is incomplete

I found no attachment or charge defect. `paid` correctly handles even a checkpoint before the first scalar. The synchronous scratch and mutable loan expire before suspension, and attachment updates the actual stored predecessor, including clearing an earlier joiner bit.

However, the direct callback test starts with zero steps. The cancellation harness records poll index and remaining steps with default styling and no release arena. It cannot establish callback history or release behavior at cancellation. Batching also runs callbacks before materializing earlier rows.

Add cancellation comparisons with a stateful strict callback, especially at seeds 254 and 255, around window boundaries and across long attachment runs. Compare callback traces and arena release accounting after dropping each suspended future. Document whether callback-visible allocation ordering matters.

### 3. Medium — Reduce representation traffic before changing K

The two scratch arrays occupy approximately 640 bytes on this target. Test packing the original 21-bit scalar above the low eight protocol bits, preserving it through `resolve`, and reconstructing byte offsets from the window start and original UTF-8 lengths. Use checked scalar decoding. This could eliminate the source array, although decoding costs may outweigh the savings.

Separately test a K fast path for already-resolved classes and measure ASCII-heavy windows. Apply equivalent optimizations to Rust. Preserve charge boundaries, callback order, attachment semantics and certification.

Generate class constants and phase-specific masks from one schema. Rust’s `match` communicates the mutually exclusive cases more clearly than K’s independent conditionals. Named encoding helpers are sufficient for now.

### 4. Medium — Strengthen uncertainty and memory reporting

Reversed adjacent rounds share an order assignment. The stated interval calculation is valid under its independence assumption, but the experiment does not establish that assumption. Retain the frozen results and add independently randomized blocks, multiple link layouts and block-level uncertainty estimates in the optimization pass.

Report integrated memory against shipping too. Label jobs peak **88 bytes higher** than shipping, despite lower peaks elsewhere. Marks jobs regress **2.1% against matched Rust** and **3.1% against prior K**. Neither aggregate shipping gains nor uncertain job comparisons establish the required parity.
