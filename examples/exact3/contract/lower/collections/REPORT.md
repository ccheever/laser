# Contract lowering collections

The group is partially integrated at Exact3 fa6a2bcc with Laser
9d7587d8 and Rust 1.100.1. The seven paths assigned to this group
contain 3,580 physical lines. A rung describes evidence for the
claimed behavior. A partial row's line count includes the remaining
Rust work.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 | 4 | 1,963 | Collection and origin partial, Work and row-kind tests replayed |
| 2 | 0 | 0 | |
| 1 | 0 | 0 | |
| 0 | 3 | 1,617 | Other integration suites awaiting full replay |

## Independent audit follow-up

[AUDIT-RESPONSE.md](AUDIT-RESPONSE.md) addresses F1–F7. The reviewer
found no semantic mismatch. The current driver validates vector arity
on Python 3.9-compatible interfaces and checks the shared base files
against published snapshots. The 19 K files all match snapshot 006.

## Seven checks

1. **Compiler** — The full check passed with Laser 9d7587d8 and rustc 1.100.1 (20ddd0171 2026-11-25).
2. **Portable checkout** — The Linux x86-64 run used git archive 6ea21c86a. All 69 archived group files kept their content, permissions and modification times. macOS arm64 and Python 3.9 were unavailable here.
3. **Standalone build** — With RUST_TREE and EXACT3_BASE unset the archive built the native library from committed K. Lean certified 1,051 of 1,659 sites.
4. **Runtime calls** — All 56 adapter entries returned from K. Each individual bypass produced a failing test.
5. **Rows** — wc -l gives 3,580 lines, two partial rows, two replayed and three untouched. Work is test-only. All seven paths are unique across the port.
6. **Refusals** — The check exercises checked arithmetic, malformed inputs, end-column ties, pointer depth, short buffers, maximum schemas, hash collisions, index growth and refusal order.
7. **Faults** — All 50 explicit changes caused named test failures. kmutate rejected 277 of 280 samples, two were equivalent and one timed out in a mutated binary search.

## Results

* The reference harness passed 51 tests with 169 parse and format
  calls and 139 distinct sources. The archive ran with LANE_ROOT
  and LANE unset. It produced 389 byte-identical Rust vectors.
* All 389 vectors and 32 private tests passed on native optimized,
  ASan/UBSan and Pilot builds. Wasm passed 421 of 421. Lean approved
  2,409 of 3,132 Wasm suite sites.
* Ten million seeded comparisons passed. Each entry received one
  million inputs. They covered reach lengths, GraphQL names, fetches,
  field pointers, duplicate declarations, draft insertion and lookup,
  read spans, theme measurements, aliases and numeric narrowing.
* The original lower suite passed 205 with three ignored. The eight
  Work replays and four binding tests also passed. The dependent
  exact-engine-origin suite passed 177 with two ignored. The two
  suites recorded 8,649 and 2,145 stage events, respectively.
* Per-case replay found 40 of 51 reaching a traced K stage. See
  oracle/reach.tsv. A case may supply several inputs.
* The parent 201-file aggregate built on integration 3b5476346.
  Lean approved 10,837 of 18,201 sites. The parent now includes
  the required numeric modules and removed the duplicate claims.
* npm run check passed, including 22 budget tests, the issue check
  and 1,840 reference checks across 299 LLP documents.
* The port diagnostic benchmark passed all nine alternating pairs.
  Medians for 50,000 calls were 2.356 ms in Rust and 4.297 ms through K.
  Joint peak child RSS was 10,752 KiB. See oracle/bench-9d7587d8.txt.
  The separate draft index run inserted 64,000 keys in 6.918 ms and
  checked every ID in reverse order afterward.

## Ownership and blockers

K owns the Work fixture, scheduling, count decisions, adverse scans,
repeated passes and admission controls. The bridge handles the timer
and forwards dependency requests. Work replay covers the helpers
in the test-only module. The dependency decoder and admission
counter still run in Rust.

1. Collection flow requires the checked Lowerer style session. The
   Rust bridge handles scope inference, class expansion, kernel theme
   binding, math and scale calls, dynamic style resolution and diagnostic
   formatting. K now controls alias choice, limits, narrowing and the
   nested-list depth scan. About 456 of 912 lines depend on this session.
2. Origin needs the entry job's shared expression and typed Plan
   builder through runtime admission and encoding. K controls argument
   requests, status result kind, order and frame choice, stable pointer
   validation and the finalizer request. The Rust side still owns typed
   storage, assembly, callback execution and envelope materialization.
   About 347 of 781 lines depend on this boundary.
