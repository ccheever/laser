# Response to the diagnostics audit

The audit (`AUDIT.md` at the lane root, verdict VERIFIED WITH GAPS)
reran this group at laser `7ed7c602a` under compiler `91ed8193`. This
work began at compiler `335a4d45` (update 6), and the final run is at
`3214567e` (update 7), the compiler `$K_PIN` names when this was
committed. Every count below comes from `evidence.json` of the run named
at the end.

## F1: an artifact of 4 GiB or more trapped

What changed. `at_artifact` takes the file in one u32 digest loan, so K
now refuses a larger file with a value instead of trapping.
`at_artifact_credit` (process.lsrk) returns 1 up to 4,294,967,295
bytes and otherwise writes `artifact exceeds the 4294967295-byte digest
limit`. The adapter asks it about the file's metadata before reading,
and again about the bytes actually read. The result is
`Failure::Internal` with that text. The limit is in README.md
(Limits) and in the `lib.rs` row of coverage.csv.

Checks. `test_at_artifact_limit` (oracle/misuse.lsrk) covers
4,294,967,295, 4,294,967,296 and 4,294,967,297, plus a one-byte-short
message window. The full-size stage (`oracle/adapter/limits.py`, run by
`./check.sh`) creates sparse files of 65,536, 2^32−1, 2^32 and 2^32+1
bytes and calls the overlaid `artifact`. The first two return Rust's
answer: the byte count, the path, and a revision equal to what `sha2`
computes over the same bytes. The last two return the refusal.

## F2: 1.5 GB of child output trapped

What changed. Child output no longer enters any K loan. Modes 40–42
take `[program, argv, status, launch error or null, success]` and
reply `[rank, segments]`: literal text, or stream 1 (stdout), 2 (stderr)
or 3 (stdout trimmed). The adapter (`oracle/adapter/pieces.rs`) reads
each stream in windows of at most 2^28 bytes. Within each window:

- `at_lossy_cut` picks the cut. A cut comes before a byte that is not
  a continuation byte, or after three continuation bytes, so no UTF‑8
  sequence or maximal invalid prefix crosses it.
- `at_lossy` decodes the piece.
- `at_trim_count` counts whitespace at each end of the stream across
  pieces.
- `at_gone_step` scans the assembled message for kill(1)'s refusal, and
  `at_gone` settles terminate's rank.

Rust only copies bytes, in K's order. Mode 65 (the qualification's
missing envelope) replies with segments in the same way for stderr. No
limit is left on child output.

Checks.
- K replay (`oracle/run_tests.lsrk`): the 9 Rust `run`/`sdk_tool`
  vectors and 7 terminate cases are assembled as the adapter assembles
  them. There are tests on both sides of every guard of the four piece
  functions, and a test that every cut of an awkward byte stream
  decodes to the whole.
- Generated: 1,000,000 seeded inputs each for `pieces`, `trim`, `gone`
  and `run`. Piece sizes run from 4 to 12 bytes and the byte alphabet
  sits at every UTF‑8 boundary. Each is compared with
  `String::from_utf8_lossy`, `str::trim`, `str::contains`, and
  `run`'s format string copied verbatim.
- Full size (`limits.py`, through the overlaid `run`): stdout of
  2^28−16 and 2^28+1 bytes; stderr and stdout of 2^28+1 bytes on a
  failing child; stdout of 1,500,000,000 bytes, the audited input. Each
  equals `String::from_utf8_lossy(...).trim()`, or Rust's refusal text,
  over the same bytes.

Found while closing F2 (R12). The qualification-envelope decoder takes
four u32 tape cells per byte. An envelope above 1,073,741,822 bytes
would have trapped. `at_decode_credit` now refuses it with `qualification
envelope exceeds the 1073741822-byte decode limit`, before each decode
attempt and before the typed mode 52 call. `test_at_decode_credit_bounds`
tests 1,073,741,822, 1,073,741,823 and u64::MAX. The limit is in
README.md and the `lib.rs` row.

## F3 (M9): artifact size unchecked above 128 bytes

`artifact_repeat` Rust vectors at 65,535 and 65,536 bytes replay in K.
The verify stage's negative control `artifact_wrap` seeds M9
(`data.len&0xffff`) and requires an assertion to fail. The full-size
stage compares sizes up to 2^32−1.

