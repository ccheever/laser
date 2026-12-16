# Tab panels

All three paths have partial coverage at rung 2. The standalone library
builds the six fragments in join.txt with the lead's schema and the
bytecode group's reader. The parent includes those definitions once.
See NOTES.md for the wire formats and BLOCKERS.md for the remaining
live provider requirements.

| Rust surface | K operations and remaining ownership |
|---|---|
| TAB_REGIONS, tab_regions_with, tab_regions_without_windows | cp_tab_regions_with passes the rows mask and selects window dispatch. Rust constructs the links and calls shape and lowering. |
| forest | cp_tabs_forest selects the wrapped or bare forest or rejects the loan. Rust downcasts and owns the forest. |
| panel_sites, tab_panels, unwrapped_panels | cp_tab_panels finds panels in declaration order and counts unwrapped panels. cp_tabs_direct recognizes direct loads until admission lands. |
| Facts, Facts::informs_selection, Facts::waits | cp_tabs_facts projects nodes, parents, holes, window markers and tops. cp_tabs_informs and cp_tabs_waits query lengths. Rust keeps typed nodes, paths, bindings and waiting strings. |
| collecting_rows, window_link | cp_tabs_collecting and cp_tabs_window_link inspect program and render flags. Rust lends the link and closes collection. |
| kept_rows (tests) | Rust retrieves typed retained rows. cp_tabs_rows selects the root or nested row source in the production callback. |
| WindowFacts::{Pass, Hook}, WindowFacts::at, CandidateFacts | cp_tabs_window_at selects a synchronous loan, including empty candidates. Rust holds the candidate directory, hook and Windows. |
| kept_window | cp_tabs_kept_window emits each waiting coordinate in row order. Rust clones those strings into the collector. |
| WindowLink, WindowSelection, SelectWindow, window_selection | cp_tabs_window_selection selects the source of top blocks. cp_tabs_order plans sorted mounted visits and row insertion. cp_tabs_open builds local links and emits the ordered waiting sites. Rust splices rows, evaluates bindings, dispatches callbacks and manages Scope reads. |
| RegionLinks render and occurrence, Gate, Sole | cp_tabs_gate and cp_tabs_pass choose held sites and repeat passes. Rust drives the render and instances. |
| KeptLinks whole, turn, placed, reads_any, reads_index, rendered, describe and install | cp_tabs_turn and cp_tabs_patch decide reselection, retirements and replacement. Rust retains the maps, prepares row changes, serves diagnostics and installs after session acceptance. |

Indices and counts use u32. String identity in the opening query lasts
one call. Zero denotes absence, distinct from the empty root site.
Discard the unpublished prefix on refusal. A trap discards the candidate
and leaves its charge unknown. Shipping Rust stays in place.

## Reproduce

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and
RUST_TREE to the pinned compiler, checker, caches and Exact3 checkout.
Use the pinned rustc, offline Cargo, Python 3 and Node. Run from here.

* `./check.sh` builds native and wasm32, captures the original tests in
  a disposable copy, compares committed vectors, runs replay, fault and
  bypass tests, audits sweep inputs and runs both Cargo suites. It writes
  evidence.json even on integration failure. The pinned census currently
  fails in both runs, so expect a nonzero exit.
* `./check.sh replay` and `./check.sh integration` run those phases
  separately. See cp_tabs/{replay,integrated}.json under CARGO_TARGET_DIR.
  Cargo logs and census files stay beside them.
* `./check.sh sweep` regenerates the six deterministic kmutate samples per
  fragment. Repeat after changing K, vectors or tests. Use `./check.sh seed`
  for the initial boot projection and `./check.sh bench` to refresh the
  paired ordered-opening samples in baseline.json.

Scaffolding excluded from the ledger includes 207 lines of Rust capture,
seed, direct-reader and timing code, 325 lines under oracle/adapter
(including 41 probe lines), 685 lines of Python, 294 lines of K test
helpers and 12 lines of Node. Generated bindings stay in scratch.
