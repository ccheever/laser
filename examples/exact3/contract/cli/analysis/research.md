# CLI analysis research

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Verification
**Author:** Codex
**Date:** 2026-12-15

## Measurement plan

The section workload is termination aggregation on 4,096 prepared sites
and maxima with known and unknown work. Run the same input columns and
check all eight cells. Compare native release K against optimized Rust
with the same boundary and a second Rust run as a noise control. Alternate
order and retain raw times. Report the median paired ratio with a bootstrap
interval. Require the upper endpoint below one and integrated evidence
against shipping Rust before recommending adoption. Exclude compilation
and allocation of the inputs. Report backing bytes separately from live
process memory. The adapter must also pay for extracting columns from
the real plan. This baseline alone cannot qualify the port.

## Termination summary

[observed] The original reducer in termination.rs counts unknown work,
skips finite step counts over 65,536 for the maximum and treats row
multiplicity independently. The extra edge oracle extracts that exact
function and the limit into a field-compatible fixture. Real bounds
come from Check on the test programs. No allocator is needed in the K
reducer. It validates column lengths and flags before publishing any
cells. Using one shared imported CliTermination declaration avoids
duplicating the schema. Three runtime checks remain in the first build.

[observed] [21 pairs](oracle/bench.csv), seed 143, 500 calls per sample,
gave median K/Rust 2.147, percentile bootstrap 95% interval 1.911 to 2.364
(10,000 resamples of paired ratios with Python random seed 143). Control
Rust/Rust median 0.956, interval 0.881 to 1.051. Input storage is 86,016
bytes plus 64 output bytes for either reducer. A separate time -l run
of the combined binary peaked at 2,654,208 bytes RSS. The Rust control
uses a column implementation. Shipping Rust traverses SiteBound directly
and the full compile has not been timed. Keep Rust. Profile the combined
path before tuning, including the cost of packing, copying and checks.

[inferred] The column translation is a larger concern than syntax.
A producer lending native rows directly could remove it. Keep the
language unchanged pending a measured producer join. No language
proposal. Independent review seats Astra 6.3, Fable and Neon are open
under the brief's local-only, no-reviewer rule.
