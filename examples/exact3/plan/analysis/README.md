# exact-plan-analysis

The interface below is the port target at fa6a2bcc. See coverage.csv for
the implemented subset and evidence.json for checks. Run ./check.sh in the
lane environment. ./check.sh bench compares page bit decoding and background
selection on an identical deterministic sequence, alternating optimized
Rust and K and checking every sample's checksum. Record raw times and
working storage before drawing any speed conclusion.

## Boundary and ownership

The caller lends an immutable plan, code, strings and facts for one call.
The analysis never mutates the plan. K owns traversal, the scratch cursor,
temporary collections, the ordered result and refusal. Only a successful
return publishes the result prefix. Insufficient capacity discards the
candidate and allows retry with fresh storage. A trap discards the whole
call with unknown work. The caller releases its loans and owns returned
copies. A device purpose and a surface name borrow the validated input.
There are no suspended jobs. The Rust adapter converts representations
and supplies backing storage. Generated bindings are build output.

| Rust module and public items | K counterpart and owner |
|---|---|
| lib TIMER_FIRE_LIMIT | PA_TIMER_FIRE_LIMIT in ROM |
| midi SOURCE, FIELDS, PORT_FIELDS, SENT_FIELDS and transport SOURCE, FIELDS | PA_MIDI_* and PA_TRANSPORT_* in ROM |
| orientation WORDS, ORIENTATIONS, ALL, types | PA_WORDS, PA_ORIENTATIONS, PA_ALL, pa_orientation selects mask |
| press_writes_router_at, press_writes_router | pa_press scans the first handler at a site or all handlers |
| type_zero, resource_placeholder | pa_zero, pa_placeholder own the candidate value |
| page reexports SOURCE, FIELDS, NAVIGATION_TYPES, GPU_TIERS, Page, default, from_bits, bits, in_background, gpu_tier, navigation_type, visibility_state, field | PA_PAGE_* constants, PlanPage, plan_page_* and pa_page projections of the caller's word |
| canvas_performance SOURCE, MAX_BYTES, NUMBERS, STRINGS, validate | PA_CANVAS_* and pa_canvas own the metric vocabulary and first diagnostic |
| delivery SOURCE, FIELDS, refuse_analysis, production, development_admitted | PA_DELIVERY_*, pa_refuse, pa_production, pa_admitted own metadata parsing |
| delivery BuildAuthority, PRODUCTION, development_linked, is_development | private authority tag, development constructor only in linked build |
| delivery Delivery, default, field, with_compat | pa_delivery owns default, projection and updated copy including executor and interpreted lists |
| device Device, DEVICES, DeviceGrant, is_device_line, device_grants, granted, keeps_no_answers, permissions_policy | PA_DEVICES immutable platform columns and rules, pa_device_line, pa_device owns ordered grants, errors, predicates and feature union |
| rows repeated | pa_repeated owns ancestry cursor |
| row_deps Input (Slot, Derive, Resource, PendingResource, PendingMutation, FailedResource, Clock), RowDependencies (inputs, outer_frames, opaque), row_dependencies | pa_dependencies owns tagged sorted set, depth mask, opaque flag and pending work |
| surface_record SOURCE, MAX_BYTES, HOST_FIELDS, oversize, answer, surface_name, decode, decode_published, keep_signature | PA_SURFACE_*, pa_oversize, pa_answer, pa_surface_name, pa_decode, pa_signature own parse, path and value construction |
| tools check, sends | pa_check and pa_sends own validation and instruction scan |
| viewport SOURCE, FIELDS, InvalidViewport, Viewport, default, sized, validate, field | PA_VIEWPORT_*, pa_viewport and pa_field construct and project facts, invalid status on refusal |
| viewport Fold, FLAT, validate, even_segments | pa_fold and pa_segments own grid validation, geometry and row-major output |
| viewport Preferences, NONE, from_bits, bits, color_scheme | pa_preferences canonicalizes the caller's word, pa_keyword supplies scheme |
| viewport Posture, from_keyword, from_bits, keyword, Update, DisplayMode, Pointer, Hover, Gamut, Contrast and their keyword methods | pa_posture and pa_keyword own enum tags and CSS vocabulary |
| viewport_reads Constant, Comparison, Media, both holds methods | tagged scalar, fact and opcode, pa_holds and pa_query own comparison and CSS text |
| viewport_reads Reads, default, of, of_codes, any, reads, key, comparisons_for, media_for, media | pa_reads owns operand stack, reachable bodies, comparison order and whole flags. pa_project owns fact filters and output |
