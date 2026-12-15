# Grouped lists in contract lowering

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Language
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

[observed] The shared ABI and the group split follow PLAN.md and LLP 0042.
LLP 0041.004 motivates u32 offsets. LLP 0037 motivates checking each
published prefix, including capacity refusals. This experiment retains Rust.
Astra, Fable and Neon seats are open under this lane's no-reviewer rule.

[inferred] Measure accessory classification across static hits and misses
as an initial isolated workload. Compare the shipping Rust body returning
the same numeric projection with the generated safe ABI over optimized K.
Use eleven alternating pairs, a second Rust run for noise and range and
median paired ratios. Check sums must match. Both borrow input and allocate
no payload. Measure process peak RSS separately where available. A positive
result here alone cannot establish parity on integrated lowering.

[observed] The accessory experiment in baseline.txt passed 34 vectors,
four parity tests and four Wasm tests. The spelling mutation failed.
The safe ABI's median time was 3.68 times Rust (range 1.51 to 4.96).
Rust control median was 1.06. Both use borrowed UTF-8 with zero dynamic
storage per operation. Peak bytes are for the combined benchmark process.
[inferred] The call boundary merits a separate batched comparison. No
language change is justified from this run.

## Ordered projections

[observed] The first instrumented run used 5,585 distinct projections.
A single SVG occurrence took 461,076 bytes. The cells adapter now asks
K with an empty attribute and child stream before lending the full
generation. The Rust oracle records the same observable fields. One
intermediate replay passed 235 tests on three arms and Wasm. The
integrated lower run then passed 205 tests with three upstream ignores.

[inferred] Preserve this demand boundary. Full serialization on a
negative tag is disproportionate work. A generated borrowed syntax
view would reduce projection cost without relaxing checks. The lane has
no measured integrated win. No compiler or shared record change proposed.
