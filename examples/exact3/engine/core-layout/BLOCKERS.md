# Core layout

## Pinned oracle fails before K

cargo test --offline --locked -p exact-core-layout, growth target,
engine/core-layout/tests/growth/table.rs:661

    assertion `left == right` failed: layout/api/src/style.rs:800
      left: Some("}")
     right: Some("let end = (self.offset + TEXT_PART_BYTES).min(text.len());")

The text appears at line 864. Rung 3 requires the unchanged crate tests.
The coordinator needs a corrected oracle pin. No source or test changed.
Trying exact-core-link also failed while building the stock product_grid
example with E0063, missing field `clipboard` in initializer of `Links`
at engine/core-link/examples/../tests/fixtures/products/grid.expr:1:1.
Use exact-core-plan as the dependent.

## Friction

K uses fixed word slices in place of Track::MinMax(Breadth, Breadth).
I would use a payload variant with a typed borrowed sequence if available.
Nested layout records and floating fields still need a fixed source join.

The stock --no-fail-fast run completed 146 passed, 3 failed, 34 ignored.
Two additional failures in turns were

    tests/turns.rs:576 assertion left == right failed: 65544-byte allocations
      left: 2
     right: 3
    tests/turns/census.rs:311
    LayoutJob::txn_set_text_style is a public call with no place in engine/core-layout/tests/turns/census.rs

Stock exact-core-plan passed 457 and failed 1 (tests/census.rs:344)

    census differs at line 1; inspect EXACT_CORE_PLAN_CENSUS_OUTPUT before updating the ledger
    tests/census.rs:355 called Result::unwrap() on an Err value: Any { .. }

No ledger or allocation expectation was updated.

Stock exact-core-http and its adapter run each passed 6 and failed 1

    extra_linear_row_work, engine/core-http/tests/cost_controls.rs:385:21
    assertion left == right failed
      left: (2, 4, 0, 1)
     right: (2, 10, 0, 1)

The first adapter build gave E0463, can't find crate for exact_core_layout
in engine/core-link/src/grid.rs. Passing -Ldependency for the generated
rlib to downstream crates fixed this build failure.

## Callback and payload boundaries at dc92ac9b

Run laser check on each standalone example. These forms come from
flush_at's emit loan, DriverText's retained UTF-8 and DriverUndo.

    pub fn cl_flush(emit: fn(u32) -> bool) -> bool:
        return emit(1)

    callback.lsrk: K line 1: [LSR0005] expected type; found `fn`

    record ClText:
        data: Slice[u8]
    pub fn cl_count(text: ClText) -> u32:
        return text.data.len

    check loan.lsrk: FAILED (0.22 ms, 1 diags, 0/0 checks deleted)
      [LSR1001] Error line 1:1 (0..14): record `ClText` field `data` stores a second-class view type (violates Law 1/2)
        hint: Store a value `Span` cursor or `Handle[T]` instead of a view.

    sum ClUndo:
        RootAdded(slot: u32)
    pub fn cl_read(slot: u32) -> u32:
        return slot

    undo.lsrk: K line 2: expected one fieldless variant per line

A request/completion protocol can replace callbacks. Driver integration
requires the layout job and session to speak that protocol through a
yield, release the retained solver objects on cancellation and preserve
the exact charge. The snapshots lack those operations. K uses owned
cursor words and loans per step. Rust retains the existing session,
unpublished payloads, retirement and call guards. No compiler changes.

### Further friction

The font evaluator uses an explicit stack of four words per depth.
A verified traversal of a bounded acyclic table would avoid manually
packing f64 values. A UTF-8 mutation lost an advance and both native test
arms stalled without an automatic fuel cut-off. I stopped those two PIDs
and now mutate the returned error status. Prefer a bounded test runner
with the failing test name. The pinned compiler reports only counts in
the JSON form.

## Remaining ownership by file

The merge from port/exact3 at e1c90be60 supplied tree undo, core storage,
individual solver operations and receipt types. I copied those sources
and used the actual orphan operation in replay. The layout/api ledger
still lists job.rs as budget only, and job/cold.rs, job/shaping.rs,
job_tree.rs and retirement.rs as untouched. The engine/core ledger
lists layout_seam/driver.rs as data only. The runtime protocol has to
carry a live job, holds, generation checks and exact budget across
suspension. Returning success from an inert stand-in would invalidate
both the allocation and rollback tests.

| File under src | Part requiring the missing owner |
|---|---|
| lib.rs | Construct and retire solver registries, run every LayoutDriver call, restore or drop the transaction |
| state.rs | Hold typed style, button, text and receipt payloads keyed by generation |
| undo.rs | Store DriverUndo variants, transfer the captured Solver, retire holds in the arena |
| unmount.rs | Resume job removal with its journal open, promote retained keys and restore old root order |
| convert.rs | Read the core ComputedStyle, resolve deferred lengths and install grid and button solver data |
| flush.rs | Hold a job across charge points, revalidate, emit in order and unwind on refusal |
| observations.rs | Invalidate live readers after layout and apply expansion to the same job |
| modal.rs | Hold viewport fragments, read placed geometry and transfer scroll receipts |
| table.rs | Traverse the mounted DOM, construct anonymous nodes and transact changes in the job |
| inline.rs | Retain the installed shaper, line caches, paragraph fragments and pending work |
| leaf.rs | Acquire and cache measurements from TextSource and install live leaf callbacks |
| leaf/reservation.rs | Retain the optional Rc text snapshot and restore the same leaf on rollback |
| leaf/select.rs | Materialize labels from live captions, invalidate the parent and cache host measurements |
| text_edit.rs | Guard call and input identity across polls, publish DriverText, release abandoned strings |
| math.rs | Resolve non-font expressions against live local readers and intern CalcValue via a mutable callback |
| templates.rs | Downcast a boxed driver and retain its ID map and resolver closure |
| terminal.rs | Preserve the wrapped driver's identity, typography, text source and retirement through delegation |

The remaining 32 test files exercise the live driver, call census, fixture
generator, growth instrumentation, drop timing or rollback. Running them
against a mixed adapter does not establish complete differential replay.
Porting the remaining independent helpers would narrow these gaps but
would leave the owning API and the three pinned failures unresolved.

## Additional diagnostics and resolutions

The first box conversion probe reached a linked anonymous button and
panicked at the scratch lib.rs:1563 with “internal error: entered unreachable
code”. The probe now isolates the unlinked conversion. The linked driver
still configures the anonymous button in integration.

The first tree replay put all child rows on the Wasm stack and trapped
with “RuntimeError: memory access out of bounds”. The harness now keeps
a window of 64 child rows. A sliced result in the poll loop then produced
“turnnew.cl_turn_cases (function 16), declared on K line 1454: Lean
cutpoint check failed. Function not proved.” Exact three-word buffers
are now tested separately and the loop reuses a four-word buffer.
Both targets passed. A stack-size diagnostic and a smaller counterexample
for the failed cutpoint would have saved repeated attempts.

The initial exact-core-cost documentation test failed with E0463,
“can't find crate for exact_core_engine”. Rustdoc needs the generated
library search directory as well. RUSTDOCFLAGS=-Ldependency=$work/linked
fixed it. The full package rerun succeeded. The Python 3.9 mutation
runner also required removing the unsupported strict keyword to zip.
The guard selection is checked by native and Wasm test counts.

The compiler's --version command reports “unknown subcommand” and its
generated header says “git unknown”. The receipt uses the compiler pin
exported by the lane and runs rustc --version. COMPILER.md mentions
378c10b8 lower down but the lane still selects dc92ac9b. No compiler
was changed here.
