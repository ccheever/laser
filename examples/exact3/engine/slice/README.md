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
dependencies in scratch/cargo. The oracle contains 228 Rust
lines and the benchmark 44. The adapter uses 410 Rust lines and 137
Python lines. It assembles the unmodified Rust types, Engine calls and
remaining comparisons around the K policies. It bypasses the original
Outcome and Report implementations and TOML decoder. The take adapter performs only K-requested
revision, apply and acknowledgement operations.

K owns field IDs, token encoding, refusal on malformed containers, step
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
is changed. See research.md for unsupported input forms.

The driver in oracle/run.py is 195 lines. The Wasm runner is 11 lines.
The replay and private checks add 103 K lines. All counts exclude
generated bindings and generated vectors. The two counts in a label
table are its published entry count and UTF-8 byte count. Rebinding
changes a ticket in place. A failed insertion publishes neither count.

## Independent audit

Use the pinned compiler and Lean checker from LASER and LASER_LEAN_CHECK.
Set CARGO_TARGET_DIR and LASER_CACHE_DIR to writable output directories.
Set RUST_TREE to the pinned reference, with its dependencies available
offline to Cargo. Put llvm-ar on PATH if the system ar lacks rcsD.
Run ./check.sh k-only to build and verify K without the reference.
Run ./check.sh for the full audit and ./check.sh bench for the baseline.
The scratch copy is recreated for each Rust run. The Wasm test stack
is explicitly set to 1 MiB. Snapshot 002 supplies the unchanged base files.
