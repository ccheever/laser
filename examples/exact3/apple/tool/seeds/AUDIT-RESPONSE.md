# Seed audit response

The independent audit of 549c1a092f confirmed four files at rung 2.
[Coverage](coverage.csv) keeps that scope. The coordinator assigns rung 4.
[Evidence](evidence.json) records the actual hosts, tools, checks and counts.

## G1 · What the wave replays prove

The two unmodified host suites make their own Swift edits. Neither calls
the production seed registry. The old proxy guessed which inputs and
edits it had seen. [The new proxy](oracle/wave.py) checks the file name,
position and SHA-256 for every live observation against a fixed trace.
A missing, reordered or different compiler input fails the run. K receives
the recorded before bytes and explicit patch rows. Its result must be
identical to the Rust test's input before the real Swift compiler runs.

[The call map](oracle/wave-calls.json) links the 49 literal replacement
operands to observations. The oracle extracts them from the Rust tests
and applies each exactly once with its original replacement limit.
One repeated operand takes two anchored K edits. Across 210 observations
there are 47 distinct edited pairs with 50 hunks and 42 distinct unchanged
pairs. [Portable replay](oracle/wave_vectors.py) checks all 89 pairs on
three native arms and Wasm. The live test also compares the entire ordered
trace. Swift compilation, simulator behavior and UIKit remain macOS checks.

## G2 · M3 fails by assertion

[The exact-fit case](oracle/audit.lsrk) loans the precise length of
`unknown W1 Apple Swift seed "unknown"` and then one byte less. With
the auditor's greater-or-equal change the new test returned false on
both native executables and Pilot. [The fault runner](oracle/faults.py)
requires this named assertion and successful execution, with no
exhausted fuel. The adapter checks that every growth request increases
capacity. [The staging runner](oracle/local.py) gives each executable
90 seconds. The original unknown-seed fixture remains in the suite.

## G3 · Boundaries and mutation coverage

M2 now has a four-byte fast-path case with the high bit in the last
position. M4 checks transitions in Rust Debug escaping. Both mutations
must fail their own K assertions. The same runner seeds M1, M5–M8,
M10 and M11 and eleven additional faults. M9 cannot underflow because a
matched range lies within the source.

The per-file sweep runs kmutate with the default 40-site sample, or
every available site for a smaller file. [The copied-tree runner](oracle/mutant.py)
rejoins K in that copy and replays a digest-checked subset of the
committed Rust vectors plus protocol and boundary tests on Wasm. The
literal table has no token candidates and gets a targeted name change.
The final seven files have 209 sampled faults, 199 refusals and ten
equivalent changes. [The survivor list](mutation-survivors.tsv) also
explains M9 and a redundant parent check from the earlier stage sweep.
Any new survivor, timeout or failed unchanged control stops the check.

## G4 · Generated inputs

[The additional generator](oracle/generated.rs) builds one million
edited registries with zero to four patches, UTF-8, empty names, multiple
files, mixed flags and periodic or near-periodic needles. It compares
both contiguous and paged results with the original optimized Rust
module, including public error bytes, membership and distinct sorted
files. The original million single-patch examples and million raw UTF-8
inputs remain. A million paths exercise the first transition of each
staging entry against the Rust path and registry predicates. This covers
open, skip, progress and publication. Seventeen real filesystem scenarios
compare full outcomes in ordinary and forced-paging modes.

## G5 · Repeated prefix

[The matcher](patch.lsrk) now uses Two-Way search for anchors longer
than 16 bytes that fit in the current window. It computes both maximal
suffixes, retains periodic overlap and advances past complete matches.
Short anchors have a constant bound on comparison length. The
[release comparison](bench.json) measures the auditor's three all-a
sources with a final b in the anchor. Median K times were 0.27, 1.36
and 2.74 ms for 256 KiB, 1 MiB and 2 MiB. The largest Rust median was
1.45 ms on this host. Each arm had to produce the same zero-match
error. Rust is still faster. A needle larger than the maximum search
loan takes a separate segmented comparison with a worse time bound.

## G6 · Large inputs

The old encoder could unwrap an invalid length and the read loop could
refuse a representable final block. The new encoder checks both field
and frame sizes. K uses [paged queries](paged.lsrk) and [paged patch
jobs](wide.lsrk) when one loan cannot represent the values. It selects
rows, validates text, counts matches, orders buffer moves and emits
diagnostic fragments. The stage job preserves every byte after its
initial window and uses the same K operations for the patch. The host
supplies windows, performs requested memory moves and runs filesystem
calls. No fallback calls Rust's patch logic.

Before the fix the last-block growth test failed. The new direct tests
cross 2^32 in the read cursor, the match position, replacement length
and write job. They also cover EOF and a further byte, invalid UTF-8,
diagnostics, unchanged output and publication. Tiny-window differential
tests force split anchors and scalar boundaries. The [native size check](oracle/large.rs)
also used a real 4 GiB retired name, a source of 4,294,967,302 bytes
with the match beyond u32::MAX and a sparse file of 4,294,967,297
bytes. Membership, distinct files, the restored patch result and the
90-byte refusal matched Rust exactly. [The run](large.json) peaked
at 12,887,719,936 bytes of RSS. Run `./check.sh large` separately on
a 64-bit host with sufficient memory. Individual K loans and host
path arguments retain the shared u32 ABI. The paged operations carry byte positions in u64.

## G7 · Distinguishable outcomes

Run `./check.sh replay` for the portable gate. It writes independent
evidence in the work directory and returns zero after the replay,
generated comparisons, bypasses, staging and mutation checks pass.
`./check.sh` also runs integration. [The status check](oracle/results.py)
returns 3 for a named unavailable simulator or the same isolated Swift
ceiling failure in both implementations. Another reported integration
failure returns 4. Earlier build or correctness errors stop the checker.
The full evidence retains the failing test and its output. No suite has
been filtered to raise a rung.

## Reproduction

Source the tool environment and set RUST_TREE to the pinned Exact3 tree.
Run `./check.sh build` without RUST_TREE to test the independent K build.
The check takes tools and trees from the environment. Cargo uses locked
offline dependencies in scratch. The base text copy is checked against
the highest numbered snapshot, currently 007. The Update 7 runner
requires every named test entry to be complete. Each invocation already
named one K file. There was no previously ignored second argument.

Two runs with distinct working trees exposed a Cargo cache collision.
Both cached exact-engine-carrier archives retained the first checkout's
manifest directory. The second checkout's resident Canvas fixture tried
to combine both exact-canvas paths. The checker preserved the failure
and returned 4. The original and adapted Cargo workspace commands now
share a target directory private to their scratch checkout. No test or
lockfile was changed.
The exact failed test passed 1/1 on the previously affected checkout
after isolation. Each rebuilt archive contained only its own root.
