# Session origin audit response

The two production files remain partial at rung 2. All 16 Rust test
modules have rung 1 replay. The file inventory accounts for 4,844 lines.
The group controls distinguish a successful comparison from clean
integration. See [coverage.csv](coverage.csv), [evidence.json](evidence.json)
and [the report](REPORT.md).

## Reproduction and mutation evidence

* **F1.** The original staging assertion reproduced on the integrated
  providers. Both vendor/session files now match the siblings byte for
  byte. The isolated build stages the closed carrier engine selector,
  the transport module and shared root_choice. The combined build uses
  the original groups. The two-slice ses_under_root handles a complete
  pair and ses_transport_root_step resumes paged comparisons and retries.
  The group checks provider bytes before every build.
* **Snapshot choice and R13.** oracle/stage.py compares integer directory
  names. All seven base files match snapshot 007. The local environment
  supplied no STALE-BASE.tsv, so the check reads the snapshot directly.
* **F2.** Both unchanged baselines must succeed. Every fast attempt and
  every required full replay leaves a separate receipt in a temporary
  directory. In the mutant command, exit 1 requires a complete laser test report, zero entry
  errors, no fuel exhaustion and at least one named failed test.
  Infrastructure errors exit 2 and abort the sweep even when kmutate
  labels a nonzero status refused. A stale provider and an invalid K
  declaration each produced exit 2. Removing the null-range branch
  produced exit 1 with test_ses_origin_host46. The unchanged copy passed.
* **F3.** oracle/mutations.py hashes check.sh, run.py, mutations.py,
  stage.py, render.py, sources.order, shared and vendored inputs, joined
  K, each focused replay and the compiler pin. It verifies trial rows
  against source and a digest of the rows. In an isolated export, appending
  one newline to each of the four scripts in the audit separately
  invalidated all ten keys. Each sample uses --fast,
  --jobs 2 and --max 12. Only survivors of the focused stage run the
  whole portable replay. See [mutations.tsv](mutations.tsv) and
  [the equivalence notes](mutation-survivors.tsv).

## Division of work

* **G1.** The README and production row now name the Rust variant match.
  Rust maps Op, Studio and Sync to tags and passes a constant edit tag.
  K validates borrowed host records and applies fixed-session policy
  to those tags. The host bridge walks Value by reference. The Rust
  Record decoder is the reference for the generated comparison.
* **G2 and the ownership questions.** Rust issues the filesystem calls,
  translates typed failures, dispatches worker operations and holds
  compiled and live handles. K selects the walk, launch transitions and
  diagnostic text. The observer slot and its one-shot transfer live in
  K. Rust retains the captured callback and sends on Ready. See the two
  compiler reductions and the dependency boundary in BLOCKERS.md.
* **G3 and R9.** The unmodified suites run first. A separate linked
  exact-session build injects the omission and answer substitutions for
  all 29 bindings in a unit probe. The unmodified origin_module invalid
  identity test also runs four ways. With K intact it passes. A changed
  ses_origin_read result makes it fail. Reinstating the stock Rust
  checked_app_id after the call makes both runs pass. The missing
  sensitivity identifies the fallback. The check asserts the test
  outcomes and injection markers and restores both source files.
  The four exit codes and the binding list are under substitution in
  the evidence. This distinguishes the real session case from the
  additional unit probe and the standalone binding builds.

## Reviewer mutations

| Mutation | Replay exercising the decision |
| --- | --- |
| M1 | test_ses_origin_modes checks milliseconds at u64::MAX seconds and ordinary durations. |
| M2 | The JSON row with a second id in foo checks that closing app stops collection of its id. |
| M3 | The diagnostic replay checks the byte column after a newline. |
| M4 | The directory replay distinguishes a non-directory from a regular file and a missing entry. |
| M5 | The path replay checks the first component and separators. |
| M6 | The completion replay checks serial exhaustion and a live serial. |
| M7 | Added a Rust set_token record with an explicit null range beside absent, valid and invalid ranges. The focused host46 replay rejects dropping the null branch. oracle/negative.py repeats this fault. |
| M8 | Exact-sized and one-byte-short message loans exercise the copy boundary. |

## Input size and refusals

A 2^32-byte loan reproduced the generated binding's OverflowTrap before
the parser ran. The adapter now uses at most 1 MiB per manifest page.
K carries grammar state, pending separators, quoted keys, escape handling,
number range, the last app and id, and 64-bit line and byte columns
across calls. It emits ID fragments and a reset on replacement. The
caller retains the input, stack and output buffers. K compares ID pages
and supplies the message fragments for oversized conflicts.

The generated comparison checks the whole reader and paged reader
against serde_json, including refusal strings. Page sizes of 12 to 40
bytes exercise boundaries. The host reads UTF-8 with read_to_string.
When a generated document has invalid UTF-8, the whole reader checks
that rejection and the paged trial uses a valid escaped ID. The wide
test feeds a logical JSON document containing a single padding string
longer than 4 GiB, then verifies the final ID and column. It reuses a
64 KiB block. This tests the ABI and parser without requiring a
multi-gigabyte file or proving an operating-system memory bound.


## Additional regressions

The first large comparison caught an incomplete exponent at byte 41.
Rust returned `EOF while parsing a value` and the first paged reader
returned `invalid number`. test_ses_origin_paged_errors failed before
the fix. It now covers the original prefix, an unfinished decimal,
signed and unsigned exponents at EOF, invalid delimiters and values on
both sides of the finite range. The sweep saw that red baseline and
aborted before seeding reading.lsrk. After repair the unchanged replay
passed. A separate generated million of numeric, quoted and malformed
suffixes agreed with the whole reader.

The first sample also found an untested absent-collection sentence and
a change in the key prefix retained after four bytes. The fixed replay
checks the exact sentence, the 3-byte prefix and 4-byte length sentinel,
large-conflict message fragments and a two-digit plural edit count.

## Clean export

The portable check on a git archive at c40a2cf7a4 used an empty target
and compiler cache, no lane variables and a nonexistent Rust source
tree. I repeated it after exporting the new test at bb5d91acd8. It passed 100 tests in each of the three native and interpreter
arms and 100 Wasm runs, plus 33 seeded faults and 29 bindings.
The carriers, transport and origin join approved 420 sites with 296
residual on each target. The wider session staging failures are
recorded separately in BLOCKERS.md.

The pre-fix sample also bypassed two guards in the number and escape
reader. For a truncated escape base_hex4_strict returns 65536 when
fewer than four digits remain. That sentinel cannot be a high surrogate.
For scale above 308 with nonzero significand, base_read_number reaches
the same range error on the reconstructed number. Its 32-byte buffer
holds all 20 significand digits, the exponent marker and up to ten
exponent digits. The final sample after the EOF fix has different
fault sites. mutation-survivors.tsv indexes the final trial table.


The policy sample also exposed an unobserved change in canonicalization
state. Flipping the left cursor comparison returned the right Boolean
for a direct match but created a completed request. The startup replay
now checks that the request serial remains zero and that no result
was published to the retry slot. Only the policy replay digest changed.

## Results

The full group command and npm run check exited zero. All 75 linked vectors matched.
The final mutation sample rejected 114 of 120 faults. Six equivalent
changes have a row each. Recomputing all input and trial digests
retained all ten samples. The linked session and stock control share
the same 195 failures, with 248 passes and 76 ignored. All 73 ordinary
origin tests and one separately selected ignored case passed on each
side. Host-engine passed 14 of 14. JavaScript carrier passed 9 and
failed 45 on both sides. The failure multisets match. Clean integration
remains false.
