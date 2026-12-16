# Response to the independent census audit

The reviewed commit was bad96f2a83. The verdict was verified with gaps.
The audit found no differing answer in the original comparison corpus.
The two source rows stay partial at rung 2 and the five test rows stay
untouched at rung 0. The [coverage table](coverage.csv) identifies the
remaining Rust work.

## 1. Evidence generation

The full driver writes [evidence.json](evidence.json) directly. It gets
the compiler pin from the environment, rustc from the executable, and
counts from the harness and the K test report. It checks every requested
test entry and rejects invalidated runs. There is no manually merged
reruns object. Earlier failures are retained under oracle/failures and in
the reviewed commit. The source tree used for each Rust run is refreshed
from the supplied tree, including removal of stale generated files.
Every copied base module must equal the latest published bytes. Snapshot
007 supplied the three matching modules.

The integration driver records the Cargo exits and the actual failure
sets. It compares names with the lead's stock runs and runs extra names
against the local Rust original. It also requires completed test targets,
successful editor and opt-in checks, and the expected K bindings. Matching
a known failing name is evidence about provenance, and leaves the original
failure visible.

The run saved at 7fdb0114d5 exited 1. The checker looked for five
Cargo targets at paths inferred from their names. All five ran from
tests/support, where the manifest places them. The checker now derives
each source path from Cargo metadata, requires exact batch membership
and also checks the dependent and documentation. Replaying the recorded
batches detected [all 89 individual omissions](oracle/target-check.json).

A [K-only run](oracle/k-only.json) used the archived group and its
dependencies from 7fdb0114d5 with all .rs files excluded, empty caches
and no RUST_TREE, LANE_ROOT or EXACT3_BASE. Both Lean targets, all 450
tests and 38 seeded faults reproduced. The Rust harness separately
regenerates the Unicode table and compares it with committed bytes.

## 2. macOS linker

When SDKROOT is unset on Darwin, check.sh locates the active SDK through
xcrun and looks in the same directory for an installed MacOSX26 SDK with
libSystem.tbd. This uses the compatible SDK identified by the reviewer
without hard-coding an installation directory. An explicit SDKROOT wins.
No SDK is installed. The K program is identical on both hosts. This
lane tested Linux. Actual Darwin linking remains unverified here.

## 3. Independent comparisons and binding controls

The Rust test increments a separate counter in each successful checked
comparison. It reports 20 counters, including the three live streams,
and the driver requires at least a million comparisons for each one.
The old loop-wide count and synthetic zero-argument bypass program are
gone. The test runs the generated wrappers inside the Cargo harvest.
The list of names is extracted from the generated Rust bindings.

For each entry, one fault skips K and another returns a default after K.
The Rust value check must fail in both cases. A third fault calls K but
returns a saved, already checked answer from the Rust test. Value equality
must still hold, and the check of the normal return path must fail. A
clean run before and after verifies the control. The assertions include
the original Rust methods, Rust expressions and private protocol cases.
They do not show that all publication paths have been ported.

## 4. Accepted changes

The [additional K cases](oracle/audit_tests.lsrk) run in the normal
replay. [Targeted repeats](oracle/recheck.py) require actual Wasm test
failures on mutated builds. The first wider [admission sweep](oracle/failures/admission-first.txt)
also exposed missing boundary cases beyond the reviewer's sample.

| Audit example | New check |
|---|---|
| Misspelled virtualized or tooltip-shortcut | The Rust harness reads the original input words from HOST_WORDS and DATA_MARKERS. It asks authored_data for the answers. The committed corpus includes all 162 reserved words and both explicit misspellings are seeded. |
| Long dead table or incorrect region width | Empty, exact, short and long tables, including four, five and six region cells. |
| Empty overlay root | A nonempty filename with empty root, one component, a separator, and malformed UTF-8 in each input. |
| Short compiler message | Zero, one and two bytes, empty and nonempty remedies, and a separator with zero, one and two following bytes. |
| Missing UTF-8 refusal | An invalid id or message alone, and separately an invalid route or detail. |
| Out-of-store spans | Each offset and each length independently at and past the end. |
| Short refusal header | Every nonempty shorter prefix, the exact header, a trailing partial row, and a failed push into a one-byte arena. |
| Empty compiled name | Two empty keys, a decreasing boundary and an empty final name. |
| Site offset zero | The output index for a leading colon and a named node. |
| Admission request constants and graph | Isolate each of eleven mask bits, follow both links from the eighth row and exercise exhaustion in a borrowed stack and visited table. |

