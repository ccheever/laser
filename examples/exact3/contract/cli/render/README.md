# Contract report rendering

These modules implement the report operations from the pinned Contract CLI.
The [group plan](../PLAN.md) fixes the ABI. The Rust tests remain the oracle.

| Rust item | K counterpart | State and publication |
|---|---|---|
| `diff::unified` | [cli_unified](diff.lsrk) | K indexes LF-inclusive lines, builds three-line anchor chains in occurrence order, selects changes, groups hunks and writes the diff. Two u64 cells report required scratch words and output bytes. |
| `diff::Change` and `emit` (private) | `CliChange`, `cli_change`, `cli_emit_lines` | K owns the four-word change rows, context signs and missing-newline markers. |
| `excerpt::excerpt` | [cli_excerpt](excerpt.lsrk) | K skips absent locations and chooses a read after an overlay miss. The host lends the path and performs requested I/O. |
| `excerpt::excerpt_with` (crate-visible) | `cli_excerpt` | Phase 0 starts. Reply -4 requests one overlay lookup. Resume at 2 on a hit or 1 on a miss. Reply -5 requests disk bytes. Resume at 3 on success or 4 on failure. The caller retains the same file and span. |
| `excerpt::quoted` (private) | `cli_quoted` | K trims Unicode whitespace, translates byte columns, clips a 140-scalar window and aligns carets across tabs and byte order marks. A 1,024-byte loan suffices. |
| `excerpt::cap_diagnostics` | [cli_cap_diagnostics](cap.lsrk) | K validates packed keys, resolves hash collisions using Unix path components, filters duplicates, counts exemptions and selects original indices in order. The caller moves the selected error payloads. |

The caller lends disjoint initialized buffers and releases them after a synchronous
call. Each key has nine u32 words, with start/end pairs for UTF-8 ID, raw path
and UTF-8 message, and source ID, line and column between path and message.
Two maximum words denote an absent file. Lend one hash slot and one index per
input. Publish only a successful prefix. A short loan returns -1, malformed
input -2 and a diff size beyond u32 -3. Retry a short diff with the requested
scratch, then output capacity. A trap discards unpublished work.

## Segmented native calls

[wide.lsrk](wide.lsrk) extends the native adapter for fields, scratch
or output that need more than one loan. All three operations accept
zero-initialized, caller-owned state and resume synchronously. Each total
and cursor is u64. Windows start at the requested byte, even in the middle
of the previous window. The adapter normally uses 1 MiB windows. Neither
the window size nor the old -3 status limits the returned Rust value.

| Operation | State and effects |
|---|---|
| `cli_wide_quote` | 15 cells and the original 1,024-byte output loan. Supply text at cell 1 until a nonnegative answer. K validates all bytes, translates columns, computes the trimmed window and rereads the visible line. Lend at least four bytes unless at EOF. |
| `cli_wide_cap` | 11 cells. Supply rows 0 and 1, starting at offsets 2 and 3 in field 4, and the slot addressed by cell 5. These numbers denote state cells. K selects the bucket, verifies collisions across windows and advances the candidate. On reply 1 store the selected index from cell 10 plus one in the requested slot and retain that diagnostic. The first ID window includes up to 25 bytes. |
| `cli_wide_diff` | 46 cells. Cells 1 through 3 request before, after and path bytes. Cells 4 through 7 request four scratch words, initially zero. Apply the write described by cells 8 through 13, then append the returned output prefix. A reply of -1 completes the stream. Lend at least 128 output bytes and enough for one path window. |

These calls are internal continuations. Only the Rust adapter creates
their state. It lends stable data until completion and publishes no
partial result. Rust strings are valid UTF-8 at this boundary. Disk text
is arbitrary bytes. K checks it even after finding the selected line.
The original four Wasm exports keep the fixed v1 status conventions.

## Reproduction