3. Two cases in origin_lowering.rs need the action parser and type
   checker before lowering. One case in origin_set.rs only formats.
   Seven cases in served_lowering.rs stop in earlier validation and
   one only formats. Their bodies occupy 33 of 478, 4 of 157 and
   77 of 982 lines respectively.

The ordinary Plan writer landed at the latest merge. The initial
dependency probe stopped with `producer available, recheck plan`.
The writer takes a typed K Plan. The lowering job still has a Rust
Plan and lacks the shared expression builder. Separate probes now
check account and paged construction.

The seven missing producer probes in repro/ fail with LSR0102 as
expected. See the lane BLOCKERS.md for ranges and compiler diagnostics.
K now owns the draft and read indexes, ternary point aggregation
and the order of shorthand inset sides. The draft index may request
more storage, which the bridge supplies before retrying.

The integration branch now includes compiler update 4. A fresh
Rust-free build after the merge reproduced both archived K inputs
and the shared types byte for byte. Only bench mode gained a Cargo
release profile override for the macOS link. The ordinary check uses
debug Cargo artifacts. The 608 residual native sites retain their
runtime checks. Of these, 301 concern nonlinear or wrapping expressions,
278 lack certificates, 18 involve untracked fields and three involve
calls. All eight checker mismatches concern preconditions in the
shared base_shortest function. The Wasm suite retains 723 checks.

## Earlier failures and recovery

* An initial mutation removing the short-table guard timed out. A
  bound on the collision loop and a duplicate-key case fixed this.
  Oversized counter slices and gap constraints also needed tests.
* The first binding test for malformed field metadata reported
  `left: 4294967295, right: 5`. The path ABI returns CL_NONE for
  malformed rows. The assertion now checks u32::MAX. No upstream
  test or committed reference answer changed to accept that result.
* The first bypass run had 32 test failures and 21 missing calls with
  passing assertions. Ten existing tests distinguished those defaults.
  An additional refusal and output case covers the remaining eleven.
  The current gate requires an actual failure for each bypass.
* The first direct harness link reported
  `error[E0463]: can't find crate for contract_lower`. Cargo artifact
  lookup now includes proc-macro paths. A later attempt to reuse an
  old scratch artifact reported `extern location for contract_lower does not exist`.
  Regenerating the reference through Cargo fixed it.
* One queued reference build was stopped for the carrier expansion.
  It printed `Blocking waiting for file lock on build directory` and
  `unexpected exit -15 for cargo`. An early release build was also
  interrupted. Both the final full check and benchmark exited zero.
* An empty slice in a private test produced
  `[LSR1003] aliasing conflict on rows: cannot acquire Exclusive access while Shared lock (from 31655..31673) is active (Law 1)`.
  The probe reported `the command does not pass on the unchanged copy`.
  Borrowing the empty input from the immutable events fixed it.
* The original joined draft loop reported
  `Lean certify gate failed on collections (337 residual site(s)): function 96 failed Lean cutpoint check`.
  The extracted draft reproducer still reports
  `Lean certify gate failed on draft (25 residual site(s))`.
  The checked-in equality helper avoids the failure.
* The first mutation sample had nine survivors. A changed sample
  exposed two more. The tests now cover exact capacities, malformed
  caches, frames, key lengths and margin guards. oracle/mutations.tsv
  records the final sample.
* An archive run at 4a91675f6 reported
  `wasm32 Lean certify gate failed (2107/2795 sites Lean-certified)`
  in test_cl_col_port_capacity at the loop on line 4072. Extracting
  cl_col_short_buffers kept all 72 iterations. The lane BLOCKERS.md
  includes the reduced reproducer.
* During this audit a new test reported
  `[LSR1003] aliasing conflict on names`. Initializing the array
  before borrowing an empty slice fixed it. Another reported
  `FAIL test_cl_col_flow_edges` on all three engines. The key
  refusal (20) precedes the invalid option (26). The test now
  checks both outcomes with and without the key.
* The first 40-fault samples exposed missing assertions for mismatched
  span coordinates, invalid operations with short buffers, non-set
  key packing, column bounds and adjacent decoded path prefixes.
  The affected modules were resampled after adding the tests.
* The independent macOS rerun encountered
  `TypeError: zip() takes no keyword arguments` under Python 3.9.
  Explicit arity validation and positional zip replace strict zip.
* The first new seed timed out on a modified merge loop and another
  run stalled in a forced collision. A fixed run count and a bounded
  probe loop address those cases. A superseded actions run was
  stopped and repeated after the change. The final timeout changed
  `while lo<hi` to `while lo<=hi` and prevented binary search progress.
  The original loop terminates and the full replay passed.
