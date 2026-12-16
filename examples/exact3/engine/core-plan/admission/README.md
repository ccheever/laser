# Plan admission

The [group plan](../PLAN.md) fixes the layouts, join order and lifetime of the plan. The table distinguishes implemented slices from pending provider calls. [Coverage](coverage.csv) records which parts have executable evidence. A re-export belongs to the module that implements it.

| Rust definition | K surface | State and release |
|---|---|---|
| ListPlacement { count, shift, end_slack } | CpListPlacement | The mounted list publishes a count and two raw f64 payloads. Readers get a copy. |
| Links { product, clipboard, style_column, property_mask, body, opcodes, layout, run, styles, routes, regions, clips, data, fetches, theme, columns, native } | CpLinks | The product retains immutable dispatch tables and column ids. Admission borrows them synchronously. |
| AdmissionSite { Node, Handler, ModuleSource, Send, Binding, NodeBinding, Resource } | CpAdmissionSite | The scan emits ordered sites by value. The caller copies retained diagnostics. |
| direct | cp_direct | Borrow code. Return bit 32 plus the operand, or zero. |
| needs_session | cp_needs_session, cp_admission_usage | Read plan lengths and ordered keys. Ask for opcode support only when needed. |
| build_layout_driver (internal) | cp_admission_driver | K chooses the driver and requests each transformation. The provider moves the box on each request and retires it on failure. |
| needs_data, uses_data, needs_failure_records | cp_needs_data, cp_uses_data, cp_needs_failure_records | Borrow plan and count keys. Presence includes zero uses. |
| require_supported | cp_require_supported | Borrow missing counts. The caller owns the returned reason. The lists provider supplies ordered advice. |
| translate | Pending cp_admission_translate | Rust creates the scan and invokes the styles provider to write the wire image. |
| boot_refused (internal) | cp_admission_boot_refused | The caller keeps the formatted refusal or public layout key. |
| appkit_command, needs_property_words, sets_root_font | cp_appkit_command, cp_needs_property_words, cp_sets_root_font | Synchronous name, binding and usage tests. |
| Links::with_clipboard_writer, in_column | cp_links_with_clipboard_writer, cp_links_in_column | The first returns the updated property mask, the second a copied link record. Rust keeps const calls. |
| Links::admitted_tables_mask, selection | cp_links_admitted_tables_mask, cp_links_selection | Pure link queries. The high half of the u128 table mask is zero at this pin. Rust keeps const calls. |
| Links::admit, admit_appkit, admit_on | cp_admission_host, cp_admission_presenter, cp_admission_lookup | Select the presenter and request lowerings in order. The caller retains the Lower payload. Rust runs the scan. |
| Links::admit_with_sites, admit_with_binding_sites | cp_admission_binding_site | Filter to the two binding variants. Rust invokes the visitor and retains the diagnostics. |
| Links::admit_selected, admit_linked | cp_links_admit_linked | Loan convention only. Rust creates the scan, keeps the counts and carries the original error. |
| Links::check_code | cp_links_check_code, core_admission_count | K selects and aggregates both gaps. Rust supplies the decoded instruction and formats keys. |
| inspect, inspect_selected (internal) | cp_inspect_selected, cp_admission_instruction, cp_admission_command, cp_admission_send, cp_admission_review | K selects the page validator, counts instructions, classifies sends, commands, routes, timers, surfaces and gaps, and walks sorted support requests. Rust validates, visits plan rows, evaluates bindings and nodes, and publishes the admission. |

## Re-export index

Each row refers to the defining K group or dependency by the Rust module path. The lead tracks each provider's K spelling and availability in the group directories. These names add no local state.