The sweep uses kmutate on copied sources. For each edited declaration,
the command selects all tests transitively reaching it, including the
committed vectors, and builds their dependency closure with Lean. A
separate full replay runs all tests. Each cached execution is keyed by
the mutated file, selected K program with embedded vectors, compiler,
vendor bytes and runner. Samples whose transitive tests, vectors and declarations remain identical
are kept with their pin and input digests. [Equivalent changes](mutation-survivors.tsv)
are recorded per location.

The [trial rows](oracle/prior-mutations.tsv) cover 1,328 of the
2,378 possible mutations in 15 local implementations. The check refused
1,307 and individually accounts for 21 equivalent edits. Admission
covers all 471 candidates, with 464 rejected. Census covers all 335
with 328 rejected. The quoting and group boundaries have 110 out of
110 rejected. The sampled files still have untried mutations. The driver
checks the stored counts and allowed survivors against the raw rows.

## 5. Reverse-order growth

Settlement, the class index and the refusal table now use one stable
bottom-up merge over byte spans. Sorting skips already ordered runs,
copies only the left run and preserves order among equal keys. Grouping
and duplicate handling then make one pass. This bounds sorting by
O(n log n) comparisons plus the byte cost of each comparison. It uses
O(n) workspace. The [scale test](oracle/scale.rs) compares every output
byte and entry ordinal in both orders up to one million keys. The Rust
adapter discards superseded document buffers on reset, appends refusals
without rebuilding the index and asks K for the ordered view upon read.
Alternating writes and full reads can still rebuild a full view per read.

The [first census sweep](oracle/failures/census-first.txt) exposed
unobserved error returns in allocation and merge. Three separate
borrowed arenas now exercise aggregate, event and merge limits. The
case with descending labels and equal keys needs no temporary storage
and retains the first class. Reversed distinct keys need a workspace.

The [overflow check](oracle/overflow.rs) builds the actual Rust method
and its adapter with overflow checks and debug assertions set oppositely
in both directions. It compares the state after a caught panic too.
The transport still needs a chunked interface above the u32 slice
limit. This is a constraint on both partial rows.

## Remaining work

K now constructs the refusal, repeated-site, node-owner and hatch
messages and uses the diagnostic owner's full tree interface for repeated
fixes. The [K formatter](quote.lsrk) receives raw word and route bytes.
Every Unicode scalar is compared against Rust Debug both alone and
inside a longer string. The [grouping function](groups.lsrk) marks the
first class of each key. The scratch overlay replaces both sorted cache
maps with lists and serializes them in K order. The Rust test checks
duplicates and prefix keys against the original Census maps.

Rust still supplies source provenance, typed JSON conversion, cache
storage, manifest traversal, the mapped compiler and publication
context. The missing interfaces and the two executable
examples are described in [NOTES.md](NOTES.md).

## Final run on Linux

The [generated evidence](evidence.json) records the full check's exit
failure. The corrected checker found all 88 package targets and the
dependent, including all five nonstandard paths. It also saw all
required K calls. The linked harvest passed 20,112,064 comparisons
and 156 controls on 52 bindings. All six opt-ins, twelve editor
observations and two missing-input examples passed.

| Mixed Cargo suite | Passed | Failed | Ignored | K bindings seen |
|---|---:|---:|---:|---:|
| exact-static-web | 1,032 | 52 | 250 | 44 |
| exact-web-routes-check | 85 | 6 | 21 | 23 |

The 50 package failures and six dependent failures from the lead's
stock run recurred. The local Rust original reproduced the additional
browser parser failure, which needs rolldown/parseAst. The other
additional failure was a one-second time limit in the deep drawer
regression. The original passed it. The mixed test satisfied the
diagnostic and output checks before taking 17.90 seconds at depth 3.
It had passed in the preceding full run.

The [paired controls](oracle/local-controls.json) reproduced the same
browser and dependent errors at the same lines in both builds. Only
the mixed run exceeded the drawer limit again, at depth 30 in 1.60
seconds. The [alternating repeats](oracle/drawing-timing.json) then
ran each binary six times in alternating order. All 48 measured steps
passed. Only the mixed image called web_census_replacements. The
cause of the slow runs remains unresolved. The original failures,
test limits and partial coverage remain in place.

## Diagnostic dependency after the full run

Merge cf2c777adb updated the diagnostic owner's fixture handling. The
[post-merge comparison](oracle/postmerge-vectors.json) is the direct
output of ./check.sh vectors. Both Lean targets still approved 404 of
603 sites. All 450 tests passed on each arm, Rust regenerated the same
386 vectors and matched 20,112,064 generated results. The harness
detected 156 binding faults and refused all 38 seeded K changes.
The Wasm replay grew from 543,384 to 544,680 bytes. The full Cargo
integration figures above remain those from f0e9ebe13a. The post-merge
comparison runs the Rust harvest and K replay only.
