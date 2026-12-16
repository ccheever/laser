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

[observed] [Evidence](evidence.json) records 10 K tests with
1,026 commands in the frozen Rust trace. Optimized native,
ASan/UBSan with forced checks and Pilot agreed. The separate native
and Wasm runs each matched 1,026 debug and
1,026 release commands. Tests rejected 23 source mutations.
The Rust adapter runs passed 56 tests with 4 ignored.
These counts include dependent tests.

On compiler 3214567e Lean approved 84/133 sites on
each target, leaving 49 checked. The joined module includes the
trace entry and adapter ABI. Lean does not establish output equality.

## Shared file interface v1

[observed] [The module](shared/io.lsrk) exports the request, reply,
refusal and single pending I/O records. [The vendor guide](EXPORTS.md)
fixes the names and field order. The provider owns reason text and
buffer storage. The numeric interface preserves the provider's reason
code. The existing text adapter uses the length of the borrowed text.

Three of the ten tests also ran through a standalone import. Lean
approved 5/5 sites for the module and 10/10 for the importing program
on each target. A temporary join with the web value reader changed
only the I/O type and function names in the consumer. The earlier join ran 19 reader
tests and 5 I/O tests. The fourth audit rerun passed all 35 current
fixtures on all three K arms and Wasm. The web
checkout and coverage stayed unchanged. A clean archive of store/api
and store/files passed the K-only check without those web fixtures
and produced the same joined source as the full run.

## Third audit

[observed] The [audit response](AUDIT-RESPONSE.md) describes the
runtime call probes and seeded comparisons recorded under
`rungs.3.adapter` in the evidence. Earlier timing results below predate
these probes. The timing binary runs without instrumentation.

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
