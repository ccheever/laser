# Engine cost in Laser K

Experimental port of exact-engine-cost at fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The counter and resident modules are complete at rung 2. lib.rs and
rows.rs are partial at rung 2. K issues requests to the host. The
original Rust suite fails on its own Rows fixture. This prevents rung 3.
[Coverage](coverage.csv) identifies the supported parts of each source
file. [Evidence](evidence.json) includes the failure output on both paths.

| Rust item | K counterpart | Owner and lifetime |
|---|---|---|
| Font, Platform::measure, StyledPlatform::measure | ec_plain, ec_font, ec_styled, ec_metrics, ec_text_part, ec_text_done | Stateless. Borrow UTF-8 runs synchronously and publish three f32 results. The first run supplies size. |
| counter::Cost, instructions, ns, Default, Clone | EcCost | Shared K record. The Rust public type aliases its generated binding. |
| counter::marked, measured, reexported Cost | ec_bracket, ec_measure, ec_counter, ec_marked | K checks readings and bills one closure. The host supplies process readings, clock and closure. |
| BLOCKED | EC_BLOCKED | Immutable phase text. |
| Sample, Default, Clone | EcSample | K totals the scalar counters. Rust constructs and clones the boundary object and owns its vectors and scene objects. |
| Sample.blocked, publications, frames, phases, bytes, body_bytes, changed, revisions | ec_drain, ec_project, ec_batch, ec_publication, ec_present, ec_phase | Publish counts after applying a revision, take again when blocked, capture a frame after acknowledgement. Setup samples expire at settle. body_bytes stays at its default. |
| Sample.reads, writes, read_names, write_names, texts, url | ec_finish, ec_name | The host transfers ordered turn names and final snapshot text and URL to the result. |
| Sample::cost, median, summary | ec_cost, ec_median, ec_select_part, ec_summary, ec_report, ec_values_report | K owns accumulators and order statistics. The caller lends phase rows and receives the summary. |
| run, run_with | ec_run, ec_next, ec_event, ec_argument, ec_method, ec_work, ec_verdict, ec_reply_kind | K selects setup, turn, phase boundaries, replies, draining and final collection. Engine owns tickets and revisions, Snapshot owns applied state. |
| same | ec_frame, ec_same | K checks frame counts and URLs and terminates on the first mismatch. Scene supplies each opaque table equality. K compares full lengths and borrowed parts of final texts and URL. |
| ceiling, law, RATIO_NOISE, calibration | ec_ceiling, ec_law, EC_NOISE, ec_calibration, ec_error | K returns an ordered refusal or success. |
| rows_plan, rows_run | ec_rows_plan, ec_rows_run | Fixed Rows contract fixture and drive. K selects refresh body and checks text and publication witnesses. |
| rows::positioned_press_laws (test) | ec_trial, ec_position, ec_press_ops, ec_witness, ec_press_report, ec_cell, ec_minimum, ec_ratio, ec_row_name, ec_press_key, ec_press_label, ec_press_bound | K checks the text column, folds 168 readings into 24 paired minima and emits the phase log and five EcFact rows. |
| resident::WIRED, Resident, GlobalAlloc::{alloc,dealloc,realloc}, asked, waiting | ec_access, ec_lock, ec_page, ec_resident, ec_class, ec_wire, ec_realloc, ec_move, ec_asked, ec_waiting | One pool per resident. K manages classes, slab cursors, free heads and high water mark. K specifies locking and retry. Host provides atomic operations, raw memory access, allocation, wiring and copying. Freed pooled pages stay resident. |

## Boundaries

Each emitted operation borrows its inputs until it returns. The adapter
retains engine capabilities, measured closures, an in-flight revision
and the Snapshot between requests. Only the host dereferences addresses
under the resident lock. Null refill leaves the cursor unchanged. Null
reallocation keeps the old block. A refusal ends a drive at the rejecting
operation. Discard unpublished output on a trap and treat its charge as
unknown. The test-only core_engine constructor opens the pinned Rust plan.

