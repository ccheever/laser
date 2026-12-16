# LLP 0046, Direct control in Laser K — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46e.txt, SHA-256 e8cd516c832c2128f9b995e340d1295dda6df21729737768fb657a0fc0fcc682

**Mandatory fixes**

1. Extend both scalar-only gates, `extract` and `k_layout`. Resolve alignment inside `resolve_aggregates` before dependents. Require a numeric `FixedArray`, natural offsets, checked arithmetic and exact rounded size ≤4096. Preserve .000 scalar semantics.

2. Replace both `natural_fixed_layout` checks with one validator recomputing layout from declared intent. Audit type queries, stride, projections, ownership, temporaries, calls, proofs, cache identity and every emitter. Reject unsupported targets.

3. Both validation paths skip open calls. Reject .012 there. Revalidate containment and privacy before proof and artifact selection. Check public functions independently of `export_abi`, imports, externs, sums, nesting, rows, owners, heap and escaping loans. Permit private value/edit calls.

4. Apply C11 `_Alignas` to the first member. Assert aggregate size/alignment, every offset and exact field types including array extents using `_Generic` on member addresses. Preserve natural element alignment. Test materialized locals, copies and by-value calls.

**Keep criteria**

Require malformed-IR rejection, native placement witnesses, Pilot and forced checks. Compare against optimized Rust `#[repr(C, align(64))]` matching initialization, ownership and bounds semantics, plus unchanged shipping Rust. Sweep alignments in both languages.

Exploit proven disjoint edits to eliminate copies and hoist bounds checks. Record paired kernel and integrated timings, uncertainty and peak stack costs. Require demonstrated parity on every primary workload before adoption. Retain Rust for unresolved comparisons.
