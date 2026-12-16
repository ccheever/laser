# Capture audit response

The review confirmed three partial rows at rung 2. They remain partial.
The changes cover the five findings, the replay capacity limit and the
length conversion in parse_frames. The Unix temporary filename probes
also found two differences outside the original review.

## F1 · Reproduce the check from an integrated clone

The baseline failed after the mutation challenge with
`AssertionError: mutation inputs changed`. The two shared drivers had
changed since the earlier sweep. The current manifest pins the integrated
check.py and group.py, the actual fixed replay and sweep scripts, the
compiler, vendored code, joined source, generated tests, vectors, sample
and each module's selected test unit. The full command verifies these
inputs before invoking Cargo. A deliberately stale copy of the group.py
pin must identify that file. Independent replay and challenge commands
exercise behavior without consulting these hashes.

The sample uses `oracle/sweep.sh` with seed 1186, four faults per changed
unit, two jobs, focused replay first and full replay for survivors. The
new stream tests check a non-digit and the effect of an eleventh integer
on caller scratch while more bytes are pending. Both edits had survived
the first sample. The operations sweep also missed the upper bound
on the corpus ID. The session test now accepts 13, rejects 14 and
checks the state after refusal. One browser mutation changes an unreachable error
guard inside a nested value after full JSON validation. Its reasoning
is in mutation-survivors.tsv.

## F2 · Python 3.9

The previous startup error was `TypeError: zip() takes no keyword arguments`.
The witness count is now checked explicitly before pairing lists with
plain zip. All 39 group and shared oracle Python sources parsed with the
Python 3.9 grammar under Python 3.12.3. The executing host is Linux.
Darwin and the 3.9.6 interpreter were unavailable for a runtime check.

## F3 · Negative scroll height

The Rust recorder now emits `0,0,0,0,0,-2147483648`, zero and minus one
in cases 415–417. Rust reports `seed 7: invalid box size or scroll extent`
for both negative values. Removing the scroll-height check now fails
415 and 417 under native O3, ASan/UBSan and Pilot. The permanent
`scroll height` mutation uses case 415.

## F4 · Byte comparisons and production stack

Fixed replay checks each of the 32 key bytes in a development row and
each of the 32 digest bytes in held-out drift. The startup test accepts
a CRLF-terminated match and rejects a same-length mismatch and both
length errors. The paired header test checks three independent changes
in each file and the matching pair. The challenge forces the row,
observation and drift comparisons to accept mismatches.

`env -u RUST_TREE ./check.sh build` builds both production targets. The
full command and `./check.sh joined` run production Wasm with the default
stack. Both read 19,000 rows and issue 14 requests, covering the nested
buffers in rows, documents and flow. Only fixed Wasm replay uses a 1 MiB
stack. The fixture reader needs RUST_TREE. An earlier attempt to run
the joined probe without that variable reached Node and failed with
`ERR_INVALID_ARG_TYPE`. Build-only mode now has a separate command.

## F5 · Rotation suffixes

The new fixed cases 418 and 419 reject a space after `hour` and
`hourx`. Both failed when the length test changed to a lower bound,
on all three replay arms. Exact `hour` still succeeds. The native
generator also tries these suffixes and numeric suffixes. The permanent
`hour length` challenge uses case 418.

## Replay capacity and wide fields

Cases 433 and 434 are accepted frames with 1,500 text rectangles and
1,200 column rectangles with a port. Both failed under the old replay
limits. The test scratch now holds 8,192 words and 32,768 output bytes.

The adapter groups fields into bounded batches. K parses larger fields
in 64 KiB windows with 64-bit diagnostic offsets. The native comparison
uses one million generated lines again at widths from one to nineteen,
including splits inside Unicode. Long accepted and rejected fields also
exercise the real adapter threshold. The 4 GiB test streams the bytes
from a reused buffer and compares the frame with a shorter equivalent
Rust input. It does not allocate a single 4 GiB Rust string. Whole paired
files, JSON messages and render buffers retain separate u32 limits.

## Additional Unix path result

Rust preserves invalid UTF-8 bytes in a filename and ignores trailing
dot components when replacing its extension. Both new tests failed on
all three arms before the correction. K now computes the temporary name
from Unix bytes. Rust passes them through OsStrExt. The diagnostic
compares seven names with Path::with_extension and replaces a file with
a non-UTF-8 name inside its scratch directory.

## R9 and live coverage

The diagnostic binary arms a counter after the expected result has been
computed. It also watches for entry into the corresponding Rust original.
The skip probes select one entry at runtime. For each entry a separate
rustc build selects a discard branch at compile time. It calls K, returns
the original result and must fail the armed stock entry check. Each
build uses the Cargo artifact paths from locked offline JSON output.
A separate source check pins the installed forwarding code. The locked
Cargo suites use the original tests without these instrumentation hooks.

The reference has no Cargo dependent exercising captures. Parity
exercises shared page code. Live measurements and the original rotation
environment still need Chrome 156.0.8078.4 and Ahem. The synthetic peer
checks protocol and storage only. REPORT.md gives the original suite
failure, timings and remaining ownership limits.

## Verification

The full command ran from clean local clones at 2b2aadc80a and
faafd9176a. The latter supplies the committed evidence and records
each discard build. Both runs regenerated 487 records, passed 526
tests per target, rejected 52 targeted changes and verified 55
refusals and one equivalent guard in the 56 sampled changes.
All 27 skip probes and 27 discard probes were refused. The two
runs matched on all 28 synthetic files and 362 requests. The separate
rotation test passed with 608 synthetic documents in 30 batches.

Both locked suites reproduced Cargo exit 101 and the same eight-row
paragraph-edge discrepancy. Corpus had 304 passes, one failure and
130 ignored tests. Parity had 161 passes and 39 ignored tests. The
paired comparison passed and rung3.passed remains false.
