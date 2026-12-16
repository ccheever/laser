# Catalogue inputs audit response

The audit refuted archive_recipes.rs at rung 2. Commit 6740e2058b
lowered it to partial and retained the six counterexamples. The
repaired row is complete at rung 2. The other six rows keep their
previous status. Only the coordinator can confirm the port in a new
audit. Shipping Rust stays in place.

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
compares every framed byte, then oracle/archive_compare.rs compares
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

The archive repair ran kmutate on archive.lsrk and recipe.lsrk
and executed the targeted changes for both. The subsequent discovery
steering limits live sweeps to edited K modules. The current pair is
projection.lsrk and queue.lsrk. It runs a new sweep for
any other file whose source or replay changed. Unchanged files retain
their recorded pins under historical. They contribute nothing to
the live totals. New fingerprints include the compiler, replay source,
vectors and vendored bytes. The check validates row digests and rejects
unexpected survivors, missing rows and timeouts. Two consecutive archive runs
also checked the timestamps of both TSVs and all nine targeted logs.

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
  the lead to refresh its separate roll-up and correct config.lsrk to
  cargo_config.lsrk. The group does not own that table.

See REPORT.md and evidence.json for the linked suites and measurement
scope. The remaining serde, file, process and thread work is described
on the partial rows in coverage.csv.
