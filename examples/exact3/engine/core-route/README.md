# Core route

Experimental mapping at fa6a2bcc. See coverage.csv for verified scope.
Run ./check.sh with the lane environment. Use ./check.sh bench for paired samples.

| Rust | K | Ownership |
|---|---|---|
| web_entry_url, canonical_url, check_open_patterns | cr_web, cr_canonical, cr_patterns | K builds declarations and borrows Plan rows |
| Routes, new, table | cr_new and route table | K owns checked configuration and shape validation |
| presentations, splits, window_policies, detents, identity_queries | cr_metadata | views into route configuration |
| Routes::canonical_url, entity_key, resolve_redirect | cr_canonical, cr_entity, cr_redirect | K owns resolution, policy and fallback |
| from_launch, from_launch_rooted, launch_refusal, launch, launch_rooted | cr_launch | K chooses root mode and keeps refusal |
| value, entry_value, entry, router | cr_value, cr_entry_value, cr_entry, cr_router | K constructs and validates records. Caller owns published values |
| selected, Selected, over, tab_return | cr_selected, cr_over, cr_return | borrowed stack, K counts reads and offsets |
| back_top_visit, back_popped_visits | cr_back | K selects suffix and publishes visit IDs |
| spelled | cr_cache | one record identity and cached optional result. Host invokes closure |
| active_split_layout, compute_column_rects, encode_uri_component, open, project_stacks_for_viewport, replace_entity, reset, top | route_run operations | re-export from exact-route |
| ActiveSplitLayout, ColumnRect, Entry, HingeRect, Router, SplitSpec, StackPresentation, Table, ViewportGeometry, WidthClass, PLACEHOLDER_VISIT_BIT | route geometry and region values, high bit | exact-route re-exports |

Lend bytes only for the duration of a call. Discard candidate state on trap.
