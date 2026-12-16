# Response to the diagnostics audits

## Second audit (REFUTED, laser `aa4e82d68`, compiler `3214567e`)

The second audit (`AUDIT.md` at the lane root) reran the post-cutoff
changes from a clean copy. Its verdict was REFUTED: the default check
stopped at the publication stage, and the new size checks refused
inputs that Rust answers. This section covers each point it raised, and
the fleet-wide items of `$KPORT/WORKAROUNDS.md` ("What 31 reviews found
most often", and "Mutation sweeps"). The final run is at the end of this
section. The response to the first audit follows it, unchanged except
where marked.

### F1: the default check stopped on mismatched op copies

The cli/op owner had changed three files: a `references` flag on
`op_commands`, mode 17 in `op_envelope`, and the `OpBinding` and
`OpSelection` records. `vendor/op/diag.lsrk`, `envelope.lsrk` and
`records.lsrk` were copied again from `cli/op`. The only caller here
(`outcome.lsrk`) uses `op_envelope` mode 0, which these changes do not
alter, so no caller needed a change.

`verify.published` compares by content. It now passes: every op file
equals `cli/op`, and every base file equals snapshot 007, the newest
(they equal 006 too). `vendor/diag/revision.lsrk` is gone, because
nothing calls `dg_revision` any more (see below).

### Verdict (R12): size checks refused where Rust answers

- **Artifacts answer at any size.** The 4 GiB refusal is gone. K now
  hashes in pieces:
  - `at_digest_step` takes whole 64-byte blocks. The adapter reads
    windows of 2^28 bytes.
  - `at_artifact` takes the final short window, pads, finishes the
    SHA-256 and writes the path, size and revision.
  - The state is ten u32 cells: the hash words XOR the initial words,
    then the byte count, so a zeroed state is fresh.
  - Checks:
    - K tests: `test_at_digest_known` (empty input, "abc"),
      `test_at_digest_pieces` (every length 0 to 200, cut at 64, 128
      and 192 bytes, equal to one window), `test_at_digest_guards` (both
      sides of every guard, and the count carrying past 2^32).
    - Rust vectors at 55, 56, 63, 64, 119, 120, 127, 128, 65,535 and
      65,536 bytes, each replayed with windows of 64, 128 and 4,096 and
      as one window.
    - A generated check: 1,000,000 files against sha2.
    - The full-size stage: sparse files of 2^28−1, 2^28, 2^28+1, 2^32−1,
      2^32 and 2^32+1 bytes, with data written at each window edge, all
      equal to sha2.
- **A `Failure` message of any length is constructed as Rust constructs
  it.** `capture` validates and copies it through `at_failure_new` in
  windows cut by `at_lossy_cut`.
- **Three limits remain, so `lib.rs` and `failure.rs` are now
  `partial`.** Each is named in README.md (Limits) and in the row. Each
  has a K test on both sides:
  - a qualification envelope above 1,073,741,822 bytes (`at_decode_credit`);
  - a diagnostic message above that size (`at_text_credit`, replacing
    the message);
  - an envelope whose text or tuple exceeds it (`at_text_credit`; an
    `Internal` envelope).

  All three come from the u32 tape of the tuple reader: four cells per
  byte, plus four. The full-size stage shows an envelope at 1,073,741,823
  bytes refused, and one at 4,097 bytes rendered. Lifting these needs a
  streaming JSON reader and envelope text kept in Rust storage, as child
  output already is.
- **Growth below the binding's own limit (fleet item 3).**
  - Decoder scratch no longer doubles past the tape limit. K's
    `at_decode_grow` doubles up to 1,073,741,822, then gives one past it
    so the credit refuses. `test_at_decode_grow_bounds` covers both sides.
  - Every other doubling loop (`grow` in bridge.rs) stops at `u32::MAX`.
- **Memory.** The auditor noted peaks of 3 × 2^28 bytes per piece and 4 ×
  cap + 4 u32 cells. They are unchanged and linear in the input. The
  artifact now holds one 2^28-byte window instead of the whole file.

### libdiag.a digest differed (30ff021d… against 73010df8…)

The archive records the SDK it was built against (`LC_BUILD_VERSION`
minos and sdk). A cold build with an empty cache, under the check's
26.5 SDK, gives the same digest as the cached build. The same source
under the default clang configuration (27.2 SDK) gives another digest.
`evidence.json` now records `archive_sdk` next to `archive_sha256`.
[inferred] The auditor's archive came from the other SDK; the
compiler and bindings digests matched.

### Fleet item 1: R9 for every adapter entry

`oracle/adapter/entries.py` generates the entry list from the
unmodified Rust: each function of lib.rs, failure.rs and main.rs that
the overlay replaces, 32 in all. One build gives every adapter entry
its unmodified Rust body behind a switch (`DIAG_RUST_SEED`). The entry
needs four things to compile: renamed parameters, the original imports
inside the block, and the original private helpers (`target`, `USAGE`)
in a side module.

The driver (`entries.rs`) runs each lib.rs and failure.rs entry in a
thread named after it, under traced bindings. A seed is refused when
its thread reaches K differently from the unseeded run. For main.rs the
traces are the four binary tests and one run of the binary.

Results:
- 28 entries are refused: each one whose body is not Rust's own.
- Four entries are listed as `identical`: `tool_command`,
  `Failure::finding`, `Failure::outcome` and `From<Failure> for String`.
  Their adapter body is the Rust body, up to parameter names and `Self`,
  and each only calls other entries, which are refused.
- `bypass.py` (each K export disabled) now bounds every probe run. A
  disabled `at_lossy_cut` had left the new piecewise capture waiting
  forever; capture now asserts progress, and a run that never answers
  counts as refused.

### Fleet items 2, 6 and 7, and the mutation sweeps

- **Item 2:** vendored files are accepted by content against the newest
  snapshot (above).
- **Items 6 and the sweep rules:**
  - Sweeps are recorded in `mutation-record.tsv`, one row per file and
    seed. The identity hash covers the mutated file, the replayed
    vectors and tests, `order`, the sweep scripts, every vendored file
    joined, the compiler pin, the seed and `--max`.
  - `./check.sh` reuses a row whose identity holds and sweeps only files
    whose identity changed.
  - kmutate runs with `--fast` (the same replay built without Lean;
    Lean only removes checks it proves, so both fail alike), 40 faults
    and two jobs.
  - Every file was swept again in this round: the op re-vendor and the
    new tests changed every file's identity.
  - The seed-2 sample of the first round (`mutation-seed2.tsv`) was
    recorded under the old scheme, so it is not carried forward. Its
    findings stay fixed by the tests listed below.
- **Item 7:** the gate compares failures with the stock control's by
  test name (unchanged since the first round).

### The run of the second round

`./check.sh` at laser `8c367efc1`. Since then this directory has
changed only in documentation and `mutation-record.tsv`, and a merge
of `origin/port/exact3` changed nothing here, in `cli/op` or in the
base snapshots. Compiler `3214567e`, Exact3 `fa6a2bcc`, rustc 1.100.1, macOS
27.0.1 arm64. The run took 89 minutes, printed `All stages hold.` and
exited 0. The counts, from `evidence.json`:

- **Vendored files:** every op file equals `cli/op`; every base file
  equals snapshot 007.
- **Release build with Lean:** 1,863 of 2,834 sites approved, 971
  checked at run time. The archive is `39bf9d2c…`, built against the
  26.5 SDK.
- **Three-arm replay:** 962 of 962, including 683 recorded Rust and decoder vectors.
- **Wasm with Lean:** 4,664 of 6,215 sites approved; 962 of 962
  replayed.
- **Generated:** 17 checks of 1,000,000 inputs each, `digest` among
  them, all matched.
- **Targeted controls:** 35 seeded source faults, each failing at least
  one assertion. Codec controls: 93 failing assertions. Decoder control:
  372 of 390 vectors refused.
- **Integration with K overlaid:**
  - failure and lib tests: 9 passed;
  - `--bin`: 4 passed;
  - exact-session-ios: 26 passed;
  - exact-macos: 128 passed, 77 ignored;
  - full Apple library: 424 passed, 43 ignored, 1 failed. The failure is
    the Swift ceiling ratchet, which fails the same way on the unmodified
    Rust, so the gate finds no difference.
- **Command line:** 34 of 34 stream and exit-code comparisons.
- **Full-size limits:** 14 of 14 cases:
  - 5 captures, matched;
  - 7 artifacts up to 2^32+1 bytes, matched;
  - envelope 4,097, matched;
  - envelope 1,073,741,823, refused at the stated limit.
- **R9:**
  - Trace: 12 tests reach their K entries, and 2 audit seeds are refused.
  - K exports disabled one at a time: 27 of 27 refused, none timed out.
  - Adapter entries given their Rust body: 28 of 32 refused, 4
    identical to Rust.
- **Label plans:** 6 of 6 on three arms. The joined 225-source graph
  approved 7,772 of 12,484 sites.
- **kmutate seed 1** (`mutation-record.tsv`): 596 faults over 15 files,
  all refused. Two of them were refused by the 60-second timeout.

## First audit (VERIFIED WITH GAPS, laser `7ed7c602a`, compiler `91ed8193`)

### F1: an artifact of 4 GiB or more trapped

Superseded in the second round: artifacts are now hashed in pieces
and answer at any size; `at_artifact_credit` is gone.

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

### F2: 1.5 GB of child output trapped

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

### F3 (M9): artifact size unchecked above 128 bytes

`artifact_repeat` Rust vectors at 65,535 and 65,536 bytes replay in K.
The verify stage's negative control `artifact_wrap` seeds M9
(`data.len&0xffff`) and requires an assertion to fail. The full-size
stage compares sizes up to 2^32−1.

### F4: argc 0 panicked in the adapter

`main` now passes `original.get(1..).unwrap_or_default()`, which is
Rust's `skip(1)`. `commands.py` starts both the unmodified binary and
the overlaid binary with an empty argv (`posix_spawn` with `argv =
{NULL}`) and requires the same exit code, stdout (elapsed time
normalised) and stderr. That makes 34 stream comparisons in all.

### F5: full mode always exited nonzero

The final gate (`integration_gate` in oracle/check.py) passes when:

- every integration suite ran, and
- each failing test also fails on the unmodified Rust control, with
  the same refusal text.

Otherwise it exits nonzero and lists the differences. The Swift ceiling
fails on both, so `./check.sh` exits 0 when all else holds. The gate's
record is `rung3.gate` in evidence.json.

### F6: an adapter `parse_app_target` returning Rust's answer survived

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

### M7: dropped refusal in `at_failure_list`

`test_at_failure_list_endpoints` (oracle/misuse.lsrk) tests message
spans and file ends at, and one past, the byte length and at 2^32+1. The
verify stage's `message_span` negative control seeds M7.

### kmutate on every implementation file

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

### Other changes the steer asked for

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

### The run of the first round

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
