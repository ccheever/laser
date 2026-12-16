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

## Reproduction

Use the environment described in [PORTING](../../../PORTING.md), the pinned Rust
toolchain, an offline Cargo cache, Python 3, Node and kmutate. Run `./check.sh`
for differential and integrated evidence, `./check.sh --group` for the group
stage and `./check.sh bench` for the excerpt604 baseline. The baseline alternates
the order of nine pairs of 2,000 checked calls and records elapsed nanoseconds
and Rust allocator calls and bytes for each arm. Compare paired medians.

For a K-only build, stage [shared.lsrk](../shared.lsrk), fields, text and number
from [vendor/base](../vendor/base) and the three render modules as siblings.
Run `"$LASER" build diff.lsrk --release --lean --static-lib libdiff.a` and
repeat for excerpt and cap. The Wasm join uses shared, fields, text, number,
excerpt, cap and diff in that order.

The lead's [oracle](../oracle) supplies the existing vector harvest, native
sweep, Wasm driver, bench and replays. Its Rust drivers total 664 lines.
The [adapter](../oracle/adapter) has 109 lines of Rust and 122 of Python.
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

The additional group harness has 192 Rust lines, 274 Python lines and 120
K test lines. The group integration driver has 148 Python lines. It reuses
the lead's adapter on a disposable tree, retains every Cargo failure and
runs cases left after an abort by exact name. The full check exits nonzero
when either suite fails. `$WORK` means `$CARGO_TARGET_DIR/contract-check`,
`$CASES` means its cases directory and `$CLI` is this group's parent.