## F4: argc 0 panicked in the adapter

`main` now passes `original.get(1..).unwrap_or_default()`, which is
Rust's `skip(1)`. `commands.py` starts both the unmodified binary and
the overlaid binary with an empty argv (`posix_spawn` with `argv =
{NULL}`) and requires the same exit code, stdout (elapsed time
normalised) and stderr. That makes 34 stream comparisons in all.

## F5: full mode always exited nonzero

The final gate (`integration_gate` in oracle/check.py) passes when:

- every integration suite ran, and
- each failing test also fails on the unmodified Rust control, with
  the same refusal text.

Otherwise it exits nonzero and lists the differences. The Swift ceiling
fails on both, so `./check.sh` exits 0 when all else holds. The gate's
record is `rung3.gate` in evidence.json.

## F6: an adapter `parse_app_target` returning Rust's answer survived

The overlay's failure, lib and `--bin` tests now link traced bindings
(`overlay.traced`). Each K entry appends the calling test's name and the
entry to a trace, with the mode for `at_diagnostics`. `oracle/trace.json`
lists, for each of the 12 tests that reach this group's K, the entries
the test must reach. `adapter/trace.py` fails when one is missing. It
then seeds two bypasses into the overlaid `main.rs`:

- the audit's seed B, the original `parse_app_target`;
- the whole original `main.rs`.

Each seed passes all 4 Rust tests, as the audit found. The trace refuses
both: seed B lacks `at_diagnostics:35`, and the whole-file seed lacks
modes 30 and 35. The library bypass probe now also covers the six
exports added here: `at_lossy_cut`, `at_trim_count`, `at_gone_step`,
`at_gone`, `at_decode_credit` and `at_artifact_credit`. With any one of
them disabled, the probe fails.

## M7: dropped refusal in `at_failure_list`

`test_at_failure_list_endpoints` (oracle/misuse.lsrk) tests message
spans and file ends at, and one past, the byte length and at 2^32+1. The
verify stage's `message_span` negative control seeds M7.

## kmutate on every implementation file

`oracle/mutate.py` runs `kmutate FILE --max 40 --seed 1 --timeout 60` on
each of the 15 implementation files. Each copy is joined and built for
Wasm with Lean, then replayed against the committed vectors and tests.
The first sweep left 21 survivors in 9 files. Each now has a Rust vector
or a K test:

- **cli.lsrk 50, 86 ×2**: a leaf longer than its window; terminal
  envelopes whose `lines` is missing, an object or text
  (`guard_tests.lsrk`).
- **compile.lsrk 25**: `\r` in the typed compiler message (Rust vector).
- **compile.lsrk 55**: an empty id and an empty message (Rust vector).
- **compile.lsrk 96**: every compile and list vector now also requires
  each shorter output window to return `OP_BAD` (`typed.py`).
- **api.lsrk 7**: scratch and tape windows exactly at, and one under,
  the documented sizes.
- **requests.lsrk 25, 73, 111**: build options missing one by one; the
  stage scan stopping at the end of the arguments; a five-letter
  completion kind and a four-letter one.
- **process.lsrk 41**: the raised limit cleared before the child request.
- **process.lsrk 86**: deleted, because it was dead code after F2
  (`at_diagnostics_trim`).
- **command.lsrk 166**: a non-text argument.
- **outcome.lsrk 14, 47**: `unqualified` as an object; a case whose name
  or error is not text (Rust vectors).
- **outcome.lsrk 35**: the case scan not reading the artifacts.
- **outcome.lsrk 61**: a warning-only envelope, whose exit code is 0
  because envelopes are not strict (Rust vector).
- **outcome.lsrk 62 ×2**: findings that are not a list.
- **decode.lsrk 54**: every short scratch window asks for growth.
- **schema.lsrk 154**: `["edit"]` as an action (Rust decoder vector).

The second sweep's per-file counts are in `evidence.json`
(`rung2.kmutate`). `mutation-survivors.tsv` explains every remaining
survivor.

A second sample with seed 2 (another 40 faults per file, chosen
independently) found nine more survivors. Seven needed vectors or tests:

- **api.lsrk 21, 27**: an empty request tuple, and a finished-stage
  request missing its second cell (`test_at_guard_tuple_arity`).
