# LLP 0038, Measuring mixed lines — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of mixed measurements, budget behavior, dispatch and the Rust comparison. LLP 0038 records the outcomes.
**Input:** Laser-Measure.OEas9T/panel/measure.txt, SHA-256 f66d028fe21bf3ce30f887e31e15b20bc5575493a6972c3bdb8552c23bed3bb1

## Verdict — Revise and keep experimental

Keep the measured direct guard. It improves seven scans with no separated loss and addresses a demonstrated pathology. On `edges`, all 242 span calls returned immediately without charging anything. The guard’s benefit is credible, although no integrated stage establishes an improvement across both layouts.

### Before advancing

- **Resolve a potential semantic hole.** `after_hanging_space_with` examines a following `is_place()` cell. `scan_row` marks following `is_atomic()` cells and terminal rows with places. The supplied evidence does not establish that these cover every applicable nonterminal place. An unmarked first overflow can terminate in K where Rust would skip. Establish the implication or conservatively mark affected rows and add a differential regression.
- **Harden direct dispatch.** `tail(next)[0]` assumes a remaining row and executes before the scheduled zero-credit check. Check bounds and handle exhausted credit before peeking. Preserve free filtering, charged leading/joining exclusions and uncharged detail returns. The raw-cell tab comparison is sound given `tab ≥ settled ≥ start`. Equality must remain eligible for scanning.
- **Test composition explicitly.** Cross positions 31/32 with filtered and excluded markers, emergency choices preceding a regular detail, subsequent emergency-only spans, and overflow with a previous choice. Verify raw positional masks, winning count, selected width bits and `has_earlier`. Exercise suspension immediately after charging a detail and between successive tabs. Resume without redispatch or recharging.

The immutable owner, short loans and committed masks look sound. The existing differential evidence is strong. Lean’s checks leave host metadata and semantic coverage open. Repeat both check modes and captured and scheduled comparisons for the retained guard. Resolve correctness gaps before advancing. Performance gaps can remain recorded.

### Ergonomics and optimization

Named records and forwarded arguments read well. Fourteen positional ABI scalars and shared flag meanings invite mistakes. Generate a typed adapter and shared constants. Investigate verifier-friendly specialization before proposing syntax changes.

### Adoption remains blocked

K loses 16 scans to packed Rust and 14 to aligned Rust, winning none against either. Packed changes arithmetic and integration. Aligned permits inlining and omits the invalid-kind branch in `matched_fit`. Give both controls the direct guard and compare equivalent validation, including a separate matched call-boundary experiment.

Specialize plain/mixed and paid/unpaid loops, eliminate the residual plain helper call, and profile detail crossings and repeated `flow.index` lookups. Preserve rounding order and runtime guarantees. Track the extra eight retained bytes per paragraph and linked code size.

Proceed experimentally after correctness verification. Require affirmative per-workload parity against optimized and shipping Rust before adoption.
