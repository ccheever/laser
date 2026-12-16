# Session assertions and fault admission

**Type:** Research
**Status:** Recorded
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

[observed] [Raw paired samples](oracle/pre-steer-bench.json) on arm64 macOS used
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

[observed] The [first sampling run](oracle/sweeps/initial/manifest.json) used seed 1
on nine files. The original replay refused 52 of 56 changes. Two are
[equivalent](mutation-survivors.tsv). The other two weakened a check
for a pending selection. An attempt to complete an absent selection
could return the expected failure after spending the ticket. Checking
door.phase and door.answer before retry made that distinction visible.
The [new test](oracle/regressions/selection.lsrk) passed on all four
arms and rejected both edits under Wasm with a false result. The
first targeted run rejected all 41 seeded changes. A sampled sweep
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

## Shared records after integration at 9103dc16d5

[observed] A shared counter now crosses the generated interface as a
SesAskCount. For each fallback K reads the prior count and publishes a
new count only on the live, configured path. The driver asks K for the
total after consuming the outputs. Log retirement checks the consumed
extent, including the empty case. The driver drains errors after unmet
rules and before the terminal refusal. The same K event now supplies the
index of both engine objects. The Rust projection has one paired object
per accepted event. It still performs the mutex and callback operations.

[observed] The contract syntax owner split cs_failure_fragment from
cs_failure_line. The vendor now matches that source byte for byte.
The fault row passed 295 cases per arm with 344 approved and 347
residual sites per target. Passing SesBody directly in the next row
removed four indexed writes in projection.lsrk. The key and next
sibling are the only remaining output words. The shared error writer
publishes its whole nested record only after it has stored the message.
All 295 cases passed on the four builds, with 340 approved and 347
residual sites on both targets. There were four fewer checked stores
and no increase in residual checks.

