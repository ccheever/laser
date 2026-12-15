# Navigation warnings

This group implements the synchronous visitors called by the diagnostics
group in [the lowering plan](../PLAN.md). All Rust visibility in these
nine files is restricted to the parent module.

| Rust item | K counterpart | K state |
|---|---|---|
| tabs::single_tab | cl_warnings_single_tab | tab count, controls and uncertainty |
| tabs::search_tab | cl_warnings_search_tab | ordered search positions |
| navigation_back::unnamed | cl_warnings_navigation_back | literal ID candidates, test IDs and repairs |
| nested_header::WRAPPERS | CL_WN_WRAPPERS | layout vocabulary |
| nested_header::no_bar | cl_wn_no_bar | effective visibility |
| nested_header::nested_header | cl_warnings_nested_header | first-child path |
| header_bar::NOT_THE_BAR | CL_WN_NOT_THE_BAR | shared consequence text |
| header_bar::OR_NO_BAR | CL_WN_OR_NO_BAR | shared opt-out text |
| header_bar::route_header | cl_warnings_header_bar | branch continuations, placed items and ordered omissions |
| title::title_twice | cl_warnings_title_twice | normalized heading, scopes and preceding headings |
| routeless_header::check | cl_warnings_routeless_header | route context, class rows and branch heading counts |
| launch::launch_identity | cl_warnings_launch_identity | fixed point over clocks, initial zeroes and launch values |
| launch::keep_gated_by_pending | cl_warnings_keep_gated_by_pending | kept resources and first warning per name and line |
| screens::idents | cl_warnings_idents | read occurrences in walk order |
| screens::screen_by_state | cl_warnings_screens | actions, transitive reads, choices and suppression |
| root_replace::router | cl_warnings_root_replace | launch reachability, pushed bindings and activation roots |

The producer lends checked syntax and analysis rows for one generation.
K allocates visit state, selects diagnostic spans and writes UTF-8 and
nine-word diagnostic rows into disjoint output loans. The caller publishes
only the returned prefix and releases the storage. A short loan requires a
fresh retry. A trap discards unpublished output. The parent owns scheduling,
ranking and the global cap. No visitor suspends or holds a loan after return.

See coverage.csv for actual progress. Run ./check.sh with RUST_TREE pointing
at the pinned checkout and compiler and scratch variables from PORTING.md.
