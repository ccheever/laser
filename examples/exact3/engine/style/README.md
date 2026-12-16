# Development style traces in K

This is an experimental partial port of exact-style. The [file ledger](coverage.csv)
distinguishes the tested portions from the remaining Rust work. The private
adapter bypasses all four original production modules. The engine, contract,
plan and style API types are still supplied by their Rust crates.

See the [audit response](AUDIT-RESPONSE.md) for the two reviews, fixes and regression cases.

## Interface

Names in the second column have the `es_` prefix. K takes UTF-8, plan bytes
and numeric snapshot observations. The caller lends storage until return.
The table owner retains the checked tape and typed omission cells and
releases them together. A failed installation publishes no table. The
caller drops a private result on an evaluation failure or trap.

| Rust public item | K operation and state owner |
| --- | --- |
| style_property | property searches the vendored schema ROM for exact matches, prop rejection and the three closest names using byte distance and a stable lexical tie break |
| StyleRead for CoreEngine, style_trace, style_trace_from | trace_start chooses whether to compile and requests snapshot and table reads. The engine owns the committed frame. |
| read_trace | site, context, origin, value, key, theme and links select owner, value, range, overlay and ancestor. Rust supplies row_json, source ranges and the typed output vector. |
| SelectionTable and Deref to contract::DevelopmentTable | install checks the envelope and rebuilds the location catalogue for contract. Rust holds the public target of Deref. |
| SelectionTable::read | install, parse and decode verify the SHA and install omitted records in an indexed tape |
| selection, token_selection | lookup and token select by row, tuple and darkness. A Rust OnceLock keeps a borrowed JSON view alive. |
| selection_program | program validates and extracts the byte array. program_error reports malformed values. The external Plan decoder constructs the evaluation object. |
| selection_reads | walk, reads and order decode instructions, manage pending derives and sort and deduplicate path indexes |
| omitted, omitted_counted | counted and omitted probe the installed index and charges visits including deferred failure and the test-only scan |
| selection::resolve (internal) | select, completion, code and resolve control the winner, guards, input type, read requests and diagnostic codes. Rust invokes eval_at and projects the requested return values. |

## Running

Use the pinned LASER, LASER_LEAN_CHECK, K_PIN (or LASER_PIN), Exact3
checkout in RUST_TREE, EXACT3_PIN and RUSTUP_TOOLCHAIN. Give each run
writable scratch in LASER_CACHE_DIR and CARGO_TARGET_DIR. The host needs
Python 3, Node, clang and llvm-ar or ar. Install Cargo dependencies in
the offline cache before running the Rust comparison.

On macOS 27.0.1 with Homebrew LLVM 21 first on PATH, the ASan arm of
`laser test` hangs at startup, and Homebrew lld cannot read the SDK's
library stubs when Apple clang drives it. This lane ran with a scratch
directory first on PATH holding `clang` linked to /usr/bin/clang and
`ld64.lld` linked to the Xcode toolchain's `ld` (see
[research](research.md)). Linux hosts need neither.

```sh
./check.sh
./check.sh bench
```

The normal run verifies the joined [K sources](order) with Lean for
native64 and wasm32, compares freshly recorded Rust output with the
committed vectors, checks three native arms, runs release Wasm in Node
and requires a failing native replay and a failing development Wasm
test for each directed mutation. MUTATION_JOBS
defaults to one. A fresh disposable copy of Exact3 links the native K
library. Each test group records successful returns through generated
bindings in its own directory. A recorded call proves execution of that
entry point. It says nothing about unvisited branches. File rungs apply
only to the exercised portions in [coverage.csv](coverage.csv).
Unexercised functions have build evidence only.

The full run includes `./check.sh generate`. This builds a release
example against stock Rust and the linked K library, compares seeded
inputs and reports per-operation counts. In integration the harness
makes each observed binding return early in a binary that used it.
Each run must fail after emitting the matching marker. This includes
bindings outside the vector example. The earlier ABI call must have
returned successfully to qualify as a witness.

The control also works per call site. Every `ffi::` call in the adapter
outside a `#[test]` function must be reached by some run. For each site,
the harness reruns a binary that reached it with `PORT_PROBE`. The probe
first zeroes the result at that site alone, then flips it (the low bit
of a status, or a bool). Some run that reached the site must then fail.
It can exit nonzero, time out, or, for the example runs, print
something other than what Rust printed. A site that answers in Rust
whatever K says therefore fails the check. Every adapter function must
also reach K through `ffi::` calls, directly or through other adapter
functions, or be listed with a reason in
[oracle/rust-paths.tsv](oracle/rust-paths.tsv). evidence.json records
the outcome for each site under `adapter_site_probes.by_site`.

Run `./check.sh build` with RUST_TREE unset for the independent K build.
The normal command writes `$CARGO_TARGET_DIR/port_style/evidence.json`.
The [committed evidence](evidence.json) is a reviewed copy. The build,
integrate and record modes use separate scratch outputs. The bench
leaves the evidence untouched. Use fresh scratch when changing pins.
Neither the reference nor this checkout receives generated files.

Integration covers exact-style, exact-engine-origin-development and the
session style fixtures. It compares ten complete mounted traces and
reruns the vector generator against K. The visit counter preserves the
last successful increment on a checked overflow. The adapter raises the
same panic after copying it out. Unchecked arithmetic wraps in K.

Known limits. Row lookup is linear. Each `selection(key)` call runs
es_lookup, which scans every row, while Rust's map lookup is
logarithmic. A caller that looks up every row of an N-row table
therefore costs O(N²) in K. The audit measured 64,000 lookups on 64,000
rows at 14.6 ms in Rust and 138 s in K, with the same answers. This is a
recorded performance debt (F3), not a wrong answer. The tape takes four
u32 words per payload byte, and K slices are indexed by u32, so the
adapter refuses a payload above about 1 GiB with "K slice length
exceeds u32" where Rust would parse it.

The 981 implementation lines exclude 4,586 vendored K lines, 663
adapter lines, 1,205 harness and driver lines, 648 K helper and test lines,
522 vector lines, 122 directed edits and the four-line shell wrapper.

NaN results are compared by class. Other floating results use exact
bits, including signed zeros. Serialized text is compared byte for byte.
See [research](research.md) for limits, [discovery reports](oracle/km)
for seeded edits and [raw samples](oracle/timing.txt) for the baseline.
