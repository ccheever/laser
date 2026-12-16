# LLP 0046, Direct control in Laser K — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-16
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/direct46e.txt, SHA-256 e8cd516c832c2128f9b995e340d1295dda6df21729737768fb657a0fc0fcc682

**Not implementable as written: the packet's code rejects every .012 record.**

**Mandatory fixes**

1. `extract` and LSR0102 accept scalars only, so `FixedArray[...] at N` never parses; the `pub` path also drains the wrong tokens.
2. `natural_fixed_layout` requires `align == max_align` in `check` and `validate_k_statements`. Store the request separately, feed it to `resolve_aggregates`, and use checked addition.
3. Restrictions are gated on `closed_calls` and `has_fixed_field`, so open modules and records without fixed fields go unchecked. Key on the request.
4. `contains` ends in `_ => false`, so any unlisted type carrying the record passes. Make it exhaustive.
5. C emission has no `_Alignof` assert, conditional offset asserts, and a size assert skipped for headers and hidden inside the shared guard. Assert in every translation unit, forbid shared emission, and allowlist targets: extended alignment is implementation-defined.
6. Rust emission needs `repr(C, align(N))`. Identity and cache keys must include alignment. Equality must be fieldwise.

**Rust**

`#[repr(C, align(64))]` with const `offset_of!` asserts ships this today, without the private-only limits. Benchmark against that with LTO and `chunks_exact`. Because .012 forbids alignment facts on slices, K gains nothing measurable; it wins only by carrying proven alignment and bounds onto field slices without `unsafe`.

**Keep if**

- Every rejection mutation fails closed in open and closed modules.
- Layout asserts fire per target.
- The stack witness passes at `-O0` and `-O2`.
