# Core route

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the environment below. Use ./check.sh bench for paired samples.

| Rust | K | Ownership |
|---|---|---|
| web_entry_url, canonical_url, check_open_patterns | cr_canonical modes 1, 0 or 2, 3 | K builds declarations and borrows Plan rows |
| Routes, new, table | cr_new and cr_table | K owns checked configuration and shape validation |
| presentations, splits, window_policies, detents, identity_queries | cr_metadata | views into route configuration |
| Routes::canonical_url, entity_key, resolve_redirect | cr_canonical, cr_resolve | K owns resolution, policy and fallback |
| from_launch, from_launch_rooted, launch_refusal, launch, launch_rooted | cr_launch | K chooses root mode and keeps refusal |
| value, entry_value, entry, router | cr_value, cr_entry_value, cr_entry, cr_router | K constructs and validates records. Caller owns published values |
| selected, Selected, over, tab_return | cr_selected, cr_over, cr_return | borrowed stack, K counts reads and offsets |
| back_top_visit, back_popped_visits | cr_back | K selects suffix and publishes visit IDs |
| spelled | cr_cache | one record identity and cached optional result. Host invokes closure |
| active_split_layout, compute_column_rects, encode_uri_component, open, project_stacks_for_viewport, replace_entity, reset, top | route_run operations | re-export from exact-route |
| ActiveSplitLayout, ColumnRect, Entry, HingeRect, Router, SplitSpec, StackPresentation, Table, ViewportGeometry, WidthClass, PLACEHOLDER_VISIT_BIT | route geometry and region values, high bit | exact-route re-exports |

Lend bytes only for the duration of a call. Discard candidate state on trap.

## Realized boundary

The web, patterns, entity and redirect operations are modes 1, 3, 4–6
and 7 of cr_canonical. The adapter packs immutable Plan columns and
lends a fresh location region. The location cursor and refusal are in
words 0–4. The router has a separate region, with a retained prefix
through word h[4] exclusive. Copy that prefix into each candidate.
K builds and checks the table, owns the route operations and emits
positional snapshots. A short loan latches a retry. Only project a
result after capacity success. cr_run dispatches the value and selected
stack operations. The adapter maps the selected offsets back to a
Rust borrow. It retains the one Rc identity and callback result.
The public table is decoded from K. Each operation that reads its
editable rows projects them back through Wire::current. cr_table
rebuilds the route index and h[6] retains the initial Params order.
cr_cache stores a router offset and two validity flags. The adapter
pins the slot region and supplies allocation identity across calls.
cr_launch owns both the initial open and the boot retry. h[12] holds
the first refusal and h[7] the final error on failure.
Published table and metadata are Rust projections. Direct re-exports
still use the Rust exact-route dependency at the Rust boundary.

Run ./check.sh for both replays and the overlay. See research.md for
scope, concurrency assumptions and timing. Rust remains in production.

The harness comprises 718 Rust adapter lines, 739 other Rust oracle lines,
44 benchmark lines, 433 Python lines, 364 K test lines and 62 JavaScript lines. The forced replay uses 77 C lines. Generated bindings live in scratch.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.
For the full check set RUST_TREE to the pinned Exact3 checkout and
RUSTUP_TOOLCHAIN to 1.100.1. Set K_PIN or LASER_PIN to the compiler revision. The driver checks
it against the compiler checkout when available and records the executable
SHA-256 and rustc version. Set EXACT3_PIN for a Rust archive.
Provide Python 3, Clang, Node and ar on PATH. AR may name a different
archiver. Use a separate output directory per reference checkout.

Run `./check.sh build` for native64 and wasm32 without RUST_TREE.
Run `./check.sh` for the full gate. It compares fresh Rust answers
with committed vectors, tests K and runs the unmodified suites in
a disposable overlay. It reports integration failures after writing
the results. Use `./check.sh harvest` to inspect fresh vectors.
Outputs including evidence.json, vectors.txt and bench.csv go under
`$CARGO_TARGET_DIR/exact3-k/exact-core-route`.
In evidence commands this directory is K_OUT and the source is CRATE.
Run `python3 -B oracle/reach.py` to log entry to local K functions
in a diagnostic copy of the generated C. Results go in
`$CARGO_TARGET_DIR/exact3-k/reach`.

## Generated comparisons

The full check includes `./check.sh generated`. It links stock Rust
and a separate adapter against the native K build. A counter advances
after successful K calls in the scratch bindings. For every entry the
driver also substitutes the stock answer without calling K and requires
the call check to reject it. See `evidence.json` for the measured
comparison and bypass counts. The fixed seed is in `oracle/generated.rs`.
The driver reports the entry, iteration and input on disagreement.

## Per-entry K controls

That substituted answer skips K, so it cannot catch an entry that calls
K and then returns Rust's answer. `./check.sh entries`, also part of the
full check, builds the same probe again with a guard on every public
function of `oracle/adapter/` and bindings that flip the low bit of every
K result, both the return value and each `edit` buffer, while the
selected entry is on the stack. One run per entry, chosen by
`ENTRY_CONTROL`. Each entry ends `refused` (the comparison failed),
`accessor` (no K call happens under it; it reads state that another
entry built in K), `not reached` or `BYPASS`. A bypass fails the check.
The table is `oracle/entries.tsv`. The counts are in `evidence.json`
under `entry_controls`.

A missing wasm-ld skips linking and execution of wasm32. Lean verification
still runs on both targets. The recorded runs include wasm execution.
Wire header words 42 and 43 preserve the original declaration bounds.
K binds redirect names there and validates them against current rows.
The whitespace probe checks every Unicode scalar against rustc.

## Mutation audit

Run this from the crate directory with the check environment loaded.
Set TMPDIR to a writable scratch directory outside the crate.

```sh
for file in *.lsrk; do
    kmutate "$file" --root . --run 'python3 -B oracle/check.py mutate' --out "$TMPDIR/$file.tsv"
done
```

Each copy joins the implementation and builds a native Lean-checked
test library. A generated driver requires every committed vector and
private test to pass. The regular check also runs the optimized,
sanitizer, Pilot and wasm suites. The current sample is in
`oracle/kmutate.tsv`. The earlier pre-audit baseline is retained in
`oracle/kmutate-before.tsv`. Edits to the source can change the sample.
`mutation-survivors.tsv` explains equivalent changes across audits.
A refusal can occur during checking, compilation or replay, including
a replay that exceeds the four-second execution limit.

The table stream in oracle/generated.rs checks five more entries on
one million plans. It varies valid and invalid declarations and compares
the full public refusal. The table_validate record includes the refusal
count. The first disagreement reports the plan and iteration. Wire
route column 3 keeps the tab in bit 0 and distinguishes a present
u32::MAX parent from an absent parent in bit 1. The canonical path
indexes static pages by name before dropping not-found rows.
