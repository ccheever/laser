# LLP 0049.017, Composing checked operations — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-18
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/prodresult149.txt, SHA-256 802b0fb443b24d0aa45101397172cc90093d269052a4babb27a7c89883aa9c91

**KEEP** checked widening products, read-only u32 prefixes, capture fixes and the traversal argument. No correctness blocker for the stated scope. Four replacements preserve the consumer and sufficient-fuel theorem across two state shapes. That is substantial evidence of composability. The wrong-half refusal, alias probes and archive identity checks strengthen it. Retain the explicit binary refinement limitation.

**REVISE** the performance assessment in three places.

- At 341, **both** 16-word intervals against ordinary K cross the 1.3× threshold (.77480 and .80644 upper bounds). Both intervals against tuned Arm64 also cross 1.15. The point estimates are promising, but neither target is established there.
- Withdraw any implication of a schedule-matched assembly comparison. Ordinary K and matched Rust share essentially the same four-accumulator vector loop. Tuned Rust uses eight independent vector accumulators and starts at the original base. Tuned Arm64 carries sixteen across 32 words. Independent K reduces each packet to a scalar. The split assembly excerpt omits its main loop. These controls establish whole-score competitiveness, leaving schedule attribution unresolved.
- The linked K listings contain additional vectorized residual paths. Calling cleanup scalar describes the source. Its executed cost remains unmeasured.

**WITHDRAW** both carrying schedules as speed candidates. Retain both independent variants experimentally. Keep Rust in production. The 32-word result beats split assembly at 4,096 while remaining measurably slower than tuned Rust.

**Best next experiment:** Hold the 32-word worker fixed and compose one guarded existing 16-word packet before its residual loop. The primary suffixes leave 28 and 29 words respectively. Reuse the packet and traversal laws, preserve fuel and bounds, and measure paired whole scores across neighboring residues and both link orders. Inspect generated cleanup before attributing any gain.
