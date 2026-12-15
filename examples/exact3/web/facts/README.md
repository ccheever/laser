# Publication facts

This group owns the seven implementation files and two test inputs
assigned to facts in [GROUPS.tsv](../GROUPS.tsv). Names here specify
the target interface. See [coverage.csv](coverage.csv) for actual progress.
Each function name below has the prefix `web_`. Use the single shared
[types.lsrk](../types.lsrk) from the lead for cross-group descriptors.

| Rust items | K entry points and ownership |
| --- | --- |
| plan::Plan, new, Deref, unselected, selection, for_projection, select_timers | plan_new and plan_* views borrow immutable exact_plan rows and establish an owner for every publication's WebFacts, WebTimers, locations and idref tables. Release view-local state at publication end. |
| Timers, iter, is_empty, Index, TimerIter | timers_* maps each view index to a row in input order. The plan retains the rows. |
| RouterCache, for_publication, evaluation_router, boot, route_table, route_index, route_pattern | router_* and plan_* retain a router for an equal publication key and memoize route lookups. Release on key change. |
| Facts, copy_to_selection, local_style_turn, ConstantDerives, new, hash, Deref, ColdRegion | facts_*, constants_* select which immutable tables to share, retain digest and cold-region rows, and own per-view flags. |
| handler, baked_arms, route_arm, baked_arm, baked_site, baked_path, view_nodes, view_bindings, view_handlers | plan_* filters the indexed view using guard and handler overrides without changing source IDs. |
| children_all, children, uses_at, slots_at, nodes_at, regions_at | plan_* reads ordered child, component and binding indexes populated once by the plan owner. |
| snapshot::MonospacePlatform, Platform and StyledPlatform measure, open_engine, Snapshot::read and settle, navigation | snapshot_* computes metrics, requests engine and input reads, owns settlement and navigation results and releases on refusal or cancellation. The host performs requested reads only. |
| baked_arms::mark, branch | baked_mark and baked_branch select immutable Boolean answers and guard projections. The publication owns the ordered marker table and releases it after applying the plan edits. |
| list_maximum::Carrier, runtime, route_helpers, limit, contains, admit, write, without_carrier, visit | list_maximum and list_* own the checked-list writer and helper demand. The script owner publishes complete output. |
| list_hint::Hint, Cache, collect_cached, attach | list_hint_* owns the ordered hint table and invalidation. The result owner consumes edits. |
| address_check::Sink, PROPERTIES, url_arguments, carries, diagnostics | address_* owns the URL argument and diagnostic tables in plan order. |
| address_payloads::has_credential_events, control, seeds, attach | address_payloads_* walks endpoint dependencies and emits graph edits. The graph owner applies them on success. |

The tests in baked_arrangement.rs and list_decl.rs remain unmodified Rust.
A check limited to a guard or a writer cannot claim the surrounding
publication tests as replayed.
