# Catalogue inputs audit response

Round two confirmed archive_recipes.rs as complete at rung 2 after
3,000,234 independent comparisons. The auditor found no wrong answers.
The original six NUL counterexamples remain in the oracle. The new
findings concern portable linking, two mutation checks, old compiler
pins and the platform scope of the SDK tests. Shipping Rust stays in place.

## F1. Embedded NUL split an argument

The first comparison against the unmodified Rust module returned
15 arguments from K and 14 from Rust in all six cases. The comparison
exited 101. oracle/harvest.rs now harvests both constructors with
each of the following triples. oracle/vectors.jsonl stores the
arguments individually.

| Target | Directory or catalogue | Package |
| --- | --- | --- |
| `t\0u` | `d` | `p` |
| `t` | `d\0` | `p` |
| `t` | `d` | `\0` |

archive.lsrk now writes a source byte and little-endian byte length
before each argument. The adapter reconstructs by length. Empty fields
and zero bytes retain their original positions. oracle/replay.py
checks the encoded bytes of its recorded examples. The separate
oracle/archive_compare.rs compares
the final vectors against Rust. The six cases pass in both checks.

## F2. The adapter owned the seven cfg strings

at_catalogue_token emits the bytes for each ID in K. The adapter
interns each distinct token once for its Rust lifetime. The replay
checks selection, order, full text and short-buffer behavior against
the harvested flag pairs. A targeted change to exact_canvas_images
fails this comparison. The linked comparison also checks the final
rustflags value with embedded NULs and empty flags.

## F3. Inputs at the binding length limit trapped

The archive adapter lends at most 65,536 bytes at a time. A source
tag identifies which argument continues. K validates each borrow
against a u64 total and returns the next u64 position. Long names
keep the prefix decision after the first window. The longest exact
catalogue match including the optional suffix ends before byte 32.
K emits the correct punctuation for initial, continuation and final
rustflags windows. The host decodes UTF-8 after joining all pieces.

The default check crosses 2^32 using a reusable page. Four lengths
around the window boundary exercise multi-byte UTF-8, NUL and
continuation in both archive and flag output. The separate
`./check.sh large` test gives the original Rust and linked K functions
a real 4,294,967,296-byte zero-filled package and catalogue name.
Both results matched. A timed run used 12,889,702,400 bytes of peak
RSS for the comparison process, including the input and both answers.
This high-memory case is separate from the default check.

## F4. Mutations escaped the replay

| Audit faults | New check |
| --- | --- |
| m03 | test_ci_archive_loans rejects descending cuts, cuts after the input and unconsumed bytes. Equal cuts represent an empty flag. Empty input returns zero. A malformed loan returns -9223372036854775807. |
| m05 | The same test accepts archive index 51 and refuses 52. Both moving and removing the guard are targeted faults. |
| m14, m23 | test_ci_recipe_boundaries checks the entire job-limit error at index 3 and rejects index 4 without changing the buffer. |
| m15, m19–m22 | The per-file recipe replay checks unequal lengths, all four declared names, near misses, sizing without writes and the writing pass. |

The full replay and each affected per-file command include these
cases. Both the exact comparison and the failure path must hold.
The 40-fault sweeps use seed 7. The targeted suite independently
repeats the audit's four escaped changes. In four additional full
replays, each changed program passed 492 of 493 cases and failed
exactly the test named above. See previous_archive_audit.results.whole_replay in evidence.json.

## F5. Historical counts appeared to be fresh measurements

Round two confirmed the archive and recipe pins and identified
eleven partial-file samples still measured with 335a4d45. The refresh
covers command, graph, inputs, jobs, keys, loader, output, publish,
schedule, scope and stream. Each gets up to 40 changes with two jobs.
The fast stage replays just that file's K vectors in Wasm. A survivor
then runs in native optimized, sanitized and Pilot modes, plus the
ABI checks where available. The unchanged tree must pass both stages.

