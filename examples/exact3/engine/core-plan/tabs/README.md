# Tab panels

The table fixes the interface before implementation. See coverage.csv for
what has passed. Names in the right column are K operations or views.
Rows and links retain their own providers. The caller loans an admitted
plan and one generation of mounted resources to the operations below.

| Rust surface | K counterpart and ownership |
|---|---|
| TAB_REGIONS, tab_regions_with, tab_regions_without_windows | cp_tab_regions_with chooses the rows mask and window dispatch. Links supplies region shape and lowering. |
| forest | cp_tabs_forest resolves bare and wrapped forest loans. The region owner releases the forest. |
| panel_sites, tab_panels, unwrapped_panels | cp_tab_panels scans declarations in order into caller storage and counts panels without their own arm. Admission supplies direct literal recognition. |
| Facts, Facts::informs_selection, Facts::waits | CpPanelFacts refers to node, top and waiting lists. cp_tabs_informs and cp_tabs_waits query the initialized lengths. Tabs owns the facts until replacement or removal. |
| collecting_rows, window_link | cp_tabs_collecting and cp_tabs_window_link inspect the current render and program. The render closes collection on success and failure. |
| kept_rows (tests) | cp_tabs_rows identifies the loan to the rows owner. |
| WindowFacts::{Pass, Hook}, WindowFacts::at, CandidateFacts | cp_tabs_window_at selects a synchronous loan by path, including empty candidates. Windows owns retained and candidate row sets. |
| kept_window | cp_tabs_kept_window gathers waiting sites for the active collector in row order. |
| WindowLink, WindowSelection, SelectWindow, window_selection | cp_tabs_window_selection chooses top blocks, patch and window sources. cp_tabs_open returns ordered waiting entries for the mounted tree. Scope owns the cell read loan. |
| RegionLinks render and occurrence, Gate, Sole | cp_tabs_gate, cp_tabs_pass and cp_tabs_facts choose held sites, repeat passes and project occurrence facts. The region provider owns node and instance loans. |
| KeptLinks whole, turn, placed, reads_any, reads_index, rendered, describe and install | cp_tabs_turn and cp_tabs_patch choose rerenders and fact edits for CpTabPatch. Rows owns its patch. Session commits before tabs publishes and retires facts. The diagnostic reader borrows committed state. |

Strings cross the selection boundary as interned ids in one call's pool.
Zero denotes absence, distinct from the empty root site. Table indices
and counts are u32. Discard the unpublished prefix on refusal. A trap
discards the entire candidate and leaves its charge unknown.

The planned benchmark is ordered opening on the same captured trees in
optimized Rust and K. Compare alternating raw elapsed times and peak
process RSS, checking the ordered output before timing. These measurements
are a baseline only. Shipping Rust stays.

Run `./check.sh seed` for the initial projected family and
`./check.sh bench` for the paired samples. The full fixture run uses
RUST_TREE, CARGO_TARGET_DIR, LASER, LASER_LEAN_CHECK and LASER_CACHE_DIR.
The first selector slice leaves tree construction and persistent state
in the host. The Rust fixture harness, adapters and generated bindings
are scaffolding, excluded from coverage.
