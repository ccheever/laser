# Engine slice

Interface plan at the Exact3 pin. See coverage.csv for the implemented subset.
The caller lends UTF-8 and output storage for a call. The engine owns its
capabilities, turns and publications. Only an ordinary return publishes a report.

| Rust | K boundary | Owner |
|---|---|---|
| Construction::{Source, Delivered} | slice_admit modes 1, 2 | K selects steps |
| Outcome (name, awaits, holds, fails, failed), wrong | slice_wrong, slice_message | K checks ordered failure pairs and writes diagnostics |
| Report.0, failures | slice_message with nonzero index | K numbers the admitted steps |
| run, run_for, run_presented, run_delivered | slice_next with construction, implementation and presentation options | K sequences requests, host supplies file and Engine completions |

Run `./check.sh` and `./check.sh bench` from here. Cargo needs the pinned
dependencies available offline. The adapter uses ordinary Rust to construct typed records.
It assembles the unmodified Rust types, Engine calls and
remaining comparisons around the K policies. It bypasses the original
Outcome and Report implementations and TOML decoder. The take adapter performs only K-requested
revision, apply and acknowledgement operations.

K uses base_toml_sorted and a traversal of the 16-word events. K owns field IDs, token encoding, refusal on malformed containers, step
admission, conditional requests, verdict counts, observed versus pending
revision decisions, site extent, relative turns, the label table and report
text. K checks
UTF-8 names, rebinds tickets and resolves the first label by byte order. The
adapter maps tokens to Step fields and Rust enums. The Rust driver still
retains the opaque capability bank and file map, snapshot application,
event posting, observation collection and event error formatting. K
orders cancellations, compares ordered observations and released work,
checks UTF-8 source ranges and tests read membership. Caller-owned buffers grow on -1.
A parse refusal returns -2 and discards uncommitted records. No Rust test
is changed. The K reader also returns -3 for short event or text storage. The adapter retries with larger buffers. Public TOML errors still differ from Rust.

The two counts in a label
table are its published entry count and UTF-8 byte count. Rebinding
changes a ticket in place. A failed insertion publishes neither count.

The validated event tree introduced in base 006 now comes from 007.
The differential checks the projection, including overflowing floating
values and invalid extensions. The typed Step conversion and the generic
Engine capability bank remain Rust code. The dependent worker suite runs
one test at a time because a wall-clock assertion can fail under load.

## Field transport

The overlay uses field handles for Outcome names, expectations, failure
sites and explanations. Equal single sites share an identity after K
compares bounded byte windows. K selects the status, formats the report
and copies or quotes each piece via slice_part. The TOML input, typed
event graph, packed list of handles and report index still have u32
limits. The engine and typed conversion boundaries remain partial.

The loan length is a u32. Empty text stays empty. The template contains
only grammar bytes and nine-byte handles beginning with @. The grammar
has no literal @. The adapter scans the template once and never rescans
expanded data. It lends up to four bytes first and up to 65,536 bytes
thereafter, ending at a UTF-8 boundary. For quoted pieces it removes the
two temporary framing quotes. K already wrote the outer pair.

The normal check exercises multi-window text, including a four-byte
scalar, escapes and handle-shaped data. For the separate 64-bit probe,
set out to the absolute directory containing the generated ABI after
the full check. Run one probe at a time with room for both input and
output. The commands and result are recorded in oracle/large.json.

    LANE_ABI="$out/slice.rs" rustc --edition=2021 -O oracle/large.rs -Lnative="$out" -lstatic=slice -o "$out/large"
    "$out/large"

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Set K_PIN to the compiler revision and EXACT3_PIN to the Rust workspace revision.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 007 supplies the vendored base files.

Each check runs refresh.py against the checkout's shared base directory.
For a standalone copy, set EXACT3_BASE_K to that directory. Each check
rebuilds the string Debug escape intervals for every Unicode scalar and
compares them to K. The generated examples link the emitted static library
and compare it with the unmodified Rust crate before the overlay runs.
The overlay also injects early returns one entry at a time. The trace must
diverge or an original assertion must fail. See evidence.json for the
individual probes. Generated data and compiler bindings are excluded
from the following counts.

Use separate CARGO_TARGET_DIR values for simultaneous checks of
different packages. Cargo can replace a dependency while rustdoc from
another workspace still needs it. The drivers leave the checkout unchanged. They print the path of each
new report under \`$CARGO_TARGET_DIR/exact3-proofs/slice/\`. The committed
\`evidence.json\` and \`bench.json\` record the reviewed run. Without
CARGO_TARGET_DIR the driver creates a private temporary directory.
The K-only path needs no rustc or reference tree.

To check runtime entry coverage, set CARGO_TARGET_DIR and run
`python3 -B oracle/trace.py`. The probe instruments a disposable Wasm
copy, runs all committed tests, and fails if a local implementation
function was never entered. The release build has no instrumentation.

The full check runs fixed cases, generated comparisons, integration
and mutation checks before linking the Wasm suite. A failed link still
fails the command and leaves the earlier evidence available. K-only
builds require both native and Wasm output.

For each changed implementation, run the probe from this directory.

    kmutate FILE.lsrk --root . --jobs 2 --seed 1 --max 40 --fast 'python3 -B oracle/fast.py' --run 'python3 -B oracle/replay.py'

The first failing fixed case stops the fast replay. Unresolved samples
go to the full Wasm replay. The named list in oracle/mutations.tsv uses
the same fast probe with a three-arm fallback. The driver checks its
compiler, joined suite and input hashes before reusing oracle/faults.json.
Remove that file in a disposable copy to force a fresh named run.
oracle/sweep-inputs.json records the original compiler and replay inputs
for the independent samples. The check verifies the recorded digest,
each sampled source and its raw TSV. Older samples retain their original
join and compiler provenance.

The raw runs predate some guard tests. In oracle/rechecks.tsv each
surviving change is paired with the test that subsequently caught it or
a reference to mutation-survivors.tsv. A repeated operator can occur at
several positions on one line. Each matching position was checked.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and generator, excluding bench | 444 |
| Benchmark | 44 |
| Rust adapter | 498 |
| Python adapter including embedded Rust | 226 |
| Python harness, replay and entry probe | 477 |
| Wasm runners | 27 |
| K replay and private checks | 339 |

## Recorded run

Compiler 3214567e49a7c269f30b969994aa3e2fde1541a2
and rustc 1.100.1 (20ddd0171 2026-11-25) ran on macOS-27.0.1-arm64-arm-64bit.
The Rust reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The check replayed 290 Rust vectors and
21 private cases through all three test arms
and Wasm. All 42 hand-selected faults were refused.
The separate kmutate runs refused 173 of 227 changes initially.
Follow-up tests caught 51 more. The remaining 3 are equivalent.
The negative controls detected 4 early returns and the same number of stock-body substitutions.

| Generated comparison | Inputs |
|---|---:|
| slice_document | 1,000,013 |

The mutation samples for outcome.lsrk and slice_parts.lsrk used the compiler above.
The unchanged implementations retain their samples from
91ed8193ec878057442a32463ff2c33e4a7b57be. The full hand-selected
mutation suite ran with the current compiler.
