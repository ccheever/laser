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

## Path owners

[observed] The native and Wasm jobs join snapshot 007 for UTF-8, radix,
typed JSON events, unknown-field skips and string escaping. The ordering
writer lends its private append, error quoting and publish functions.
catalogue_inputs supplies the target. The oracle creates a temporary
private catalogue handoff solely to exercise archive paths, never for
a real product. Rust's own tests and stock bodies stay in the reference
tree. Scratch adds a test-only caller to reach private items.

[observed] First path run failed test_link_fold_22 (87 passed, 1 failed).
The second array element is reported at column 9. Corrected the K offset
and kept the case. The first sweep accepted a failed append, a removed
page 1 request and the wrong list EOF message. Added a bounded arena,
six request checks, and a truncated list. The first Rust overlay failed
E0716 at paths.rs:46 on a temporary array slice. Iterating by value
lifetime through the loop fixed compilation.

[observed] The first matched output experiment (baseline.json) used
10,000 mappings per batch. K plus conversion back to 14 owned strings
took 1.412 times optimized Rust (1.261 to 1.784). Combined RSS was
2,981,888 bytes. Rust builds its final strings directly. K adds a
private arena and copies its prefix into 512 bytes of borrowed storage.
[inferred] A joined consumer can read spans without decoding owned
strings at every append. Test that separately in the integrated pass.
No language change indicated.

## Host selection

[observed] 148 native and Wasm tests passed. The real provider
response between the material and refresh stages is an explicit loan.
The linked overlay passed the Rust vector producer. Its first two
builds failed with E0425 for OptInHosts and E0308 for literal_value.
Slice the original declaration before replacing the function, and
borrow the iterated binding. The minimum version projection copies
only ast_version, ast_part and ast_minimum from the unmodified stamp
vendor. The whole file also needs unrelated plan and font functions.
Keep it byte-identical and verify the projection. K uses the ordering
writer's existing debug escaping. Plan, package and motion calls stay
with their respective owners. This workload adds two unbounded private
append buffers on the blur and deployment paths. No timing conclusion
from the isolated predicate extends to those calls.