| Provider | Rust surface |
|---|---|
| public module | vocab |
| public module | clipboard_identity |
| public module | native_tables |
| public module | presentation |
| catalog | IMAGE_NODES |
| catalog | AdmissionHost, CATALOGUE |
| public module | baked |
| code | admit_clipboard, clipboard_command, clipboard_module, clipboard_writer_required, derive_evaluation_order, native_action_entries, resource_evaluation_order, ClipboardSite |
| code | active_press_cue, binding_closed_values, binding_literal_value, closed_string_words, closed_values, closed_words, display_toggles, has_press_action, literal_numbers, optional_displays |
| public module | paint |
| computed | bind_border, bind_guarded_border, bind_guarded_style, bind_painted_style, bind_scalar_style, bind_selected_style, bind_style, display_forms, flex_columns, forms, guard_calls, guarded_forms, literal_value, math_px, open_style_supported, parse_scalar_open, solvers, BoundStyle, Declaration, GridLink, StyleLink, StyleUnit, SCALAR_STYLES |
| exact_core::style_ir | Direction, StyleValue |
| exact_core_data | Capability as WorkCapability, Due, Events as WorkEvents, Failure as WorkFailure, Issued as IssuedCall, IssuedHttp, Target as WorkTarget, TicketState |
| exact_core_eval | untyped, ReadSite, Trap |
| public module | live_time |
| panels | native_bar, tabs |
| queries | any_command, app_source_names, app_sources, back_guards_required, dialog_commands_required, haptic_commands_required, has_app_sources, list_seek_required, needs_dialogs, never_wakes, root_font_command_required, surface_resource_reads |
| exact_core::layout_seam | read_border |
| exact_core::style_ir::named | NAMED_STYLES |
| sites | ancestor_nodes, bound_overflow, bound_overflows, button_box, clock_minutes, needs_clips, Site |
| public module | visibility |
| state::hooks | ActionHook, CanonicalPlanOptions, RootSettings |
| state | boot_linked, boot_product, boot_selected, direct, needs_session, types_compatible, ActionError, Admitted, CarryReport, OwnerBlock, Session, TabGuardVerdict, TerminalCarry, WindowFeedback, MAX_CLOCK |
| vocab | Column as StyleColumn |
| columns | carried_kind, needs_columns, ColumnLink, COLUMNS |
| exact_core_data | host_facts |
| exact_core_data | kept |
| exact_core_data | terminal_surface |
| exact_core_data | viewport as viewport_data |
| links | bound_clips, keyed_regions_with, needs_layout, regions_with, BodyLink, ClipUnit, IntoPlan, KeptLinks, LaunchRoute, PlanRef, Product, RegionOccurrence, RegionOccurrences, RegionRender, RegionShape, Repeated, RouteLinks, RouterCheck, RunLink, SourceLinks, ThemeLink, BORDERS, BOUND_STYLE, CALL_SENDS, CARRIED, CENTERED_CAPTION, CLIPBOARD_WRITER, CLIPS, COMPONENTS, CONTROLS, DECODE_COMPONENTS, DISPLAY_TOGGLE, GUARD_CALLS, HIDDEN_TEXT, HOST_COMMANDS, HTTP_SENDS, IMAGES, KEYED_REGIONS, LAUNCH_ROOTED, LISTS, LITERAL_COLOURS, MOUNTED_STYLE, NATIVE_BAR, OPTIONAL_DISPLAY, PAGINATED, PAINT_ORDER, PROPERTY_WORDS, READS, REGIONS, ROOT_FONT, ROUTES, SCHEDULED, SCHEDULED_HTTP_SENDS, SCROLL_ACTIONS, SOURCES, STATEFUL, STYLED, TABS, THEME, TIMERS, UNREAD_ROWS, VIEWPORT_MINIMA, WINDOWS |
| regions | DescriptionMargins, RegionLinks, RegionTree |
| theme | family as theme_family, fixed_literal as theme_fixed_literal, FULL_THEME |
| public module | lists |
| tags | needs_conditional_descriptions |
| translate | mount_order |
| exact_core::vm | Admission, Counts |
| style_selection | grid_column_count, grid_guard_in_scope, grid_style_links, grid_template_id, grid_templates, measures_typography, needs_offset_bases, needs_paint_order, plain_text_style, selectable_group, selectable_text, selection_binding, style_operand, suppress_focus_ring, unread_rows, unread_style, unsupported_blocks, uses_selection_group, uses_text_selection, OffsetLink, OFFSET_BASES, POSITIONED_VIEWPORT_GEOMETRY |
| translate | linked_declaration, linked_literal, names_text_style |
| display_scope | display_in_scope, DisplayScope |
| native_tables | is_refresh_owner, node_binds_refreshing |
| admission_support | AdmissionSite |
| admission_support | needs_data, needs_failure_records, require_supported, translate, uses_data |
| tier2 | all public items |
| columns | TAB_COLUMNS |
| state | delivered_interval, delivered_regions, delivered_rows, delivered_tabs, delivering, delivers, DeliveredRegion, DELIVERED |
| tabs | tab_panels, tab_regions_with, tab_regions_without_windows, TAB_REGIONS |

