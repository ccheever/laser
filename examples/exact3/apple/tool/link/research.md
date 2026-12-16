# Apple tool Swift link experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Compiler
**Author:** Codex
**Date:** 2026-12-15

## Scope and decision rule

The two production modules and three test modules in coverage.csv use the
lead's frozen layout. See LLP 0041#parallel-handoff, LLP 0041.004#conversions
and LLP 0037#what-remains-expensive. No new language feature proposed.
The lane brief excludes independent review. Astra 6.3, Fable and Neon
seats are open.

Before measuring, use the full entitlement truth table as a selection
microbenchmark, then source prefix mappings as the path workload. Measure
alternating optimized batches in one process with identical borrowed
inputs, check outputs and retain elapsed nanoseconds, a repeated Rust
control and process peak RSS. Compare paired median K/Rust time with a
95% bootstrap interval. Require its upper bound below one and integrated
confirmation before adoption. A tie, missing workload or different memory
ownership leaves shipping Rust in place. Exclude filesystem and derq
from the predicate measurement. Their costs need an integrated run.

## Entitlement request

[observed] The first isolated run in baseline.json measured 21 paired
batches of 800,000 predicates. K/Rust median 1.295 (1.288 to 1.466),
repeat Rust/Rust 1.000. Combined maximum RSS 2,506,752 bytes. Neither
predicate allocates. Rust can inline its branch, K pays a checked FFI
call. This measures a different boundary from a joined K caller.
[inferred] Keep the check inside the K link job when measuring end to
end. No evidence that spelling the Boolean expression differently
would help. No compiler change requested.
