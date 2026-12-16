# Contract CLI manifest blockers

The figures are file sizes held below complete or replayed status. They
include the already ported portions. The five rows total 2,311 lines.
The examples live in examples/exact3/contract/cli/manifest/repro.

| Rust file | Lines | Capability still needed | Minimal K example |
|---|---:|---|---|
| src/manifest.rs | 929 | Resume reads against the compiler's live workspace policy and Directory handle. | manifest_policy.lsrk |
| src/manifest/schema.rs | 643 | Retain and query a dynamic schema with compiled regex patterns across calls. | schema_rule.lsrk |
| src/manifest/auth.rs | 386 | Resolve account uses and grants against the same live compiler graph as the consuming build. | auth_source.lsrk |
| src/strings.rs | 235 | Decode and publish tables across multiple byte loans without re-encoding a directory as one frame. | strings_frame.lsrk |
| tests/it/declared_source.rs | 118 | Run the driver and formatter end to end on declarations and imports. | declared_source.lsrk |

## Reproductions on 3214567e

Stage the examples alongside the lead's shared.lsrk, active_policy.lsrk,
source_table.lsrk and compile_call.lsrk in scratch. The command
`laser test manifest_policy.lsrk auth_source.lsrk declared_source.lsrk strings_frame.lsrk --json`
returned ok, four passed, no failed or rejected entries. These are
executable demonstrations of the boundary. The first, third and fifth
rows require other CLI groups to supply live inputs.

* A workspace with one byte left must lend one byte despite an eight
  byte file cap. Starting a new policy for this call breaks the budget.
  K schedules the reads and formats the result. The host still calls
  workspace_policy::read_app_bytes, canonicalize and filesystem metadata.
* The private schema tests use OnceLock, RawValue, rule lookup and
  regex::Regex. The command `laser check schema_rule.lsrk` rejects a
  borrowed field with the following diagnostic.

      schema_rule.lsrk: K line 3: public record fields require a fixed-width integer, float, bool or shared record

  This rules out a direct translation of the loan. The production K
  validator uses fixed offsets and the pinned schema. A dynamic owner
  could also use offsets in a persistent store. It would still need
  pattern compilation and matching for arbitrary schemas. K translates
  the expression and splits exclusions before the Rust regex call.
* Two source tables both resolve local span zero, to different files.
  The Rust caller supplies the File, Plan and span table and resolves
  paths in that specific Sources instance. K checks the account and
  secret requirements. The live grants inputs still come from Rust.
* Two GiB of invalid UTF-8 would require four GiB of hex before adding
  the envelope. The test checks the arithmetic without allocating that
  buffer. Output growth is capped at u32::MAX. Raw paths now retain their
  identity through ordering, reads and failed diagnostics. A multipart
  reader and result protocol are still needed for oversized payloads.
  This single-frame limit also applies to manifest JSON and the other
  entry calls. No claim is made for larger-than-loan inputs.
* A text compile starts at stage 12 and remains there without a File.
  The scheduler alone cannot produce a plan or format the input. All
  four tests still run as Rust controls.

## Friction on this compiler

The command `laser test short_match.lsrk --json` passed native and
ASan/UBSan but failed Pilot with
`Trap(Bounds { detail: "slice.eq_at(0, len=3) out of bounds (slice len=1)" })`.
K now checks the remaining length before testing a prefix. A consistent
false result on a short haystack would remove the repeated guard.

The first expanded strings sample reported 40 seeded, 36 refused, one
timeout and three survivors. Removing the arena push left the decoder
loop with no progress. The original cases also missed the difference
between a missing optional directory and another IO failure. An explicit
hex input and all three directory outcomes now run in the cheap replay.

A trial read_with_source_in bypass returned Ok and failed an unwrap
inside the probe. The assertion now tests for the expected error and
checks the diagnostic naming the discarded result.

## Earlier runs

The notes below retain failures from prior revisions. The current report
supersedes their counts and outstanding work.

## Friction

* A mutation of the grant suffix scan changed `end-=1` to `end-=0`.
  The original `while end>=5` then made no progress. The check now
  uses a counted loop and `let end=message.len-i`. A reverse counted
  range would express the suffix walk directly.
* The entry reader has to spell `b.tail(t.at(i).v).take(t.at(i).size)`
  at each use because slices cannot be returned. A checked borrowed
  result whose lifetime is that of b would simplify these projections.
* Python splitlines also splits on U+0085, U+2028 and U+2029. Those
  characters occur in the Swift label vectors. The transcript reader
  must split only on LF.

## Integration

Stock Cargo tests fail in the pinned workspace. Preserve the full failure
set, compare by name, and fail the gate for new failures.
The four declared_source cases require the compiler and formatter.
Their owner groups have not published a complete end-to-end K producer.

First audit output before the bounded loop and size helper
`40 seeded, 36 refused, 1 timed out, 3 SURVIVED`. All survivors
were in the name length overflow branch.

## Generated interop

The first adapter build exited 101 with `error: usage of an unsafe
extern block` and `error: usage of an unsafe block` (six errors in
generated bindings). Contract has #![forbid(unsafe_code)]. Compile
generated bindings into their own rlib like the lead. Keep the lint.

Second adapter build exited 101. The dependent could not find the
manifest_k library. Added the dependency directory to the wrapper.
The first full overlay ran 2,274 Contract passes with 117 failures.
The additional failure printed
`250 uses took 1.619961961s and 1000 took 7.611137718s: 4.7x for 4x the uses`.
Rerunning the unmodified growth binary passed all nine cases.

## Second and third runs

A fresh baseline with the scratch tree under CARGO_TARGET_DIR passed
2,274 and failed 117. The 24-method overlay reproduced every failure
and passed all 17 manifest and declared-source tests and all 19 dependent
tests. The additional stock failure compared to the first baseline was
`gallery::the_gallery_never_writes_over_the_apps_sources_nor_where_another_install_is_reached`.
The gallery fixture reports that it cannot reach its sources. The
first control build failed with `error[E0425]: cannot find type Value in
this scope`. Qualifying serde_json::Value fixed the control harness.

The context mutation changed `if not tmp.push(0): return CLI_MF_FULL`
to `if false: return CLI_MF_FULL` at line 44. That left a busy
`while tmp.len<d.len` loop in the mutant. The owner now uses a counted
loop. A fallible arena operation that appends N zeros would replace
both the loop and the per-byte capacity check.

## Expanded integration

The 28-method stock and adapter runs each exited 101. Each recorded
2,273 passes, 118 failures and four ignored Contract tests. Their
failure sets shared 117 names. See suite-failures.txt under the
manifest group for each failure and the first diagnostic.

The adapter alone failed the publication recovery test in the full
run. The inotify constructor in tests/preflight/regressions.rs:766
reported `Too many open files (os error 24)`. An isolated run of
the same binary passed. Stock alone failed the action inference test
in the full run. Running the adapter test by itself failed in 5.41s
at tests/it/action_related.rs:47 with
`action parameter inference did not terminate: some(a{i})`.
The earlier comparison is preserved in the prior revision.

The expanded control build reported
`No space left on device (os error 28)`. A retry after free space
returned passed all 28 use checks and rejected all 28 bypasses.

## Further friction

The context loop above needed a counted range to prevent a no-op push
mutation from hanging. The initial result was three seeded, two refused
and one timeout. Two further three-fault samples each reported two
refusals and one survivor. Skipping nested comparisons in schema.lsrk
and discarding an earlier read error in strings.lsrk needed more
specific inputs. The added cases compare dissimilar leaves under equal
keys and finish all file requests with a successful base table.