The check verifies the compiler, effective K replay source including
vectors, providers used by that source, vendor bytes, driver scripts
and row digests. It refreshes a changed input once and reports the rest
as historical. The carried measurements retain their compiler and
source signatures. Their driver baseline was established during this
audit, after checking the previous replay and vendor bytes. The list
of equivalent changes is in mutation-survivors.tsv.

Three exploratory runs stopped making progress. Two changed how the
UTF-8 cursor advanced and one returned the root slash repeatedly.
Those processes were stopped and their samples discarded. The final
tests directly check the next offset before looping. Other new tests
check exact arena budgets, maximum SHA bit length, graph and key sizing
without 4 GiB allocations, directory and root ties, process whitespace
and ordering of worker receipts. Lock projection loans saturate at the
u32 ABI limit.

The twelve new samples including archive seeded 466 changes. Tests
refused 457. Nine equivalent changes have individual explanations.
The other samples contribute 80 carried results including two
equivalents. See oracle/audit-round-two.json for this round and
oracle/mutations.tsv for all 546 results.

## F6. Freestanding Wasm on Clang 18

The auditor's Linux build reported an undefined memmove link
symbol. The full check and fast replay now use the layout API's
wasm-cc.sh through LASER_WASM_CC. It enables bulk memory so repeated
copies need no libc. The caller can select the underlying Clang with
LA_WASM_CLANG. Both stages resolve the wrapper from the checkout
before changing to the scratch directory. The reviewer verified this
workaround on Linux. The local rerun was on macOS.

## F7. Long frames and second windows

Both seeded changes passed the original 168 per-file tests. The
new test_ci_archive_wide_frame checks the package header, bytes and
following argument for lengths 255, 256 and 389. Taking the second
length byte from bit 16 now fails that test. The second test builds
100,000 x bytes and the -images suffix in an arena, then supplies
the 65,536-byte first loan and the rest. It checks zero, image and
vector states. Setting bit zero in the continuation now fails
test_ci_archive_second_window. Both changes are permanent targeted
faults. A preliminary fixed array exceeded the 65,536-byte Wasm
stack with its frame overhead. The arena keeps the same input size.

## F8. SDK fixtures

The 12 opt-in metadata fixtures require macOS. The check runs them
there and records their omission on Linux. They are separate from
the portable archive tests. The follow-up replay checked all 20
metadata test names against the original declarations on macOS.
The shared reader now projects the root manifest before hashing.
The original edit fixture, eight fixed inputs and one million
generated cases compare its full result against Rust. Two portable
tests reject retaining default-members and reversing the distinction
between incomplete and invalid UTF-8.

## Other controls

* The default harness compares all five archive API results with
  Rust. It also compiles a control for each API which calls K, discards
  the result and returns Rust's answer. Altering the K inputs must
  affect the ordinary adapter's output. All five substitutions were
  detected. The integrated bypass probe separately disables every
  forwarded symbol in oracle/forwards.
* The archive differential counts the two SDK lists by row. It covers
  100 SDK recipes, the 71 individually listed edge cases (38 names
  with image settings, 22 constructor calls and 11 flag lists) and
  eight additional window checks. The seed generates 1.2 million
  catalogue names, their 1.2 million rustflags results, one million
  independent flag lists and one million calls to each archive builder.
* The check compares the stock and linked library test names that
  failed and requires matching suite counts. An absent summary or
  compile failure is fatal. Group, SDK and dependent tests have their
  own gates. The Apple SDK fixture suite is recorded as unrun on
  other systems.
* All five vendored files matched the newest snapshot, 007. The build
  also ran with a nonexistent Rust tree. No public float, Unicode
  mapping table or build-dependent arithmetic is involved in this row.
* The seven physical Rust paths and line counts were checked against
  the pinned tree and the other groups' coverage files. NOTES.md asks
  the lead to refresh the archive note in the separate roll-up. The group does not own that table.

See REPORT.md and evidence.json for the linked suites and measurement
scope. The remaining serde, file, process and thread work is described
on the partial rows in coverage.csv.
