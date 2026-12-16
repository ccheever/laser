# Storage response to the independent audit

The audit of 9103dc16d5 found gaps in the tests. It found no wrong
production result. The implementation stays unchanged. The seven rows
are unique across the port and match the pinned Rust line counts.
Four source files remain partial at rung 2 (1,240 lines). Three
Windows test files remain untouched at rung 0 (454 lines).

## Finding 1 — the shortest stale name

The first case in oracle/regressions/cache.jsonl is exactly `.stage`
at 3,601 seconds with readable metadata. The seven cases include
3,600 seconds, unavailable metadata, shorter names and longer matches
and mismatches. Five run on disk in oracle/walk_cases.rs. The test
creates a fresh entry for each implementation, sets its modification
time and compares removal by the Rust sweep and the K walk. The exact
3,600-second decision uses an injected age to avoid clock drift.
M8 keeps the first directory. The first Wasm assertion rejects it.

## Finding 2 — the kind-2 read limit

The two rows in oracle/regressions/confined.jsonl describe files of
1,048,576 and 1,048,577 bytes. The native test writes both, holds the
parent open, and compares the complete pinned local.rs read_app_at
body with the K step driver. The first returns identical bytes and
metadata length. The second returns `toolchain.app-invalid`,
`app.json must be within 1048576 bytes` and no remedy. A missing held
stat fails the test. The replay checks operations, transfer sizes,
close, result length, refusal tag and reason. Its one-byte EOF probe
uses the production read helper because a K fixed array tops out at
1 MiB. Native execution covers the actual buffer growth.

The explicit M4 control runs the oversized file first and fails its
assertion. Applying M4 in the source and running `./check.sh mutate`
also fails on the exact-fit case because the mutant requests an extra
byte. Neither check depends on reaching the Cargo test.

## Finding 3 — scratch space

The reviewer ran out of space during Wasm linking. The clean rerun
used the environment's scratch directories, node and wasm-ld. The
full check requires Wasm and propagates build failures. It removes
stale final evidence before starting and writes the new report only
after the main, edge and control checks agree.

## Other observations

* M10 now fails the first local replay assertion on the bytes of
  `https://` followed by FF. Eighteen cases pair valid and malformed
  input with both trust settings. The new native test checks Rust's
  decision, refusal code and the K reason. The small K joins remove
  the unused validation import when the source mutation deletes its
  sole consumer. The first attempt at this control had failed early
  with LSR0202 in the cache join. On fresh copies the unmodified
  mutate command passed and M8, M4 and M10 each failed assertion 1
  of the respective module.
* oracle/adapter/reviewed.json now pins overlay.py as well as the five
  generated Rust files. The negative control constructs a generator
  that calls K and returns the original Rust located body. The same
  pre-install check rejects it before compilation. Separate compiled
  probes test 45 skipped calls, 45 changed replies and 36 bindings
  that mask a changed K answer with a Rust fixture value. Those probes
  exercise ABI answers, including internal request codes. They do
  not exhaust all branches of the integrated adapter.
* Before extracting private bodies the checker verifies 36 Rust
  sources, both Cargo manifests and Cargo.lock against
  oracle/reference_inputs.json. A comment appended outside the
  extracted functions in a scratch cache.rs copy failed this check.
  Some private references still run as extracts. Stock Cargo tests
  exercise the actual crate.
* Full, harvest and bench write under `$CARGO_TARGET_DIR/xtc/storage`.
  The clean checkout test uses RUST_TREE with LANE_ROOT unset.
  An independent build with a nonexistent Rust tree reproduced the
  bindings and library byte for byte. The 14 base files matched
  snapshot 007. There is no stale private base copy.
* The fast sweeps used seed 1, two jobs and 40 faults for each file
  with new vectors. Cache refused 38, confined 39 and local 39.
  The first confined sweep also exposed short or stale completion
  handling and lock transfer. New tests reject those edits. The
  other 19 files retain their pinned results. The active total is
  330 refusals and six equivalent edits in 336 samples. Each
  equivalence is explained in mutation-survivors.tsv. The receipt
  check is `python3 -B oracle/collect_sweep.py`.
* The additional eight-case fixture calls lib.rs settle on a cache
  tree without an archive. It compares success or the full refusal
  with Rust and checks that xtc_admit_step ran in the overlay.
  It runs separately from the unmodified suites. Rust still decodes
  and validates Manifest, reads releases and performs host I/O.
  The public map conversions and native Windows gaps remain listed
  in coverage.csv and BLOCKERS.md.

## Repeatability on a warm target

After the first clean run, a second run reused the supplemental Rust
test binary because copying the pinned tree preserved its earlier
timestamps. The stock toolchain leg had 96 passes and an extra failure
in storage_audit_settle_without_archive. The fixture called
`Option::unwrap()` on the missing XTC_SETTLE variable. The checker
now refreshes the modification time of the disposable stock lib.rs
before Cargo runs. Its bytes stay identical. A separate assertion
rejects the supplemental test name in either unmodified inventory.
With the same Cargo target, the final run rebuilt the stock binary
and matched the initial clean run on all four test inventories.
Both toolchain legs passed 96 tests. Both CLI legs passed 166 and
failed the same fixture with identical diagnostics.

## Reproduction

Run `./check.sh audit` for the new native comparisons,
`./check.sh mutate` for the fast replay, `./check.sh full` for all stages and
`./check.sh bench` for the timing and RSS pairs. The full command
checks three K builds and Wasm on the original 462 cases and the
additional 27 vectors. It also runs the three new helper tests, 100
main mutations, 12 edge mutations and the three audit mutations.
See [the report](REPORT.md) for the actual suite results and the
remaining qualification blockers, [evidence](evidence.json) for
commands and counts, and [the baseline](baseline.json) for raw pairs.
