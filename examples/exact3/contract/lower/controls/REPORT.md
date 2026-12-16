# Contract lower controls

The controls group owns nine Rust source files, 3,279 assigned lines.
All nine are complete at rung 3. No rows remain at rung 0, 1 or 2.
The coverage ledger counts only these files and excludes 2,009 K
implementation lines, oracle and adapter
scaffolding, generated bindings, the dependency snapshots and all
other groups from the Rust totals.

## Reproduce

Use the pinned environment, set RUST_TREE to the reference checkout and
run `bash check.sh` from controls. Run `bash check.sh k-only` without
RUST_TREE for the committed K replay and `bash check.sh bench` for the
timing workload. The full script writes the fresh evidence and captures
under `$CARGO_TARGET_DIR/lower_controls`. The checked-in evidence.json
records commands, compiler output, hashes, host, timing pairs and counts.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Rust 1.100.1,
  Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. The reference
  tree is a checkout copy without Git metadata. Its revision comes
  from the lane pin. All Cargo builds used offline and locked mode.
* Lean verified the native group library with 4,349 of 6,938 sites
  certified. 2,589 checks remain. No claim of full formal verification.
* 49,762 vectors comprising 209 public picker inputs and 49,553 private
  operation packets. All 6,239 tests passed on native optimized,
  ASan/UBSan, Pilot and wasm32. Native FFI independently matched every
  private packet. A joined ClControls library and slot fixture passed
  on all three native test arms.
* The seeded differential checked 10,001,034 calls across nine entries
  and all 1,112,064 Unicode scalars for whitespace classification.
  The two malformed class arms produced the original panic and six
  higher-priority guard cases suppressed it.
* The stock lower suite passed 205 tests. Its three full-width cases
  were ignored by default and passed separately on the observer and
  adapted binaries. All 25 exact-core-eval tests passed through K.
  The two stock traces recorded 1,120,242 and 125 calls respectively.
  Eight additional probes reached 41 operations. All 41 separate
  early returns produced observable differences from Rust.
* Wrong blame handles were detected at all 96 literal diagnostic sites.
  All 38 wrong operation selectors and the picker wildcard change were
  refused by the negative three-arm build. The seed 41 sweep of 18 files
  refused 52 of 54 faults. The equivalent changes in shapes and fields
  are documented in mutation-survivors.tsv. Five sweeps were refreshed.
  Thirteen unchanged file and replay pairs retain their recorded pins
  in oracle/mutations.json.
* The media acceptance benchmark alternated seven optimized pairs,
  each 800,000 calls. The medians were 12.739 ms for Rust and 5.318 ms
  for K including the FFI call. Combined peak RSS was 48,312 KiB.
  These timings apply only to the media predicate.
* npm run check passed, including 22 budget tests and 2,238 references
  in 328 LLP documents with zero errors and zero unchecked references.

## Clean checkout

The Linux x86-64 K-only run used git archive 429553402d with RUST_TREE
unset and isolated target and compiler caches. The full run used archive
f7cb8eff1f with the same code, vectors and tests plus the sweep records.
All 56,564 tracked files in each archive matched the corresponding Git
blobs after the runs.
The Wasm driver invokes 98 exports to keep the argument list short on
macOS. No macOS arm64 host was available for execution.

## Ownership and limitations

Only control policy is replaced. The caller still owns syntax,
class and theme producers, plan expression compilation, symbol validation
for tips, job lifetime and publication. See README.md for the typed
packet contract. The adapter can copy subtrees and prepare more class
lookups than the policy consumes. Coverage is differential evidence for
the observed and constructed decisions. It does not imply exhaustive
input coverage, unchecked wire safety or autonomous K lowering of the
other modules.

## Blocker outside controls

The unmodified root assembly at 549c1a092f, rechecked at f851a0f087,
refused different vendor/color/common.lsrk copies in groups and
warnings_content.
An exploratory join selecting the shared color snapshot exposed a
duplicate MOTION_VELOCITY_WINDOW in graphics and groups. All 29 controls
vendor files match the parent snapshot. A separate diagnostic assembly
without warnings_content and graphics checked 410 files with zero
diagnostics. This does not clear the root build. Only the lead and
the sibling writers can align the manifests. No controls source file
waits on this change.

## Failed checks and corrections

The development sequence and error output are preserved in research.md
and BLOCKERS.md. The key failures were a missing Rust linkage path,
capture type inference and trace interleaving, K LSR0107, LSR0002 and
LSR0202, a 733/735 shape replay, 128 mismatched authored/composed
handles, a relative vector filename and Cargo status lines read as JSON.
The pre-audit generator also needed a separate FFI rlib and two fixed
descriptor names. Sourcing check.sh directly gave the wrong driver path.
The first archive check was stopped for extra boundary coverage. See
research.md for the errors and corrections. Intentionally refused
faults and expected bypass failures have separate counts. git diff
--check flags the separator of the empty third column on 34,424 TSV
records. It passes for all files other than that TSV.
