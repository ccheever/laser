# Source emission and pagination

| | |
|---|---|
| Type | Research, local extension of LLP 0042 |
| Status | Draft |
| Systems | Laser K, Exact3 static web |
| Author | Codex, sources group |
| Date | 2026-12-15 |

## Decision and experiment

Keep shipping Rust. The question for this trial is whether a K writer can
preserve exact source requests, decoding, turn recovery and pagination while
the Rust publisher owns a plan. The evidence is [the replay and integration
log](evidence.json), [paired samples](baseline.json) and [coverage](coverage.csv).
Only the two assigned production files and seven assigned test files are in
scope. The lane brief bars agents and reviewers. Astra 6.3, Fable and Neon
seats remain open. All conclusions here are the author's.

## What moved

[Observed] Carrier admission and its error take one tag and a borrowed
destination. The early oracle extracted the Rust function and enum.
A later Cargo harness compiled a test child alongside the original source
owner. It captured 37 distinct fixture cases, including 15 recovery turns,
11 requests, six decoders, two helper choices, two pointer selections and
one scalar gate template. A fixed linear congruential sequence starting
at 0x8134792e varies late, reuse and missing-hook inputs. The eight tags
and 56 isolated page cases include exact error bytes. Whole-crate linkage
exercises the real route and publication owners in the assigned tests.
Only the 101 serialized vectors run on every K execution arm. The live
Cargo inputs run through the native ABI. They are a larger, separate sample.

[Observed] Validation and escaping use the unchanged base 006 snapshots
and web_resource_quote with web_escape_inline_script from the resource
and sanitize groups. The first trial used a local reverse splice. After
the provider landed we switched to bounded chunks, each with a 1,024-byte
scratch array and an equally sized output array. Cut points preserve UTF-8
and keep the three bytes ending an HTML comment together. The tests put
the boundary on each side of the second dash, in a three-byte scalar and
just before an escaped open angle bracket. The resource owner's turn
query, transaction probe and slot selection also run in K. The Rust
adapter borrows that group's existing lazy query driver.
The bytecode reader and page projector use unchanged files from the plan
port. oracle/plan.py selects a private declaration closure for a second
library. The web join needs neither a second plan definition nor a Rust
transcription of the browser scripts.

[Observed] Source writers keep a private byte prefix. The adapter retries
capacity failures with larger storage. Intermediate edits can exceed final
length. A refusal publishes no draft. Decode records list-bound usage in
a separate mark. A trap aborts the job. No live handle, deferred request
or suspended borrow remains. The decoder uses 65 frames, the encoder 66
including a virtual argument record. The type queue marks nodes on entry.
Repeated minimum selection takes quadratic comparisons for wide records.
Projection sorting compares the rendered JavaScript, so field 10 precedes
field 2 in the unbounded case. Rewriting viewport references validates
all operand addresses and mappings before the first edit.

[Observed] The Rust bridge still owns table marshalling, stage sequencing,
some argument and slot searches, plan updates, storage growth and calls
to other groups. Active expressions, mutation guards, engine order, plan
analysis placeholders and census updates still run in Rust. There is no
combined K plan or census for the resource assembly path. The adapter
bypasses the original source functions. Its remaining decisions preclude
a complete source claim.

## Misses and friction

[Observed] The initial seed-19 sample accepted seven changes. A reversed
section ending at byte zero, an out-of-range child, an empty body, an
unknown diagnostic, the keyed origin, a duplicate projection and keyed
failure logging now have tests. All seven original samples failed on
rerun. Of 15 units, two contain only constants. The original facts sample
changed a range token. After the bytecode work a new facts sample
disabled the sole gate on an otherwise fixed view. A new test observes
the transition from no gates to one. This sample also failed on rerun.
The [last sample per unit](oracle/seed19.tsv) retains the concrete edits.
The normal check runs 13 independently renamed variants in one test
compilation. Each must fail a witness that passed against the original.
This is sampling. Full
coverage of every predicate, poisoned plan and compound failure remains
unproven.

