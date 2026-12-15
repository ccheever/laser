# Engine cost in Laser K

Experimental port of exact-engine-cost at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The counter and resident modules are complete at rung 2. lib.rs and
rows.rs are partial at rung 2. K issues requests to the host. The
original Rust suite fails on its own Rows fixture. This prevents rung 3.
[Coverage](coverage.csv) identifies the supported parts of each source
file. [Evidence](evidence.json) includes the failure output on both paths.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| Font, Platform::measure, StyledPlatform::measure | ec_font | Stateless. Borrow UTF-8 runs synchronously and publish three f32 results. The first run supplies size. |
| counter::Cost, instructions, ns, Default, Clone | EcCost | Two u64 values copied by value. |
| counter::marked, measured, reexported Cost | ec_bracket, ec_measure, ec_counter, ec_marked | K checks readings and bills one closure. The host supplies process readings, clock and closure. |
| BLOCKED | EC_BLOCKED | Immutable phase text. |
| Sample, Default, Clone | EcSample | K totals the scalar counters. Rust constructs and clones the boundary object and owns its vectors and scene objects. |
| Sample.blocked, publications, frames, phases, bytes, body_bytes, changed, revisions | ec_batch, ec_publication, ec_present, ec_phase | Publish counts after applying a revision, take again when blocked, capture a frame after acknowledgement. Setup samples expire at settle. body_bytes stays at its default. |
| Sample.reads, writes, read_names, write_names, texts, url | ec_finish, ec_name | The host transfers ordered turn names and final snapshot text and URL to the result. |
| Sample::cost, median, summary | ec_cost, ec_median, ec_summary, ec_report | K owns accumulators and order statistics. The caller lends phase rows and receives the summary. |
| run, run_with | ec_run, ec_next, ec_event, ec_argument, ec_method, ec_work, ec_verdict, ec_reply_kind | K selects setup, turn, phase boundaries, replies, draining and final collection. Engine owns tickets and revisions, Snapshot owns applied state. |
| same | ec_frame, ec_same | K checks frame counts and URLs and terminates on the first mismatch. Scene supplies each opaque table equality. K compares length-prefixed final texts and URL. |
| ceiling, law, RATIO_NOISE, calibration | ec_ceiling, ec_law, EC_NOISE, ec_calibration, ec_error | K returns an ordered refusal or success. |
| rows_plan, rows_run | ec_rows_plan, ec_rows_run | Fixed Rows contract fixture and drive. K selects refresh body and checks text and publication witnesses. |
| rows::positioned_press_laws (test) | ec_trial, ec_position, ec_press_ops, ec_cell, ec_minimum, ec_ratio, ec_row_name, ec_press_key, ec_press_label, ec_press_bound | K selects position, best readings and comparisons. |
| resident::WIRED, Resident, GlobalAlloc::{alloc,dealloc,realloc}, asked, waiting | ec_access, ec_lock, ec_page, ec_resident, ec_class, ec_wire, ec_realloc, ec_move, ec_asked, ec_waiting | One pool per resident. K manages classes, slab cursors, free heads and high water mark. K specifies locking and retry. Host provides atomic operations, raw memory access, allocation, wiring and copying. Freed pooled pages stay resident. |

## Boundaries

Each emitted operation borrows its inputs until it returns. The adapter
retains engine capabilities, measured closures, an in-flight revision
and the Snapshot between requests. Only the host dereferences addresses
under the resident lock. Null refill leaves the cursor unchanged. Null
reallocation keeps the old block. A refusal ends a drive at the rejecting
operation. Discard unpublished output on a trap and treat its charge as
unknown. The test-only core_engine constructor opens the pinned Rust plan.

The K report writer borrows validated strings and returns UTF-8 JSON.
The Rust adapter converts that result to the public serde_json::Value.
K also selects and emits list bodies, deduplicates revision keys and
checks row witnesses. The host still projects generic side tables,
gathers text and journal entries, materializes replies and holds the
positioned press measurement callbacks. The Rows fixture is specialized
to this one input. See [research](research.md) for the open gaps.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE to the pinned tools, scratch directories and Exact3 tree.
Use Laser 378c10b8, Rust 1.100.1, Python 3, kmutate, Node, Clang, ar and a macOS host exposing
process counters. The lane environment supplies the paths. The compiler pin
file takes precedence over K_PIN. Outside a lane, set K_PIN to the
commit of the compiler being executed and EXACT3_PIN to the Rust pin.
Run `./check.sh` in this directory. The script joins the K library
before consulting the Rust tree. For an independent build use

~~~sh
grep -hv '^from ' $(cat modules) > "$CARGO_TARGET_DIR/cost.lsrk"
"$LASER" build "$CARGO_TARGET_DIR/cost.lsrk" --lean --release
~~~

The normal check runs serial release tests for both cost implementations,
also tries their ignored cases, and runs the dependent in the test
profile. Cargo works offline with the supplied pruned lock. Logs and
bindings are under CARGO_TARGET_DIR/ec-audit. Expect nonzero status at
this pin. A failed ordinary suite stays failed even if both sides match.
The ignored negative commands also return errors by design.

The check includes 92 targeted three-arm mutations and a kmutate pass
over every local module. To repeat the latter independently, run
`./oracle/km.sh *.lsrk`. The harness joins the mutated copy and selects
all tests that depend on the module. Only the exact equivalences in
[the survivor ledger](mutation-survivors.tsv) are accepted. Detailed
logs are in CARGO_TARGET_DIR/ec-faults.

Run `./check.sh bench` independently for the nine paired medians in
[the baseline](oracle/bench.csv). See research.md for the memory count.

## Scaffolding

The 948 local K lines exclude vendor and oracle. The oracle has 1,398
lines outside adapter, including 452 lines of Rust, 380 private K test
lines and 566 lines of generators, checks and benchmark support.
The adapter adds 794 Rust lines and 33 staging lines. The top-level
check script has 73 lines. All counts exclude generated bindings, the
lock, captured data and copied Rust sources. None of this scaffolding
counts toward coverage.