[observed] The new control replaces each generated binding's answer
after K executes, preserving writes to its loans. A separate control
skips the call. Both use the original Rust implementation's results
and check the adapter in the same process. No substituted result is
used in the integration workspace. Oversized public bodies and a
retained typed engine pool remain outside the published interfaces.
See the exact requests [for the lead](NOTES.md#for-the-lead).


[observed] The [updated sweep](oracle/sweeps/manifest.json) covered only
delivery and projection. Of 16 edits, 13 were refused and three were
equivalent. Both relaxed table checks differ only at exactly 16 words,
which holds the header and trie roots with no space for a selected
rule. The growth check differs only at equality, with the same result.
Forty samples on unchanged files retain their earlier evidence, with
one equivalent edit. The [targeted run](oracle/targeted.json) reran ten
edits on the changed files, all rejected, and retained 34 rejections
from the prior run. The two previously missed delivery guards remain
separate tests. This does not establish equivalence for malformed
foreign tables or for input exceeding the single-loan limits.

## Remeasurement with typed projections

[observed] The [final baseline](bench.json) follows the same paired
protocol. Each pair ran 20,000 rounds. The medians are milliseconds
per sample. RSS is bytes per separate 200,000-round process.

| Round | Rust | K | Rust repeat | Paired K change (Q1, median, Q3) | Rust / K peak RSS |
|---|---:|---:|---:|---|---|
| Eight owned messages | 4.754 | 6.935 | 4.715 | +34%, +40%, +57% | 2,703,360 / 2,686,976 |
| Parse and match | 11.025 | 21.526 | 10.382 | +48%, +87%, +100% | 2,834,432 / 3,129,344 |
| Refuse, retry and take outputs | 25.014 | 23.813 | 10.600 | −33%, +1%, +31% | 3,145,728 / 3,194,880 |

[inferred] The first two paired distributions show substantial cost.
Delivery is unresolved. The repeat Rust median paired change was −46%
for that workload. The other two Rust controls shifted by +0.32% and
+0.06%. Shared machine load and a wide interval make the delivery
sample unsuitable for choosing an implementation. Leave shipping Rust
in place. Profile the integrated driver separately before drawing a
conclusion about how much of the cost comes from interop. The typed
records reduce positional decoding and retain K ownership of
publication. No new syntax or language change is requested.


## Integration result

[observed] The [control record](evidence.json) was collected in stages
in the same scratch workspace. A long Darwin socket name initially
invalidated the stock baseline. The corrected run used a two-character
directory under scratch, with no SUN_LEN errors. The stock controls
ran before installing the adapter. The rerun used the same Rust pin,
host and toolchain. The dual probe caught 35 skips and 35 replaced
answers. The additional stale-selection case passed on all four builds
and still rejected both of its mutations.

[observed] Stock and linked runs agreed on pass, fail and ignore
counts and the names of every failure. Session had 427 passes, 16
failures and 76 ignored. Its nested controls had one pass and one
failure apiece. The verifier had 114 passes, six failures and 16
ignored. All 14 host-engine cases passed. This leaves the unfiltered
crate requirement unmet. The session failure list includes a Notes
request assertion in both runs. The cases that failed before their
host or fixture was ready give no evidence about later K behavior.

[observed] The [combined build](oracle/steer-join.json) passed all
49 shared record round trips and both seven-group targets. The
17-group build reached a stale Forma provider in editing. Its check
stopped before verification of the assembled library. The current
scope remains two partial files and a replayed test file at rung 2.

## Ticket and diagnostic handoff on 3214567e

[observed] The pre-edit run matched the frozen answers and the
one-million-input request comparisons. The linked session suite
reported three additional failures. They passed together in a filtered
repeat. See [the preserved run](oracle/update7-before.json). Suite
comparison remains sensitive to every missing or additional failure.

[observed] The adapter now lends individual header lengths. K derives the
diagnostic from the installed rule, saves its bytes and drains retired
slots. K walks live rules and returns ordered message ranges. One K call
selects a rule and opens a door. Another preflights a hit or publishes
the refusal, completes the pending ticket, and pairs the handles for
the driver. The host retains the typed Work and Reply and calls the
resident once. A retry submits the same answer without a second door
call. The published SesHit layout holds references only.

[observed] A seeded run with 1,000,000 fresh tables exercised all eight
failure kinds, Unicode and escaped names, replacement, two delivery
attempts and 32,259 reuses after draining. Rust and K agreed on 799,108
misses, 400,892 refusals and 800,000 admissions before the additional
reuse attempts. Each comparison checks errors, pending diagnostics,
delivered replies and drained work. All 297 replay cases passed on each
arm and Wasm. Lean reported 396 approved and 373 residual sites per target.

[observed] The 27 remaining generated calls each had a skip, replaced
return and stock substitution control. The last control instantiates a
separate Rust function per binding in one probe build. It checks that the
binding ran in a public trace, compares its output with Rust and then
varies the input reaching K. Returning the original Rust observation
passes the unchanged input and fails the varied input. This tests the
public observation. Internal slot identifiers have no Rust equivalent.
The independent changed-return check perturbs each raw result alone.

[observed] The [first handoff sample](oracle/sweeps/handoff-first.tsv)
missed three edits. Tests now cover exact and empty extents, mismatched
hit counts and a drained table. The [repeat](oracle/sweeps/handoff.tsv)
refused all 12 in the fast Wasm replay. The original 56 sampled edits
and 44 targeted results retain their original compiler and inputs.

### Cost after moving the delivery steps

[observed] The paired run on the shared host used eleven samples per
workload. The columns give median milliseconds for the whole batch,
quartiles of the paired K time change, and separate peak RSS in bytes.
The controls use the optimized pinned Rust definitions. They include
no whole-session latency measurement.

| Batch | Rust | K | Rust control | Paired quartiles | Rust / K peak RSS |
|---|---:|---:|---:|---|---|
| Eight owned messages | 4.588 | 6.391 | 4.571 | +34%, +38%, +53% | 2,670,592 / 2,654,208 |
| Parse and match | 10.380 | 19.476 | 10.334 | +83%, +87%, +89% | 2,801,664 / 3,063,808 |
| Refuse then admit | 11.710 | 15.877 | 11.562 | +28%, +34%, +40% | 3,145,728 / 3,080,192 |

[inference] The delivery sample now shows a regression. Temporary
message growth and repeated rendering on retry deserve a separate
profile. This comparison does not isolate their individual costs.
Keep the Rust implementation in place.

## Field encoding on Update 7

[observed] The Rust packet writer now belongs solely to the oracle.
The adapter traverses the public Body and serde_json::Value variants
and lends each field through SesBody. K determines packet widths,
checks room for the entire field, writes the tag, length, bytes,
decimal scale or binary64 key, and returns the next offset. It also
selects a whole-scalar UTF-8 prefix for Display. The Rust formatter is
the sink. The K parser and its completed tape have not changed.

[observed] For each of 349,018 successful generated parses the K field
writer reproduced the independent Rust packet. The remaining 650,982
inputs exercised diagnostic display and chunking. The generated parser,
expected-body and request comparisons each had one million inputs.
For binary64 the bit-level checks covered one million patterns, with
both zeroes, both infinities, NaNs and positive and negative subnormals.
The equality key unifies signed zero and preserves all other bits.
Of these, 999,510 finite values also went through the public Scalar
constructor. The other 490 have no serde_json Number representation.

[observed] All 300 replay cases passed on native O3, sanitizer, Pilot
and Wasm. Lean approved 408 sites with 379 residual on each target.
The 27 current bindings passed all three control sets. The
[first encoding sample](oracle/sweeps/encoding-first.tsv) missed a
partial write on a short unsigned integer destination. Checking the
sentinel byte caught it in the [repeat](oracle/sweeps/encoding.tsv).
Eleven edits were refused. The remaining edit is equivalent for a
window beginning at a UTF-8 scalar boundary. The two current manifests
are [handoff](oracle/sweeps/handoff.json) and
[encoding](oracle/sweeps/encoding.json).

[inference] A single u32 loan can still fill before the native public
input limit. Windows suffice for Display, where no earlier state is
needed. Parsing requires either a retained paged cursor or a resumable
tokenizer plus segmented tape and packet access. Keep the row partial
and leave the shipping Rust representation unchanged.

### Cost after moving the packet writer

[observed] [Final paired samples](bench.json) and the
[handoff measurements](oracle/handoff-bench.json) use the same three
workloads. The final run again paired eleven batches apiece with
optimized Rust. Columns give median batch milliseconds, quartiles of
the paired time differences and separate peak RSS in bytes.

| Batch | Rust | K | Rust control | Paired quartiles | Rust / K peak RSS |
|---|---:|---:|---:|---|---|
| Eight owned messages | 4.631 | 6.122 | 4.557 | +29%, +31%, +32% | 2,719,744 / 2,686,976 |
| Parse and match | 11.607 | 25.429 | 10.537 | +46%, +77%, +115% | 2,818,048 / 2,998,272 |
| Refuse then admit | 12.278 | 18.786 | 12.277 | +19%, +32%, +70% | 3,096,576 / 3,047,424 |

[inference] None establishes parity. The wide intervals and outlying
control runs make comparisons between the two builds inconclusive.
The standalone parse and match workload pays to construct Rust enums
and enter K again for each field. Profile that boundary separately
from tokenization when a K caller can keep the tape across operations.
The experiment does not justify adoption.