- **host.lsrk 39**: only the qualification's child request names the
  suite argument; its envelope requests name argument 0
  (`test_at_guard_qualification_handles`).
- **requests.lsrk 94**: a terminal envelope whose `lines` is an object
  or missing prints nothing, as Rust's `as_array()` gives `None`
  (`test_at_guard_terminal_lines`).
- **process.lsrk 97**: a run tuple missing its launch error or its
  success row (`test_at_guard_run_arity`).
- **command.lsrk 41 ×2**: app names with a dot, a version, a tab, a
  quote and a line break (five Rust vectors).
- **schema.lsrk 234**: `if tag!=0` guarded a read that the next line
  made unreachable. The kind check now comes first, and the guard is
  gone.

Three are the same program, and `mutation-survivors.tsv` says why:
decode.lsrk 32, wire.lsrk 44 and wire.lsrk 55. The rerun's counts are in
`mutation-seed2.tsv`: 596 faults, 591 refused, 2 timed out (counted as
refused, because a fault that never finishes cannot pass), and 3
explained.

## Other changes the steer asked for

- `check.sh` takes LASER, K_PIN, EXACT3_PIN, RUST_TREE, CARGO_TARGET_DIR
  and LASER_CACHE_DIR from the environment and names no lane or
  absolute path. Neither does any script it calls (`grep` for `LANE`,
  `k-port` and `/Users` finds nothing). The K builds with no Rust tree:
  `./check.sh build` needs only the committed sources, and `unicode.lsrk`
  is committed.
- `verify.published` (R13) prints the snapshot each vendored base file
  equals and fails unless it is the newest (006). Op and diag copies are
  compared with `cli/op` and `diag`. `$KPORT/STALE-BASE.tsv` lists
  nothing for this directory.
- Host workarounds on macOS 27, recorded in `evidence.json`
  (`host_workaround`) and BLOCKERS.md:
  - The native K arms run with `CLANG_NO_DEFAULT_CONFIG=1` and the 26.5
    SDK, because Homebrew clang's config selects the 27.2 SDK, which
    lld 21 cannot read.
  - The sanitizer arm uses `/usr/bin/clang`, but only when a probe shows
    that the ASan runtime of the clang on PATH hangs at start. Homebrew
    LLVM 21's does.

## The run

`./check.sh` at laser `3211b7981` (merged to `origin/port/exact3`
`03cc74283` with no change to this directory), compiler `3214567e`,
Exact3 `fa6a2bcc`, rustc 1.100.1, macOS 27.0.1 arm64. It took 42
minutes, printed `All stages hold.` and exited 0. The counts:

- Vendored files: all base copies equal snapshot 006; op and diag
  equal `cli/op` and `diag`.
- Release build with Lean: 1,835 of 2,780 sites approved, 945 with
  run-time checks.
- Three-arm replay (native -O3, ASan/UBSan, Pilot): 950 of 950. That
  includes the 675 Rust reference vectors.
- Wasm with Lean: 4,405 of 5,847 sites approved; 950 of 950 replayed.
- Generated comparisons: 16 checks of 1,000,000 inputs each, all
  matched.
- Targeted controls: 33 seeded source faults, each failing at least one
  assertion. Codec controls: 8 kinds, 93 failing assertions. Decoder
  control: 390 vectors, 372 refused.
- Integration with K overlaid:
  - failure and lib tests: 9 passed;
  - `--bin`: 4 passed;
  - exact-session-ios pool and exchange: 26 passed;
  - exact-macos: 128 passed, 77 ignored;
  - the full `exact-apple-tool` lib: 424 passed, 43 ignored and 1
    failed. The failure is the ratchet test refused with "Swift has
    23066 lines, ceiling 23000". It fails the same way on unmodified
    Rust, so the gate records no difference.
- CLI streams and exit codes: 34 of 34. Full-size limits: 9 of 9
  (above). Trace: 12 tests reach their K entries, and both bypass seeds
  are refused. Label plans: 6 of 6 on three arms. Adapter early
  returns: 25 refused.
- kmutate seed 1: 596 faults over 15 files, all refused.
  `mutation-seed2.tsv` (seed 2): 591 refused, 2 timed out and 3
  explained.
