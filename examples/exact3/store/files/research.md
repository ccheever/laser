# Numbered files study

[observed] The crate defines provider contracts. K issues a numbered request and
checks the response. The actual provider remains external. NativeNames
takes a completion per step. Zero is a valid opaque failure token.
The vector records the exact call order, every name and terminal error.
The handshake runs with both answers to the flush request. The adapter
also sends refusal equality through K. The fault provider's tests run in
full. A supplementary web open_law selection exercises a second dependent.

A local u32 shift count avoided mixed integer widths in the trace writer.
Editable parameters need the mode repeated. sfl_utf8 is shared by copy
with store/api. No physical disk operation is implemented in this crate.

## Audit rerun

[Audit response](AUDIT-RESPONSE.md) lists the new failure cases and
ownership boundaries. The timings measure the portable replay,
including observation. They do not measure the integrated Rust adapter
or establish performance for large stores.

## Checks

[observed] [Evidence](evidence.json) records 7 K tests with
1,026 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 1,026 debug and
1,026 release commands. Tests rejected 18 source mutations.
The Rust adapter runs passed 56 tests with 4 ignored.
These counts include dependent tests.

On compiler 378c10b8 Lean approved 78/127 sites on
each target, leaving 49 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.
Update 1 supports public integer record declarations. The functions
here exchange records by value and some records have boolean fields.
The update removes no join or duplicated type. See the LSR0203 probe
in lane BLOCKERS.md. Shared declarations live in types.lsrk. The base
directory at the merge had no numbered snapshot for vendoring.

## One bench run before round 2

1,000 replays of 1,024 publish and retire sequences with varied failures.
Three alternating pairs follow one warmup. Each process runs the same
release harness and checks its final digest against the other arm.
Elapsed time excludes process startup. Peak RSS includes it. The printed
range is the smallest and largest paired ratio on this shared arm64
machine. Use ./check.sh bench to repeat after ./check.sh.

Pair | Rust ms | K ms | Rust peak B | K peak B
---|---:|---:|---:|---:
1 | 3.2295 | 17.6132 | 2293760 | 2277376
2 | 3.4141 | 12.9187 | 2293760 | 2277376
3 | 5.2846 | 13.5155 | 2293760 | 2277376

1024 frames per replay. K/Rust median 3.784, range 2.558 to 5.454.

[inferred] K was slower in every recorded pair. This includes command encoding
and validation, with no device latency. No estimate of actual filesystem
performance or power-loss behavior follows. The sample is too small for a shipping decision.
