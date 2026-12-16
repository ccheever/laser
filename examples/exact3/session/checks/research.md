# Session assertions and fault admission

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Interop, Verification
**Author:** Codex
**Date:** 2026-12-15

This lane extends the [session port study](../research.md) under the
[parallel port protocol](../../../../llp/0042-parallel-exact3-port.research.md).

## Measurement rule

Measure failure reply construction over all eight variants with names
source/0/ through source/7/. Each side constructs, consumes and drops an
owned UTF-8 message. Use optimized Cargo and release K, same process and
host, alternating first side, 20,000 repetitions per sample, two warmups,
eleven pairs. A second Rust run measures noise. Compare medians and
paired quartiles. Measure separate process peak RSS over 200,000 rounds.
K timings include the ABI, a fresh output loan and conversion back to a
String. No adoption or integrated throughput claim follows from this.

## Failure messages

The linked Rust example used the test fixture names and generated
other names with a fixed seed. All eight categories and both destination
lengths per vector agreed. Partial bytes after a refusal are scratch.
The interface uses u32 indices and an i64 result so capacity and an
unknown category have separate negative statuses. Rust builds
the public Reply. The K table owns selection, credit and retirement.

## Request projection

[observed] The first portable pass through the shared body and error
readers passed 290 tests per arm and on wasm32, including 276 saved Rust
vectors. Lean approved 291 sites and retained 330 per target. The six
output words keep key, sibling and scalar metadata in one read. Asking
for every member by index would restart the shared reader at the first
child each time. Only the first child needs that operation.

[observed] The previous Rust overlay converted prefixed unsupported
errors to the static unprefixed Error variant. A value such as
`1e9223372036854775808` cannot match either static string after that
prefix. The new bridge keeps the owned message for parse_expected.
The differential probe compares this case and growth on a wide array.

## Additional measurement rule

Measure parse_expected plus matches_request on a nested reordered
request with equivalent decimals. Include both public projections,
allocation and drops. Use the same warmups, sample counts and paired
quartiles as the failure run. Compare the original files compiled in
an optimized isolated Cargo binary with the K adapter in that binary.
Keep identical dependencies, defaults and inputs. This isolates the
affected public calls and does not measure the entire session.

## Delivery and logs

[observed] Both native arms, Pilot and Wasm passed 294 cases on the
expanded implementation. The shared door puts both words under the
same borrow. Admission is the only transition that advances the event
number. A wrong ticket, stale reply or duplicate completion cannot
consume the selection. The shared types replaced any need for local
declarations. The door is an editable generated Rust record.

[observed] A portable arena loan has no generated Rust wrapper.
The synchronous K calls therefore retain a directory in an initialized
loan. Appending a hit restores up to 31 older handles into the active
page. The error writer needs just the previous span. The driver retains
typed engine values, not rule selection or credit. Both the extra
copies and short-lived arena allocations have a cost. The benchmark
does not establish performance for long fault logs.

[observed] The first [two workload run](oracle/initial-bench.json)
used the projection build before adding the output logs. The median
paired K cost was 35.32% higher for failure text and 101.93% higher
for a request. Keep Rust. For the log build add a fault-table cycle
to the same protocol. Arm a fetch, refuse once, accept once, collect
the diagnostic and consume the hit. Assert the same work, reply and
diagnostic on both paths. This includes projection and cleanup.

## Comparison on the expanded build

[observed] [Raw paired samples](bench.json) on arm64 macOS used
the pinned original Rust source files as modules, optimized Cargo
with LTO off and release K with Lean. Each time is a median over 11
samples after two warmups. Changes are quartiles of paired K/Rust
ratios minus one. Each RSS is a separate full process measurement.

| Work per round | Rust ms | K ms | Rust repeat ms | Paired change (Q1, median, Q3) | Rust / K peak RSS bytes |
|---|---:|---:|---:|---|---|
| Eight owned failure messages | 5.184 | 6.901 | 5.056 | +19%, +32%, +43% | 2,686,976 / 2,654,208 |
| Parse and match one reordered request | 11.885 | 21.644 | 11.893 | +63%, +72%, +90% | 2,883,584 / 3,112,960 |
| Arm, refuse, retry and take one hit | 12.397 | 15.403 | 12.537 | +9%, +25%, +28% | 3,080,192 / 3,112,960 |

[observed] The Rust repeat median changes were −4.8%, −3.6% and
+1.1%. The last workload checked the URL, ticket, typed reply and
error. The body workload reconstructed a public enum before matching.
The samples include adapter and allocation costs. Process RSS cannot
isolate the storage for one log. The harness uses the shipping source
but does not time a whole running CLI, a tuned Rust implementation or
sustained session traffic. These results do not establish parity.

[inferred] Retain the Rust path. In a separate profiling pass, measure
loan growth, projection and repeated crossings separately. Try lending
the completed assertion tape directly to the K driver and reusing the
log page through a batch. Challenge both improvements against Rust with
the same reuse. The strongest regression here is the public body round
trip. Neither new syntax nor a compiler optimization follows from the
sample. Keep current K, with no proposed language changes or sub-RFCs.
The assignment excluded reviewers, leaving Astra 6.3, Fable and Neon
open. These are the author's findings only.

## Evidence and limits

[observed] The standalone graph uses the six unchanged base files from
snapshot 007 and eight unchanged contract/syntax files. Staging compares
them byte by byte. The local debug.lsrk exposes the syntax provider's
word and byte escaping. K handles the JSON parser, number normalization,
diagnostic bytes and packet comparison. Rust still walks public enum
values, including externally constructed serde_json::Value variants,
to project them into packets. The engine callback, mutex, Arc, backing
vectors and live engine objects stay in Rust. No independent replacement
for the rest of the engine or session is part of this group.

[observed] Portable u32 offsets exclude oversized native strings,
documents and logs. Growth widens before arithmetic, then clamps to
the loan limit. Inputs beyond the binding or a saturated tape can
still panic in the Rust projection. See [compiler examples](BLOCKERS.md).
The joined Wasm stack option required local inclusion of the two shared
arena helper bodies. Their records remain shared by import. No private
copy of a public layout is needed.

[observed] The [sampling run](oracle/sweeps/manifest.json) used seed 1
on nine files. The original replay refused 52 of 56 changes. Two are
[equivalent](mutation-survivors.tsv). The other two weakened a check
for a pending selection. An attempt to complete an absent selection
could return the expected failure after spending the ticket. Checking
door.phase and door.answer before retry made that distinction visible.
The [new test](oracle/regressions/selection.lsrk) passed on all four
arms and rejected both edits under Wasm with a false result. The
separate targeted run rejected all 41 seeded changes. A sampled sweep
cannot rule out other missing cases.

[observed] Rust reproduced all 276 committed vectors. The optimized
native K differential checked one million inputs for each of Body::parse,
parse_expected and matches_request, including decoded tape keys and
siblings for successful bodies and displayed errors for refused ones.
The parse totals were 349,018 valid, 578,732 invalid and 72,250 unsupported.
Matching yielded 698,087 misses, 247,019 matches and 54,894 errors.
The debug formatter agreed on 1,112,064 Unicode scalars in both initial
and following positions. Only the fixed corpus ran under every target.
The generated differential ran against the native library.
