# Contract lower controls

The controls group owns nine Rust source files, 3,279 assigned lines.
All nine are complete at rung 3. No rows remain at rung 0, 1 or 2. The coverage ledger counts only these
files and excludes 1,998 K implementation lines, oracle and adapter
scaffolding, generated bindings, the dependency snapshots and all
other groups from the Rust totals.

## Reproduce

Source lane-env.sh and run bash check.sh in the controls group. Use
bash check.sh k-only for the committed K replay and bash check.sh bench
for the timing workload. The main run used harvest mode to record the
vectors. A second fresh harvest matched both the private count and bytes.
I ran the supplemental checks as separate steps while developing the
driver. The default script includes those steps. The data in evidence.json
identifies the host, hashes, compiler output, raw timings and test counts.

* Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f, Rust 1.100.1,
  Laser 335a4d4504eec71fe52b2eec6c4cfcbad0c7b039. The reference
  tree is a checkout copy without Git metadata. Its revision comes
  from the lane pin. All Cargo builds used offline and locked mode.
* Lean verified the native group library with 4,344 of 6,925 sites
  certified. 2,581 checks remain. No claim of full formal verification.
* 49,754 vectors comprising 209 public picker inputs and 49,545 private
  operation packets. All 6,236 batches passed on native optimized,
  ASan/UBSan, Pilot and wasm32. Native FFI independently matched every
  private packet. A joined ClControls library and slot fixture passed
  on all three native test arms.
* The stock lower suite passed 205 tests. Its three full-width cases
  were ignored by default and passed separately on the observer and
  adapted binaries. All 25 exact-core-eval tests passed through K.
  The two stock traces recorded 1,120,242 and 125 calls respectively.
  Seven supplemental probes reached 40 operations and blocking each
  one separately failed the probes in 40 of 40 runs.
* Wrong blame handles were detected at all 96 literal diagnostic sites.
  All 38 wrong operation selectors and the picker wildcard change were
  refused by the negative three-arm build. The seed 41 sweep of 18 files
  refused 53 of 54 faults. The sole survivor changes < to <= after
  the equality case already returned, as recorded in mutation-survivors.tsv.
* The media acceptance benchmark alternated seven optimized pairs,
  each 800,000 calls. The medians were 10.466 ms for Rust and 5.163 ms
  for K including the FFI call. Combined peak RSS was 49,164 KiB.
  The trial gives no integrated throughput or memory advantage claim.
* npm run check passed, including 22 budget tests and 2,238 references
  in 328 LLP documents with zero errors and zero unchecked references.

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

At 549c1a092f the unmodified root assembly refused different
vendor/color/common.lsrk copies in groups and warnings_content.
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
All were corrected before the final comparison. Intentionally refused
faults and expected bypass failures have separate counts. git diff
--check flags the separator of the empty third column on 34,424 TSV
records. It passes for all files other than that TSV.
