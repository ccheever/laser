# Contract analysis in Laser K

Experimental interface at Exact3 fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f.
The table names the target interface. See coverage.csv for implemented scope.
Source the lane environment and run `./check.sh` or `./check.sh bench`.

| Rust public surface | K counterpart | Owner |
|---|---|---|
| Related { span, note }, AnalyzeError { id, message, span, related }, Display | ca_related, ca_error, ca_display | K builds ordered diagnostic bytes and references the input span table |
| Analysis {}, check, check_all | ca_check, ca_check_all | K publishes empty success, first or all errors |
| check_surface_arguments, check_routes_root | ca_check_surface_arguments, ca_check_routes_root | K walks authored components and root declarations |
| read_after_assign | ca_read_after_assign | K owns path guards, writes, call stack and provenance |
| send_assigned, warnings | ca_send_assigned | K owns per-action branch history and suppression |
| resource_clock_warnings | ca_resource_clock_warnings | K owns the liveness fixed point |
| chord_codes, declares_shortcuts | ca_chord_codes, ca_declares_shortcuts | K owns modifier ranges, key mapping and scan |
| check_shortcut_keys, check_windows_shortcuts | ca_check_shortcut_keys, ca_check_windows_shortcuts | K resolves literals, orders and deduplicates findings |
| check_properties | ca_check_properties | K owns bound names and visited definitions |
| SuggestionCheck { Keep, Widen, Drop }, check_suggestions | ca_check_suggestions and result tags | K owns slot sets, abstract values and evaluation budget |
| footprint, EffectFootprint { owned_slots, read_shared, write_shared, sources, mutations, nav_verbs, capabilities, touches_focus, touches_layout_visible, arms_timer, reads_clock, uses_shared_queue }, is_isolated | footprint.lsrk, ca_effect, ca_is_isolated | K owns ordered sets and flags |
| ActionFootprint { writes, capabilities, nav_verbs, unresolved, visited }, ProgramFootprints { components, root, actions, clock }, compute_footprints | ca_action, ca_compute_footprints | K owns traversal and witness chains |
| FrameVerdict { Checked, Unknown }, check_only_writes | ca_check_only_writes and verdict tags | K selects first violation and publishes evidence |
| Locality { ComponentLocal, WholeProgram }, check_locality | ca_check_locality and locality tags | K owns isolation and matching |
| expr_read_slots | ca_expr_read_slots | K owns scoped closure |
| contract_types reexports HANDLERS, is_handler, handler_payload, handler_arity, handler_accepts, handler_arity_message | ct_ prefixed dependency queries | contract-types owns event vocabulary and type information |

The caller retains the typed document, external declarations, span identities
and backing loans across each synchronous call. K allocates scratch entries,
decides every analysis result and selects the published prefix. The caller
discards all output on insufficient capacity or trap, releases the loans
and retries with fresh storage on capacity refusal. A trap has unknown cost.
No references escape. Rust materializes the ABI return types.
