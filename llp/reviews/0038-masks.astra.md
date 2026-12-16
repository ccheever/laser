# LLP 0038, Paint windows and mask replay — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of revised evidence and the 0038.001 compiler trial. LLP 0038 and Draft 0038.001 record the outcomes.
**Input:** Laser-Paint-Windows.zqe3Aq/panel/masks.txt, SHA-256 482be723b57f4d45f0948ac87a7e7a8dd4606c9fd1bc3c1b77f66012c73e1981

## Decision

- **Compiler trial — revise with concrete edits.** Retain the bounded experiment. Defer broader integration.
- **Local port — keep narrowly.** Continue experimental work, retain production Rust and omit the all-visible shortcut.

### Compiler trust and trap sites

The shared predicate is appropriately conservative. Its accepted operands introduce neither checked arithmetic nor additional oracle reads. The new trusted obligation is correspondence between native complement and the serialized XOR, including operand widths and local identity.

Three edits would strengthen the RFC.

1. **Require agreement on tracked locals.** Pilot’s unscheduled fallback infers tracking from type and name. The writer consults `vmap`. Sharing the predicate cannot guarantee agreement between these inputs. Require the witness-derived schedule for precise replay or demonstrate equivalence, including temporaries and missing function schedules.
2. **Test observable trap behavior.** Include `(~x) + 1` with checked addition at zero and nonzero inputs, complements containing checked operands, and mixed opaque reads surrounding each case. Compare exact trap kind, site ID, evaluation order and rejection reasons. The unchanged 67 approvals provide limited evidence here.
3. **Bind traces to witnesses.** The supplied runner checks consumption only on non-trapping exits. A stale trace can reach a different trap before that check, and equal-length mismatches can escape it entirely. Bind persisted traces to a witness digest and schedule version, or regenerate both together without cross-build reuse.

### Semantic value and cost

The named-function proof and saved-byte prefix theorem materially improve the evidence. Together they establish returned event bits and modeled byte retention across windows. Rust decoding, scheduling and native execution remain outside that proof.

Identical objects and bindings make explicit XOR a credible low-maintenance fallback. Record cold and warm verification time, peak memory, witness size and replay cost for paint and Myers before retaining the compiler change permanently. The supplied material leaves those costs unresolved.

### Rust comparison and next experiment

The hidden-line improvement survives both measurement campaigns. Its attribution to K remains unsupported. Against isolated Rust, K’s supplemental hidden-line medians are **7.3% and 5.2% slower**, both inconclusive. Preserved-space lines clearly regress against matched Rust in the main campaign. No job result establishes a shipping advantage.

Profile `follow_text` next. Experiment with a bounded K transition over already-paid visible cells, returning the final state while Rust retains ownership and suspension boundaries. Compare identical batching in optimized Rust, including integrated lines and jobs. Preserve checked execution, cancellation equivalence and allocation accounting.

Proceed with research. Adoption remains unjustified.
