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
dependencies in scratch/cargo. The adapter uses ordinary Rust to construct typed records.
It assembles the unmodified Rust types, Engine calls and
remaining comparisons around the K policies. It bypasses the original
Outcome and Report implementations and TOML decoder. The take adapter performs only K-requested
revision, apply and acknowledgement operations.

K uses base_toml_sorted and a traversal of the 13-word events. K owns field IDs, token encoding, refusal on malformed containers, step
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

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Set K_PIN to the compiler revision.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 006 supplies the unchanged base files.

Each check runs refresh.py against the checkout's shared base directory.
For a standalone copy, set EXACT3_BASE_K to that directory. Each check
rebuilds the string Debug escape intervals for every Unicode scalar and
compares them to K. The generated examples link the emitted static library
and compare it with the unmodified Rust crate before the overlay runs.
The overlay also injects early returns one entry at a time. The trace must
diverge or an original assertion must fail. See evidence.json for the
individual probes. Generated data and compiler bindings are excluded
from the following counts.

## Scaffolding

| Source | Lines |
|---|---:|
| Rust oracle and generator, excluding bench | 351 |
| Benchmark | 44 |
| Rust adapter | 422 |
| Python adapter including embedded Rust | 165 |
| Python harness and replay | 253 |
| Wasm runner | 11 |
| K replay and private checks | 110 |

## Recorded run

Compiler 91ed8193ec878057442a32463ff2c33e4a7b57be
and rustc 1.100.1 (20ddd0171 2026-11-25) ran on macOS-27.0.1-arm64-arm-64bit.
The Rust reference was fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The check replayed 286 Rust vectors and
5 private cases through all three test arms
and Wasm. All 38 hand-selected faults were refused.
The negative controls detected 4 adapter bypasses.

| Generated comparison | Inputs |
|---|---:|
| slice_document | 1,000,007 |
