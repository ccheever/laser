# Resource projection

The table fixes the intended interface. See coverage.csv for implemented paths.
All identifiers below have the web_ prefix. Plan facts are borrowed from one
immutable generation. Writers take validated UTF-8 or validate it on entry.
Only a nonnegative length publishes bytes. The parent owns storage and drops
failed drafts. The census alone applies records and refusals.

| Rust in resource.rs | K | State and result owner |
|---|---|---|
| quote | resource_quote | Resources writes JSON escaped for an inline script |
| link_color, shadow_binding, has_live_style | resource_link_color, resource_shadow_binding, resource_has_live_style | Resources selects bindings from lowered facts |
| live, ordinary_live, transactional | resource_live, resource_ordinary_live, resource_transactional | Resources decides from active, style and request facts. Plan caches the turn decision |
| key_expr | resource_key_expr | Expressions supplies the lowered key. Resources writes the guard and signals finite use |
| children, view | resource_children, resource_view | Resources owns scope setup, child traversal and stable order. Census owns the view function table |
| repeat_keys_qualified | resource_repeat_keys_qualified | Resources decides key scope from instance, frame and delayed slot facts |
| slots | resource_slots | Plan retains reached slots. Cold region retains its own slots |
| RUNTIME, each_runtime | resource_runtime, resource_each_runtime | Resources owns the script constant and hook substitutions |
| script | resource_emit | Resources selects routing or mutation or builds a private activation. Page accepts it after census checks |
| expr, guarded | expr_print, guarded | Reexports owned by expressions and mutation |
| sources, decode, request_mount | sources_emit, sources_decode, sources_request_mount | Sources owns helpers, decode and mount |
| navigation_shell, outlet_key, pane_inputs | see below | Reexports of resource_heading |

| Rust in resource_heading.rs | K | State and result owner |
|---|---|---|
| heading_tag | resource_heading_emit | Resources folds bindings, checks finite roles and returns the first refusal or tag |
| navigation_shell | resource_navigation_shell | Resources walks selected baked arms and accumulates whether any visit exists |
| outlet_key | resource_outlet_key | Resources selects the first back node and first key. Plan caches even absence |
| pane_inputs | resource_pane_inputs | Resources selects the outlet for a split pane using active operand facts |

The public names in tests/support/feed.rs are test fixtures. TEXTS, Step,
schedules, reply, reply_keys, trace, trace_keys, app, Scenario, product,
replace_once and source stay in the Rust oracle.
