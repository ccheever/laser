# Proof group handoff

The highest verified rung is 2. K owns the Lean term writers and their
worklists, including the checked, plain, component and sharing paths.
The integration adapter still needs Rust checked documents, compiler
passes and runtime support. No shipping sources or tests changed.

| Highest rung | Files | Rust lines | Status |
|---|---:|---:|---|
| 0 | 1 | 327 | shared_derives still requires compiler and runner replay |
| 1 | 0 | 0 | |
| 2 | 3 | 1,623 | Partial sources |
| 3 | 0 | 0 | Full suites failed |
| 4 | 0 | 0 | No independent review |

## Update 7: the lean::list seam (STEER)

The walk now uses the lead's `cli_list_begin`, `cli_list_request`
and `cli_list_supply` from shared/lean_list.lsrk for Rust's private
`list`. The functions are imported unchanged and cover all eight Rust
call sites: resource and placeholder arguments, statement bodies, send
and call arguments, handler arguments, element positionals and child
nodes. The walk owns its output through a `CliLeanEmitter` on an
`Arena[u8]` (shared/lean_emitter.lsrk). It copies the output into the
lent destination only on success. The turn's request on item `next`
selects the expression, statement or node writer. An item of another
writer is refused. The turn writes the brackets and separators. On a
failure inside open lists each turn discards its list, innermost first,
and the outermost turn's failure ID is the walk's result.

* No row was raised. src/lean.rs stays `partial` at rung 2. Rust
  still projects Checked, calls admission and check_all, loads sources
  and strings, and assembles CompileError. Those wait on the CompileCx,
  sources::Sources, CompileError and lean::Emitter seams, not on
  lean::list.
* Full check on 2dc75ef9db, compiler 3214567e. Lean verify approved
  932 sites with 161 residual. Native and Wasm builds approved 1,118
  with 247 residual. Lists add sites, so these counts are not
  comparable with Update 6. All 277 tests (275 replay and 2 selector)
  passed on native-o3, native-asan-ubsan and Pilot. The run made 1,172
  corpus comparisons, 168 checked inputs and 8 refusals, all matching,
  and all 176 Wasm vectors matched. The public comparison matched all
  2,596 results.
* R9 for the seam. Three seeded faults each failed as a wrong result
  in a completed run: skipping the turn's item or close call
  (`semantic_walk_list_skipped`, counter.0), dropping the turn it
  returned (`_list_replaced`, counter.0) and skipping the discard on a
  failure inside a statement list (`_discard_skipped`, refusal2.4). The
  kmutate sweep on walk.lsrk, the only proof K file edited, refused 3
  of 3. A first version let the walk dispatch by tag, so the turn's kind
  could not be observed. Its `i==0 -> true` mutant survived, and the
  request now selects the writer. A discard that is emulated without
  the call cannot be observed, because a failed walk publishes no bytes.
* Rung 3 still fails. Stock and adapted cargo test each give 1,892
  passed, 86 failed, 11 ignored and one aborted binary. The failure sets
  are identical. A stale index.lock in the persistent scratch copy had
  emptied its git index, which made icon_path_readers fail in both
  runs. suite.py now rebuilds a missing index.
* Cost. Pilot copies the caller's whole arena into each call of an
  imported function that edits it (BLOCKERS.md, repro/pilot_copy). Per
  fragment calls of the imported `cli_lean_append` took a two-case
  replay to 1,002 s. Cutting finished items out and supplying them took
  depth-true.0 to 188 s against 5.7 s before. The walk now writes
  ordinary text through a private `cli_proof_emit` that applies the same
  rule to the same record. It supplies an empty fragment to open each
  item, so only the turn crosses modules (NOTES.md, For the lead). The
  two-case replay takes 37 s, and the vectors check takes 2:28 against
  1:35 at the start of this session. Native time for the walk was not
  remeasured. The quoting benchmark does not cover it.

## Checks

* Lean approved 801 sites and retained 123 runtime checks in the
  standalone proof module. Both native and Wasm builds reported 931
  approvals and 196 residuals including imports. The separate native
  query archive reported 585 approvals and 362 residuals.
* All 259 Laser tests passed on optimized native, sanitized native
  and Pilot. All 172 Wasm document cases passed. The native sweep
  compared 1,172 successful answers with no mismatches. It excluded ten
  non-standalone inputs and four upstream admission errors.
* The mutation run refused 39 of 39 sampled faults. All 13 additional
  behavior changes produced test failures, one per implementation file.
* The public comparison matched 2,596 results byte for byte. These
  included 2,494 successes and 102 errors. This probe runs the source
  and file APIs over 324 inputs plus four missing-path calls.
* The repeated mixed-literal baseline took median 8.99 ms for Rust and
  13.55 ms for K per 10,000 owned results. K used a 962-byte reusable
  destination plus an owned copy of 418 bytes. Rust's string capacity
  was 484 bytes. See oracle/paired.txt and research.md.

## Failed checks and next step

The full check exits 1. The stock and adapted Cargo commands each
returned 101 with 1,892 observed passes, 86 named failures, 11 ignored
tests and one aborted binary. No named failure was unique to either
run. The counts include contract-difftest, which passed 98 cases,
failed four and ignored ten across its targets. The focused runs
each passed 11 of 13. Six of eight shared_derives tests passed.

The it binary reported “fatal runtime error: stack overflow, aborting”.
The separate shared_derives run exposed “left: 0, right: 1” at line 133
and “binding 0: CallLimit { pc: 19 }” at line 319. The other failed
contract targets were compile_cost, llp1248_wave1, pages, ported and
vnext. They reported an instruction budget overrun, a rejected module,
plan byte and omission differences, and runner refusals. The dependent
library failed three missing package cases involving @fixture/location
and @fixture/motion and one suggestion assertion, “not suggested without
existing block: caltrain: chooseScheme writes only none”.

The evidence records commands and named failures. The full logs live
under $CARGO_TARGET_DIR/proof in stock.log, adapt.log, stock-focused.log
and adapt-focused.log. The assigned tests exercise plans and the runner.
All twelve of their source inputs reached all four proof projections.
Completing their replay requires the driver, checked graph and runtime
producers. Rung 3 also requires passing unmodified suites. The lead
can use NOTES.md for the join and research.md for remaining ownership.

The repository check initially exceeded its 60-second budget during
reference validation. That step passed separately. After the builds
finished, npm run check passed in 20.48 seconds, including all 22 cap
tests and 2,122 references with zero errors.