Use the environment described in [PORTING](../../../PORTING.md), the pinned Rust
toolchain, an offline Cargo cache, Python 3, Node and kmutate. Run `./check.sh`
for differential and integrated evidence, `./check.sh --group` for the group
stage and `./check.sh bench` for the excerpt604 baseline. The baseline alternates
the order of nine pairs of 2,000 checked calls and records elapsed nanoseconds
and Rust allocator calls and bytes for each arm. Compare paired medians.

For a K-only build, stage [shared.lsrk](../shared.lsrk), fields, text and number
from [vendor/base](../vendor/base) and all four render modules as siblings.
Run `"$LASER" build diff.lsrk --release --lean --static-lib libdiff.a` and
repeat for excerpt, cap and wide. The Wasm join uses shared, fields, text, number,
excerpt, cap and diff in that order. The separate paged Wasm replay
imports wide directly and runs the same segmented K code.

The lead's [oracle](../oracle) supplies the existing vector harvest, native
sweep, Wasm driver, bench and replays. Its Rust drivers total 664 lines.
The lead's [adapter](../oracle/adapter) has 109 Rust and 122 Python lines.
[stage.py](oracle/stage.py) composes a scratch copy of that driver with
the group's [diff](oracle/adapter/diff.rs) and [excerpt](oracle/adapter/excerpt.rs)
adapters (253 Rust lines), extension vectors and mutation list. It links
the fourth library into the disposable Contract crate. No checkout of
the shared driver or the Rust reference is modified.
These are scaffolding. Parsing, formatting, compilation, CLI routing, stdin
and symbol production belong to other groups. Passing a test that never
calls a render operation cannot establish its replay by this adapter alone.

## Group fixtures

[fixtures.py](oracle/fixtures.py) assembles the test inputs in scratch.
[capture.rs](oracle/capture.rs) and [commands.rs](oracle/commands.rs) link the
unmodified Rust library and run the original CLI executable. The harness
checks a [digest for each case marker and vector](oracle/cases.sha256)
before embedding the complete bytes in K. Inspect the raw records in
`$CARGO_TARGET_DIR/contract-check/cases/cases_capture.log`. K compares the
actual contents, lengths, status and order. [format.lsrk](oracle/format.lsrk)
checks formatter output and publication. [editor.lsrk](oracle/editor.lsrk)
uses the lead's context operations to select saved and unsaved text.
The [study](research.md) describes the limits of this input replay.

The group fixture harness and evidence checks have 268 Rust lines, 554
Python lines and 265 K test lines. The additional adapter checks have
188 Rust and 325 Python lines, including the comparison tests. All counts
exclude generated files. `$WORK` means `$CARGO_TARGET_DIR/contract-check`,
`$CASES` means its cases directory and `$CLI` is this group's parent.

## What the check accepts

[inputs.py](oracle/inputs.py) checks each vendored base source against
the newest numbered snapshot by bytes. A saved mutation sample needs
the same compiler, Exact3 pin, complete K import closure, generated test
program, vectors and vendored base contents. [review.py](oracle/review.py)
checks the equivalence ledger. It also keys new samples on the actual
mutation command and tool. The cap and diff records identify the original
commit and the hashes of their unchanged inputs. Set `CLI_FRESH_MUTATIONS=1`
to request a fresh sample for each file at the coordinated freeze.

[flow.py](oracle/adapter/flow.py) discovers the adapter entries and builds
a separate scratch variant for each. The [probe](oracle/adapter/flow.rs)
shortens a completed native K result by one byte or one diagnostic
on both the ordinary and forced segmented paths. It
leaves I/O requests and retry codes intact. The unchanged adapter must
return exactly the shortened Rust result. A variant that returns the
original Rust answer must be caught both with zero and with one successful
K reply. The ordinary differential tests use the unmodified bindings.

[suites.py](oracle/adapter/suites.py) runs the original and adapted Cargo
suites on a disposable tree with one test worker per binary. After an
abort it lists the binary's tests and runs outstanding names in single-worker batches. Each side must
account for every test. The comparison rejects a new failure, abort or
ignore, a changed test inventory, a missing required case, an unsuccessful
dependent test or an unrelated command error. Matching stock failures
remain visible in the evidence. Only a green suite earns rung 3.
