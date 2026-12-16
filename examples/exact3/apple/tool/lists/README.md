# List, paging, refresh and fold fixtures

The eleven assigned files export no Rust API. All are tests, including
private Rust helpers and embedded Swift programs. The Rust tests and their
assertions stay in place. This table fixes the replay interfaces before
implementation. See coverage.csv for the subset exercised.

| Rust test or helper | Planned K entry | State and release |
| --- | --- | --- |
| list.rs first page and wake seeds | at_lists_wake | One fixture owns the ordered failures and timer observations through comparison |
| flick::check_flick_cadence | at_lists_cadence | K walks a borrowed sequence of synthesis intervals and reports the first violation |
| measurement::run_probe_child, count_failures, session_failures, check_corpus | at_lists_child, at_lists_counts, at_lists_sessions, at_lists_corpus | A reading owns child output, metrics and cache counts. K returns ordered findings before the next launch |
| row_recycle wrapper, compare_tree_maps, compare_requests and run_suite | at_lists_recycle, at_lists_requests | Fixture retains fresh and recycled snapshots separately through comparison. The device owner releases the PID |
| scroll_generation dialog XCTest | at_lists_scroll | Fixture lends project and command rows through the command result |
| window_work::parenting_failure | at_lists_parenting | K checks the mounted set and ordered writes, returning the first bad ID position |
| nested_paging selection, at_end and qualify | at_selection_reports, at_selection_navigation_chrome, at_lists_qualify | Selection borrows plan rows. A walk owns the ordered requests and frames through the verdict |
| engine::Measure and late scroll target | at_lists_width, at_lists_chrome | K computes measured width and compares retained, fresh and seeded targets. Rust owns engine, acknowledgement and live projection |
| placements walks | at_lists_qualify | Each placement gets a fresh walk, including the resize rail samples |
| pull_to_refresh contracts, P9 and runtime probes | at_lists_symbol, at_lists_probe | Fixture owns build outputs, symbol dump and child captures through comparison |
| s1_fold_host controller, regions and tabletop probes | at_lists_probe | Fixture owns control and three seed results. Only a device booted by the test may be shut down |

Device observations use the devices group's at_simulator_tree and
at_events_next. The simulator owns leases and event streams. Product
construction and Swift emission belong to the products and swift groups.
The fixture runner releases borrowed slices on return and never adopts
a shared device. The host performs filesystem, Swift, XCTest and process
operations. No recorded observation proves a live launch.