## Ownership in the scratch build

`selection.lsrk` dispatches the layout chain. The adapter advances the borrowed usage iterator, answers opcode queries and moves the driver box through the requested provider. A provider error consumes the box and stays with the caller. `direct.lsrk` decodes only the six-byte shape. A present zero is distinct from absence.

`lookup.lsrk` issues requests to catalogue, terminal, lists, theme and unread providers. The Rust overlay supplies the provider payloads. Keys are already valid UTF-8 from Rust strings. A lookup reply can accept a catalogue payload or create metadata. The mask, host and property predicates are in `links.lsrk` and `entry.lsrk`.

`instructions.lsrk` checks both array indices and both additions before updating either count. A send carries independent range, signature and scheduling findings, at most one link failure and a site flag. The caller maps those bits to diagnostic keys. `inspection.lsrk` also owns the evaluator decision and failure-record gap.

`vendor/core/admission.lsrk` orders and accumulates borrowed key spans. `findings.lsrk` consumes a reply per distinct key, skips the provider for a known duplicate layout, and updates missing counts. Late binding, window, viewport and caption findings use the same book. A malformed reply discards the unpublished book. The overlay supplies a byte pool and word vector, grows them on request and materializes the two BTreeMaps for the remaining Rust providers. The vectors retire at conversion. A successful loan stays live through support checking. See [the lead note](NOTES.md) for the lifetime boundary.

`support.lsrk` supplies data and failure predicates, list advice selection and error composition. Core formats its missing map and debug verdict. The K repair step validates every borrowed key span and calls the lists group’s repair functions once per key and once per suffix. The overlay retries on a short buffer. Rust owns translation and the rest of inspection, including the allocated binding facts, region and style checks, node traversal, visitor ordering and delivery. No ownership credit is assigned for these operations.

## Reproduction

Run `./check.sh` from this group with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. The parent pin helper also accepts EXACT3_PIN and LASER_COMMIT. Use `./check.sh bench` for alternating decoder samples. Build products, generated bindings, instrumented test copies, Rust overlays and logs stay under CARGO_TARGET_DIR/admission. The production join uses `join.txt`. The standalone runner projects the shared CpLinks once and normalizes tabs to two spaces in the generated test source.

The harness compares Rust responses with native K before replaying committed vectors on optimized, checked and Pilot builds and in Node on wasm32. The fixture observer runs separate copies that record successful plans. The package comparison runs untouched Rust tests in stock and adapted workspaces, compares every named outcome and hashes the candidate census bytes. A matching pre-existing ledger failure leaves `integrated` false. Treat that field and the two recorded Cargo exits as the integration result. The two direct CoreSession cases additionally use the unchanged core-layout leaf source in a separate Rust driver. The native title test uses the exact_native configuration.

Scaffolding consists of 1,096 lines of Rust oracle code, 514 Python runner lines, 11 JavaScript lines and 277 K test lines. The adapter adds 290 lines of Rust fragments and 130 lines of Python overlay generation. Counts exclude vectors, generated bindings, check.sh and dependency snapshots.
