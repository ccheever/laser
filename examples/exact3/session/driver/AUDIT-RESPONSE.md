# Hostless driver audit response

The assignment covers two files and 1,595 Rust lines. The implementation
remains partial at rung 2. The Rust test file remains replayed at rung 2.
The compiler used for the measurements and evidence is
3214567e49a7c269f30b969994aa3e2fde1541a2.

## F1. Linked build in a clean checkout

I reproduced the assertion in checks/oracle/stage.py on the Contract
test_steps.lsrk copy. The driver is confined to this group. I requested
the checks refresh in NOTES.md. In the meantime oracle/projection.py
copies checks into the private build graph and stages the current
Contract member there when the bytes differ. The checks stage still
compares every provider byte for byte. The adapter links checks, launch
and driver into one archive. The checks installer and the launch overlay
use that same archive. All three driver base files equal snapshot 007.

The shell entry point takes the compiler, Rust tree, target and caches
from the environment. The K-only run passed with RUST_TREE unset,
including 284 tests on each of the three Laser arms and in Node Wasm.

## F2. The caller must use the native result

The binding probes still check skips and substitutions. A second binary
now compiles the entire installed driver.rs with the deterministic host
in oracle/adapter/host.rs. The host lends typed replies and records
effects. It does not implement the driver. For each of 41 entries the
test records an ordinary adapter result, changes the native answer or
written state for that entry, and runs the same witness again. It checks
both reachability and a changed adapter observation. The entry lists
come from the adapter and have to match the probe and mutation tables.

I compiled both audit bypasses in scratch. The modified HTTP routine
kept the K call and returned a trimmed Rust format. The modified layout
routine kept the K call and recomputed the comparisons in Rust. Both
compiled. Each was rejected by the corresponding adapter observation
with an explicit ignored-answer error. This establishes a live path
per entry. It does not claim complete branch coverage of the host.

## F3. Cargo evidence

The comparison runs the real harvest and unfiltered packages twice.
It checks the original test file hash, the full driver roster, the
failure names and counts, and the 32 frozen session records. Cargo
status is separate from parity. The clean-clone comparison passed with
18 of 19 driver cases green in each run. Both trees recorded 427 passes
and 16 failures in session, and 114 passes and six failures in verify.
No failure names changed. See REPORT.md and evidence.json.

## F4. Large fields and refusals

I reduced the old 1,073,741,823-byte threshold to eight in scratch.
The eight-byte hint case failed on optimized, sanitized and interpreter
runs before the change. The committed big test now passes. The compact
path uses a single unbudgeted row on the shorter axis. The adapter uses
scalar-aligned pages for larger IDs and targets. K carries 64-bit row
costs, compares folded and raw bytes, rejects impossible length gaps,
and ranks ties across the table. The host never slices at a negative
writer result. Empty ID and source lists are tested separately.

The generic doubling loop and fallible u32 length cast are gone.
Bounded f64 and short HTTP writers receive their full output space.
Large HTTP lines and quoted fields stream. The driver pages step
arrays, comparisons, declared names, hint searches and clocks.
Settlement needs only the first 12 bytes to exclude a longer status.
A request body contributes only its presence to this diagnostic.
The published counts and window positions are 64-bit.

The fixed tests exercise counts through and beyond u32::MAX. The
generator uses five-byte UTF-8 pages for ranking and one to eleven
bytes for clocks. The host also tests real 65,536-byte transitions,
a split quoted scalar at 1 MiB, cancellation in long decimal exponents,
negative zero and invalid tails. These checks model the high counters
without allocating multi-gigabyte inputs. Memory exhaustion and the
quadratic cost of general edit distance remain practical limits.

## F5. Nonliteral byte comparisons

Both eq_at call sites agreed with the auditor. The generated tests
compare successful and unsuccessful lookups with Rust. The host now
also changes individual bytes around word and page boundaries. Quoting
is compared with Rust Debug for each Unicode scalar after an ASCII
letter, totaling 1,112,064 inputs.

## Other findings

The two empty-list message choices now go through ses_driver_empty.
The empty_lists test covers zero and nonzero for both selections.
The new host observes the change in released output. The malformed
source and single-point layout regressions cover two additional
mutations that the original suite accepted.

The mutation manifest no longer has a legacy mode. It records the pin
and hashes of the implementation, vendored and shared sources including
hits, state and stop tests, vectors, scripts including check.py,
seeds.py and compare.rs, rendered witnesses and results. Each fast
stage executes only Wasm witnesses reaching the implementation under
test. The fallback runs the three Laser arms. All ordinary replays
include every file's new edge cases. See mutation-survivors.tsv for
the five equivalence arguments. The final sweep rejected 275 of 280\nmutations. There were no timeouts.
