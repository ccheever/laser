# Core route

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the lane environment. Use ./check.sh bench for paired samples.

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

Scaffolding comprises 675 Rust adapter lines, 445 Rust capture and
comparison lines, 44 benchmark lines, 328 Python lines, 77 C lines, 62 JavaScript
lines and 299 K test helper lines. Generated bindings live in scratch.
Run ./check.sh for both replays and the overlay. See research.md for
scope, concurrency assumptions and timing. Rust remains in production.

## Reproduction

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE to the tools, caches and pinned Exact3 checkout. The lane
environment supplies defaults. The driver reads the compiler checkout
revision, executable SHA-256 and rustc version. Supply LASER_PIN for a
standalone compiler and EXACT3_PIN for a reference tree without Git.
Use Rust 1.100.1. Use ./check.sh build for standalone native64 and
wasm32 builds without Rust sources. In the commands in evidence.json,
CRATE is this directory and K_OUT is CARGO_TARGET_DIR/exact3-k followed
by the package name. The scratch workspace replaces the original body
and retains the original tests. The gate exits with failure if any
required Rust test fails, after writing the results.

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
sanitizer, Pilot and wasm suites. The two sampled runs are in
`oracle/kmutate-before.tsv` and `oracle/kmutate.tsv`. They use the same
faults before and after test additions. `mutation-survivors.tsv`
explains each remaining survivor. A refusal can occur during checking,
compilation or execution.
