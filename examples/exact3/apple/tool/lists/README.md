# List, paging, refresh and fold fixtures

The eleven assigned files export no Rust API. All are tests, including
private Rust helpers and embedded Swift programs. The Rust tests and their
assertions stay in place. The table gives the replay interfaces. See coverage.csv for the subset exercised.

| Rust test or helper | K entry | State and release |
| --- | --- | --- |
| list.rs first page and wake seeds | at_lists_wake, at_lists_replace | One fixture owns the ordered failures and timer observations through comparison |
| flick::check_flick_cadence | at_lists_cadence | K walks a borrowed sequence of synthesis intervals and reports the first violation |
| measurement::run_probe_child, count_failures, session_failures, check_corpus | at_lists_child, at_lists_counts, at_lists_sessions, at_lists_corpus, at_lists_replace | A reading owns child output, metrics and cache counts. K returns ordered findings before the next launch |
| row_recycle wrapper, compare_tree_maps, compare_requests and run_suite | at_lists_trees, at_lists_requests, at_lists_replace | Fixture retains fresh and recycled snapshots separately through comparison. The device owner releases the PID |
| scroll_generation dialog XCTest | at_lists_scroll | Fixture lends project and command rows through the command result |
| window_work::parenting_failure | at_lists_parenting, at_lists_replace | K checks the mounted set and ordered writes, returning the first bad ID position |
| nested_paging selection, at_end and qualify | at_selection_reports, at_selection_navigation_chrome, at_lists_qualify, at_lists_replace | Selection borrows plan rows. A walk owns the ordered requests and frames through the verdict |
| engine::Measure and late scroll target | at_lists_width, at_lists_chrome | K computes measured width and compares retained, fresh and seeded targets. Rust owns engine, acknowledgement and live projection |
| placements walks | at_lists_qualify, at_lists_replace | Each placement gets a fresh walk, including the resize rail samples |
| pull_to_refresh contracts, P9 and runtime probes | at_lists_symbol, at_lists_probe, at_lists_replace | Fixture owns build outputs, symbol dump and child captures through comparison |
| s1_fold_host controller, regions and tabletop probes | at_lists_probe, at_lists_replace | Fixture owns control and three seed results. Only a device booted by the test may be shut down |

Device observations use the devices group's at_simulator_tree and
at_events_next. The simulator owns leases and event streams. Product
construction and Swift emission belong to the products and swift groups.
The fixture runner releases borrowed slices on return and never adopts
a shared device. The host performs filesystem, Swift, XCTest and process
operations. No recorded observation proves a live launch.

## Limits and ownership

K consumes borrowed scalar and byte tables and returns verdicts, counts
and ordered differences. The fixture supplies the output capacity. A
caller discards an incomplete tree report. K checks patch capacity before
writing any bytes. It takes validated UTF-8 from Rust str. Property names
are limited to three ordered columns in the tree comparison. Zero stands
for a missing property. Rust retains the JSON representation, numeric
projections, diagnostics, XCTest logs, the application build and the
CoreEngine and ImageScene implementations. The event comparison borrows
the devices group's own K. The selection experiment uses the selection
group's K and storage views. The directory and row-raster comparisons call at_product_directory
and at_row_raster_enabled from products and swift. No sibling sources
count as new lists code.

## Checking

Source the lane environment, set RUST_TREE to the pinned Exact3 tree and
run `./check.sh` here. It needs Cargo with its dependencies cached,
Python 3, Node, kmutate and Apple SDKs on the Mac. AT_SDKROOT can supply
the native Laser linker SDK. The checker keeps a disposable reference
under CARGO_TARGET_DIR/lists. Use a fresh target directory when changing
the Rust pin. The stock and adapter runs leave the original tests intact.
The default writes evidence.json and integration.json and propagates
failing stock or linked test exits. It never acquires a simulator.

- `./check.sh build` builds production K without the Rust reference.
- `./check.sh core` runs the committed local vectors, Wasm and verdict seeds.
- `./check.sh differential` rebuilds the Rust oracle and compares its
  output with the vectors, runs the core, generator, source and event
  checks, and verifies the cached mutation identities.
- `./check.sh survey` samples three kmutate changes per source. The
  checker reruns changed identities and checks the unchanged records.
- `./check.sh providers` verifies 15 product paths and 36 row-raster decisions.
- `./check.sh integration` runs the focused stock, linked and bypass cases.
- `./check.sh bench` prints six paired cadence timings and peak RSS.
  The Rust kernel and K see the same decoded intervals.
- `./check.sh harvest` deliberately refreshes the Rust vector files.
  The normal comparison refuses a change in recorded answers.

The eight implementation files total 322 lines. Scaffolding is excluded
from coverage. The oracle has 1,599 lines of Rust, Python, JavaScript and
K test code outside adapter/. The adapter has 163 lines of Python and
Rust. check.sh adds eight lines. Data, generated bindings and logs are
excluded from those counts.
