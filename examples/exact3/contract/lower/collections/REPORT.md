# Contract lowering collections

The group is partially integrated at Exact3 fa6a2bcc with Laser
2f0700f0 and Rust 1.100.1. The seven paths assigned to this group
contain 3,580 physical lines. A rung describes evidence for the
claimed behavior. A partial row's line count includes the remaining
Rust work.

| Highest rung | Paths | Rust lines | Scope |
|---|---:|---:|---|
| 3 | 4 | 1,963 | Collection and origin partial, Work and row-kind tests replayed |
| 2 | 0 | 0 | |
| 1 | 0 | 0 | |
| 0 | 3 | 1,617 | Other integration suites awaiting full replay |

## Seven audit steps

1. **Compiler** — The full check passed with Laser 2f0700f0 and rustc 1.100.1 (20ddd0171 2026-11-25). The silent findings for lower concern shared vendor files. There is no affected f32 arithmetic in this group.
2. **Portable checkout** — The driver passed on Linux x86-64 from git archive 85c4afc6d. All 67 archived group files kept their content, mode and modification time. macOS arm64 was unavailable.
3. **Standalone build** — With RUST_TREE and EXACT3_BASE unset the archive built the native library from committed K. Lean certified 1,014 of 1,577 sites.
4. **Runtime calls** — All 53 adapter entries returned from K, and each individual bypass caused a test failure. The original lower suite passed 205 and exact-engine-origin passed 177.
5. **Rows** — wc -l gives 3,580 lines, two partial rows, two replayed and three untouched. Work is test-only. The seven duplicate parent rows are listed for the lead.
6. **Refusals** — Ten new Rust vectors capture overflow near the Work limits. A binding test verifies restored panics and the maximum successful filter count. Added refusal precedence and capacity tests passed.
7. **Faults** — All 45 hand-seeded changes caused named test failures. kmutate rejected 274 of 280 samples across seven files with zero timeouts. Six equivalent changes are documented in mutation-survivors.tsv.

## Checks

* The reference harness passed 51 tests with 169 parse and format
  calls and 139 distinct sources. The archive ran with LANE_ROOT
  and LANE unset, using the reference checkout and the pinned tools.
  Scratch holds the build products and fresh evidence. The driver
  takes Rust library paths from Cargo JSON and measures peak child RSS
  in KiB on both platforms.
* All 389 Rust vectors and 19 private tests passed on native optimized,
  ASan/UBSan and Pilot builds. Wasm passed 408 of 408. Lean approved
  2,131 of 2,796 Wasm suite sites.
* Two seeded generators passed eight million comparisons. The first
  covered reach lengths, GraphQL names, fetches, field pointers and
  duplicate declarations. The second compared theme measurements,
  direct alias resolution and numeric narrowing. Each entry received
  one million inputs. See evidence.json and oracle/theme-evidence.json.
* The original lower suite ignored three cases and the dependent
  suite ignored two. The eight extra Work replays and four binding
  tests passed. The two suites recorded 8,649 and 2,145 stage
  events respectively, including the extra runs. No upstream case
  failed. The skipped cases are upstream full-width and session tests.
* Rerunning the four assigned test binaries one case at a time found 40
  of 51 reaching a traced K stage. The other eleven explain the three
  uncredited rows. See oracle/reach.tsv. This counts tests with any
  observed call, including tests with more than one input.
* npm run check passed, including 22 budget tests, issue checks and
  the LLP reference check. The group bench command passed nine pairs
  of 50,000 calls. Median elapsed time was 3.571 ms in Rust and
  7.955 ms through K. Joint peak child RSS was 11,520 KiB.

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

The six missing producer probes in repro/ fail with LSR0102 as
expected. See the lane BLOCKERS.md for ranges and compiler diagnostics.
At integration aa1a78cb3 the parent coverage table still duplicates
seven group rows. The parent 171-file build also failed at
`combined.lsrk: K line 11585: [LSR0102] unknown K function` for
num_scalar_valid. Adding the missing num/writer, num/digits and
num/text modules in scratch gave a successful 174-file build with
9,502 of 15,984 sites certified. NOTES.md gives the lead the exact
changes for both files. They are outside group ownership.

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
