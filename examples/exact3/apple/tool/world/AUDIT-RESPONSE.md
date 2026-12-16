# Apple world audit response

The audit confirmed all six assigned files. The three source files
(1,508 lines) remain complete at rung 2. The three Rust test files
(1,272 lines) remain replayed at rung 2. No source row is partial.
The comparison gate records raw suite failures even when they match
stock. A successful comparison by itself does not confer rung 3.

## F1. JSON positions after a carriage return

The Rust target harvest now includes the exact app.json bytes
`{\r\n"worlds": x}`. The expected message is
`expected value at line 2 column 11`. Two further failures distinguish
CR alone and LF followed by CR. A valid CRLF manifest exercises the
successful path. Raw CR, CRLF and LFCR also occur before generated
values. In the focused replay, counting CR as a newline (M11) fails
three of 49 cases. The original K passes all 49.

## F2. Empty development markers

The Rust audit harvest passes `xx exact.dev/reset yy`, no excluded
ranges and the two markers `["", "exact.dev/reset"]`. Rust rejects
the second marker at byte offset 3. The corpus includes empty-only and
absent markers, reversed order, adjacent and overlapping exclusions,
and an overlapping second hit. M12 returns success on the first empty
marker and fails four of 60 cases. The original K passes all 60.

Both mutations are in [faults.json](oracle/faults.json). The check
requires multiple test failures for each. The original 363 vectors are
unchanged. Rust produced 17 new [audit vectors](oracle/audit.jsonl) and
18 new [manifest vectors](oracle/manifest.jsonl). The sorted union is
compared byte for byte with the fresh harvest, preserving repetitions.

## F3. Distinguish regressions from stock failures

[The integration gate](oracle/controls/gate.py) compares failing test
names with [the Apple control](oracle/controls/results.json) and the
[macOS control](oracle/controls/dependents.json) at the same Exact3 pin.
It accepts a clean run or a subset of those failures. The focused world
tests have no allowed failures. Missing reports, a failed build, an
unexpected exit, unnamed failures and fewer executed cases fail the gate.
A same-count failure substitution is one of the negative controls.

The current stock simulator test stops at the asset bake because only
Bun 1.4.2 is available and the game requires 1.4.5. For that test the
gate checks the name, exact Bun diagnostic and exact build assertion
against a real stock run. A different failure of the same test is fatal.
Run `./check.sh controls` to refresh the stock record. Its raw exit
is 101. Run `./check.sh` for the linked comparison. The [prior successful
simulator check](oracle/controls/simulator.json) used Bun 1.4.5.

## F4. Event workspace growth

Before the adapter change, `./check.sh large` reproduced
`world K trap OverflowTrap` on all three 268,435,454-byte inputs.
Each is an actual document padded with whitespace before the useful
suffix. Rust parsed all three. The previous event loan would have
contained 4,294,967,296 words.

[The bridge](oracle/adapter/bridge.rs) now starts at most 4,096 words
and grows on a short workspace result. Size arithmetic saturates and
the cap is u32::MAX words. The output loan remains independent.
[Five tests](oracle/large.rs) passed. The first three compare the app
selection, world Cargo.toml asset decision and stage 17 archive name
with Rust. Dense JSON and TOML exercise several event retries. The
target job test combines event and output growth under all four debug
and snapshot combinations and checks that publication occurs once.
The ABI still requires each input slice to fit in u32 bytes. This test
makes no claim about documents larger than the ABI or available memory.

## Additional mutation and driver checks

The two changed corpora ran through `./check.sh sweep` at seed 17
on compiler 3214567e with 40 samples each, two jobs and a focused
`--fast` stage. Audit refused 40 and manifest refused 38. Two manifest
edits passed the fixed replay. [Additional tests](oracle/controls/guards.py)
now reject both on optimized native, sanitized native and Pilot.

* At line 123 a one-byte contact arena makes a real row push fail.
  An empty array succeeds. Dropping the allocation check fails the test.
* At line 160 the scratch program checks the cursor immediately after
  consuming a possible newline. Incrementing at EOF overshoots on the
  unterminated line. A terminated line ends at exactly the input length.

The TSVs preserve the original outcomes. The other 15 implementation
files retain their 52 earlier trials and compiler 335a4d45, including
the [equivalent offset guard](mutation-survivors.tsv). The new records
include hashes of the replay scripts, test inputs, join order and all
joined K, including the vendors. The ten vendored files matched their
providers on this run.

The one-million-iteration generator now compares eleven answers per
iteration. The new TOML and Cargo output probes compile the pinned Rust
function bodies with an in-memory file or process result. The separate
paired filesystem and process fixtures matched 225 observations,
including shader bake and verification, symbol isolation and their
failure paths. All 40 adapter binding omissions were detected. Real
Cargo integration uses the unmodified tests and does not use the
recording tools.

## Rerun on compiler 3214567e

The full `./check.sh` exited 0 on macOS arm64. The [evidence](evidence.json)
contains the compiler and source digests, failing test names, rejection
witnesses and stock matches. The standalone build with all Rust and lane
path variables unset also passed.

| Stage | Observed result |
| --- | --- |
| Lean | 2,257 of 3,592 sites approved for the native archive and 3,253 of 4,599 for the Wasm replay |
| Fixed corpus | 398 Rust vectors and 14 private cases passed on each of optimized, sanitized, Pilot and Wasm |
| Explicit K mutations | All 37 refused, including 32 by the focused stage |
| Linked world tests | All 23 passed, plus both nested mounts |
| macOS dependent | 128 passed, 77 ignored, no failures |
| Apple tool | 645 passed, 333 ignored, seven failed across 69 suites. Every failure matched stock by name |
| Separate simulator test | Blocked on both builds at the same Bun version check |

The current Apple and simulator Cargo exits are 101. There is no new
linked failure. The previously observed success with Bun 1.4.5 remains
the evidence for the complete Plant Life and Hello assertions.