K computes summary statistics, writes the report, then uses base_pull
and base_unquote to decode it to EcValue records. The adapter constructs
the public serde_json::Value from those records. Only K knows the fields,
string escapes, numeric rules and child counts.
K also selects and emits list bodies, deduplicates revision keys and
checks row witnesses. The Scene visitor lends raw EcChange records to
ec_drain. K filters sides, projects IDs, updates EcDrain and publishes
counts. Rust still calls Engine and Snapshot, compares Scene Tables,
gathers text and journal entries, materializes replies and holds the
positioned press measurement callbacks. The Rows fixture is specialized
to this one input. Packed reports, revisions and drive buffers still use
u32 lengths. The font paths, median, cost fold and final comparisons
lend bounded parts. See [research](research.md) for the open gaps.

## Reproduction

The last run used Laser 3214567e, the matching Lean checker and Rust
1.100.1. The tool environment supplies LASER, LASER_LEAN_CHECK, K_PIN,
EXACT3_PIN and RUSTUP_TOOLCHAIN. The check uses Python 3, kmutate,
Node, Clang, ar and Cargo from PATH.
Set RUST_TREE to the pinned tree. It defaults to EXACT3_BASE. Use
CARGO_TARGET_DIR and LASER_CACHE_DIR for build output outside this
crate. If unset, the check creates temporary storage. Run from a Laser
checkout with the shared base snapshots present. EC_BASE can select
that checkout's examples/exact3/base when testing a copy.

Run `./check.sh` in this directory. The script joins the K library
before consulting any Rust source. For an independent build use

~~~sh
grep -hv '^from ' $(cat modules) > "$CARGO_TARGET_DIR/cost.lsrk"
"$LASER" build "$CARGO_TARGET_DIR/cost.lsrk" --lean --release
~~~

The normal check runs serial release tests for both cost implementations,
also tries their ignored cases, and runs the dependent in the test
profile. Cargo works offline with the supplied pruned lock. Logs and
bindings are under CARGO_TARGET_DIR/ec-audit. The gate compares named
test outcomes between stock and adapter for ordinary and ignored runs
separately. Both sides must finish and the dependent must pass. Matching
stock failures still leave rung 3 false and their Cargo codes, names
and panic text in evidence.json. The pin fails four ordinary tests.

The deterministic counter harness selects a mock process record on
both macOS and Linux. Live native drives require macOS process counters.
The observer still checks the plan and the portable vectors elsewhere.
Skipped runs are recorded separately. The K replays use all committed
traces on every host. Font metrics compare NaNs by class and all other
results by bits, including signed zeros. The portable tests exercise
both target conventions for a zero tie. A local optimized Rust probe
checks the four zero pairs. Counter probes cross both overflow settings
with both debug assertion settings using the real bracket code.

The check verifies 129 targeted trials and eleven automatic sweep
records. Changed inputs cause fresh trials. The targeted runner stops
on a named Wasm test failure and falls back to the three-arm check
when needed. The automatic runner resolves the checkout physically.
It first runs tests for the changed declaration, then every affected
test for the module on surviving changes. Run `./oracle/km.sh *.lsrk`
for that stage. Both caches bind the compiler pin, vendors, vectors,
test rendering and runner inputs. The automatic records also bind each
module's source, selected declarations and TSV report. Only the exact
equivalences in [the survivor ledger](mutation-survivors.tsv) are
accepted. Logs are under CARGO_TARGET_DIR/ec-faults.

The final challenge example tests early returns at adapter entries,
compares a seeded million inputs for each text and byte group and
checks process failures. See [the audit response](AUDIT-RESPONSE.md)
for the exact cases and remaining limitations.

Run `./check.sh bench` independently for the nine paired medians in
[the baseline](oracle/bench.csv). See research.md for the memory count.

## Scaffolding

The 1,282 local K lines exclude vendor and oracle. The oracle includes
1,346 Rust lines and 610 private K test lines, plus generators, checks
and benchmark support. The adapter adds 929 Rust lines and 32 staging
lines. The top-level check script has 86 lines. These counts exclude
generated bindings, the lock, captured data and copied Rust sources.
Scaffolding earns no coverage.