[Observed] Separate edit markers are needed for two mutable slices.
A nested missing-brace scan failed Lean's cutpoint check. Moving the scan
into web_sources_close restored verification and preserved the failure
path. Constants in the join must remain private. Duplicate definitions and
unused imports were caught during assembly. Frozen WebSpan imports worked.
The two-target verify reports 965 approved sites and 251 residual checks
for web sources per target. The plan closure adds 88 approved and 48
residual per target. Runtime checks remain enabled.

[Inferred] An explicit stack gives useful path rollback and bounded depth
at the cost of a larger state description than recursive Rust. The current
forms suffice. A library scan helper and a shared read-only plan view are
worth trying before a language change. No new syntax or language sub-RFC
is proposed.

## Baseline and uncertainty

[Observed] Two isolated workloads use rustc -O and release native K on
the same machine. Carrier rotates through all eight tags 800,000 times.
The second workload alternates the two page helpers 1,000 times and
returns owned UTF-8 strings. Each checks the answers before timing and
checks the batch total. The carrier order alternates and the page order
rotates with a second Rust control. The table gives medians of 11 batches
and the second through tenth ordered paired differences, in nanoseconds.
The interval is descriptive on this shared host.

| Batch | Rust | K | Median K minus Rust | Paired range |
|---|---:|---:|---:|---:|
| Carrier | 274,083 | 716,750 | +364,792 | +216,000 to +515,666 |
| Page helpers | 1,628,166 | 458,042 | −1,131,124 | −1,452,041 to −1,046,208 |

[Observed] The Rust page control median was 1,508,000 ns. Its paired
differences from the first Rust run ranged from −743,083 to +19,583 ns
under the same rule. Neither carrier path allocates heap memory. The
page benchmark reserves 12,288 bytes in K's caller, then transfers that
buffer. The Rust result capacities were 7,976 and 8,952 bytes before
accounting for temporary formatting allocations. The integrated bridge
also allocates plan columns and separate scratch, retries and copies
results. These figures establish buffer costs only. Peak resident memory
and whole-publication costs are unresolved.

[Inferred] Scalar crossing costs are visible even with no heap allocation.
The page experiment compares preassembled K bytes with the pinned
formatter. A Rust implementation caching those same bytes could narrow
the difference. These isolated results cannot establish integrated
parity. Profile the whole publisher separately once a shared generation
can lend its tables without per-call copying. Include the shipping
publisher and an equivalent Rust writer, pair plan setup, publication,
diagnostics and teardown, and retain Rust on regression or uncertainty.

## Integrated result

[Observed] The final check passed 120 tests on native O3, native
ASan/UBSan and Pilot. Node ran 64 Wasm replays. All 13 explicit faults
were refused. With both assigned Rust modules bypassed the linked run
passed 41 source library cases and 44 integration cases, including the
normally ignored ones. The painted browser test passed in Chromium and
the complete exact-sdui-server package passed 40 tests. The four Cargo
commands recorded one, three, one and two processes reaching K.
The process witness establishes linkage for a suite. It does not say
which branches an individual test reached. SDUI tests can return before
optional browser steps when the checkout has no node_modules directory.
The painted test explicitly exercised the browser using cached Playwright
1.65.1 and the installed headless shell. The package manifest asks for
1.65.2. No dependency was installed.

[Observed] Broader probes remain red. The routes suite passed 84, failed
seven and ignored 21. A stock replay with a scratch target directory
resolved the two missing-directory errors and reproduced the five record,
keyboard and line-limit failures. The full painted package passed 54 and
failed one CPU pixel expectation because hidden already matched at both
scales. No expected results were changed. A partial lead join assembled
80 files but failed Lean cutpoints in four sibling functions. See
[NOTES.md](NOTES.md). The normal integration path uses only the verified
resource and sanitize declarations and the plan closure. Rung 3 here
describes the linked portions in this group. Neither source row is
complete and the rest of the web crate has separate owners.
