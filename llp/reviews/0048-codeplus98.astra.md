# LLP 0048, Language design — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/codeplus98.txt, SHA-256 0a64f6da6a16651b1937a7699291ea12a8ca219d236e70441d5f70d723503442

**Remaining correctness findings**

1. **High — Source placement remains trusted.** `requestedUses` comes from the expanded graph, while `programs` comes from the same parser. Coordinated omission or relocation onto identical instructions can satisfy `programsOK`. Bind an independently parsed invocation manifest to the listing digest, including definition identity, actual arguments and ranges. Test simultaneous deletion and relocation of both evidence records.

2. **High — Arithmetic evidence is detached from execution.** `check_channels.py` selects six words after each label from query JSON. Reversing the dispatch condition preserves both arithmetic proofs while exchanging the modes. Instantiate `channels` against slices of the certified linked image and prove dispatch selects the corresponding schedule.

3. **Medium — Representation bridge remains incomplete.** `channels` establishes signed mathematical results under a sample-domain premise. Prove equivalence to K’s wrapping `u32` arithmetic, logical shift, masking and packed channel extraction, including `-32768`.

**Rust comparison**

Parity remains unsupported. Center 480’s upper bound reaches 1.0002, seven-frame stereo loses roughly 2.7× against NEON, and aligned tiles lose against LD4. The packet does not establish an equivalent shipping Rust baseline. Match validation, length domains and call boundaries, then report paired uncertainty and memory costs.

K should test bounded 4/2/1-frame SIMD remainders with mode dispatch hoisted, plus LD4-based tile schedules, preserving ownership, exact access bounds and independent decoding.
