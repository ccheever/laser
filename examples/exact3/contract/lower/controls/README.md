# Control lowering

The public API is the first four rows. The remaining rows specify the
crate-private calls for elements, attributes and diagnostics. See
coverage.csv for the implemented subset. Names in braces correspond
in order. All operations are synchronous.

| Rust | K | State and publication |
|---|---|---|
| fields::Profile (Web, Terminal) | ClProfile (0, 1) | Job owns profile, Web is the default |
| controls::PICKER_ADMISSION | CL_CONTROLS_PICKER_ADMISSION | Immutable K bytes |
| controls::accept_tokens | cl_controls_accept_tokens | K writes normalized tokens in order into a caller loan |
| controls::media_accept | cl_controls_media_accept | Pure predicate on borrowed UTF-8 |
| controls::{canonical_type_attrs,range_attrs} | cl_controls_{canonical_type_attrs,range_attrs} | K selects replacements, builder retains source spans |
| controls::{check_material_placement,check_link_interactions,check_search_results,control,check_nesting,check_progress,check_zero_size} | cl_controls_{check_material_placement,check_link_interactions,check_search_results,control,check_nesting,check_progress,check_zero_size} | K chooses first failure and control kind |
| controls::{FULL_WIDTH,CONTAINED,tag,native_tag,native_row} | CL_CONTROLS_{FULL_WIDTH,CONTAINED}, cl_controls_{tag,native_tag,native_row} | Immutable descriptor rows |
| Lowerer::control_word, controls::derived_rows | cl_controls_{control_word,derived_rows} | K orders additions, job retains builder IDs |
| controls::{button_context,is_badge}, Lowerer::check_native_button | cl_controls_{button_context,is_badge,check_native_button} | K owns contextual exclusions, branch products and face checks |
| fields::{placeholder_refusal,placeholder_hint,disables,textfield_elsewhere}, Lowerer::field_appearance | cl_fields_{placeholder_refusal,placeholder_hint,disables,textfield_elsewhere,field_appearance} | K selects appearance, diagnostics and implied edits |
| Lowerer::{button_appearance,painted_radio_group} | cl_buttons_{button_appearance,painted_radio_group} | K owns ButtonSite decision, reason, migration and group default |
| menus::{check_menu_placement,check_menu_remove,check_menu_keys,check_invoker,implied_closedby}, HR | cl_menus_{check_menu_placement,check_menu_remove,check_menu_keys,check_invoker,implied_closedby}, CL_MENUS_HR | K owns grammar, shortcuts and defaults |
| Lowerer::check_menu_shapes | cl_menus_check_menu_shapes | K owns row order, repeated and exclusive alternatives, alert decision |
| menu_rows::Parent::{Popover,Section,step}, notes | cl_menu_rows_step, cl_menu_rows_notes | K owns placement transition and target classification. Caller restores parent at exit |
| popover_surface::{implied,check_authored} | cl_popover_surface_{implied,check_authored} | K owns branch defaults and reserved attribute check |
| alert_parts::check_authored, Lowerer::alert_parts | cl_alert_parts_{check_authored,alert_parts} | K selects grouping and ordered edits, caller holds node generation |
| Lowerer::heading_style | cl_headings_heading_style | K selects expressions and ordered binding requests |
| tips::check | cl_tips_check | K selects first refusal or symbol service request |

The job lends checked syntax, spans, producer responses and independent
output storage. No borrowed view escapes. Discard scratch on capacity
failure and retry against the same generation. Only the job publishes
successful prefixes and releases the generation after the final reader.

## Run

With the pinned port environment and RUST_TREE pointing at Exact3, run
`bash check.sh`. This builds the library, harvests fresh replies, compares
both committed files, tests native, sanitizers, Pilot and Wasm, runs both
crates through the adapter, checks bypass detection and seeds K faults.
The command writes [evidence.json](evidence.json). The full run also invokes the three normally ignored operand-limit cases in both binaries and checks that every observed packet was replayed. The optional
`bash check.sh bench` stops after the optimized media workload.
`bash check.sh k-only` uses the committed inputs without the Rust checkout.
Only `bash check.sh harvest` updates the committed TSVs.
`python3 -B oracle/anatomy.py` runs the supplemental joined fixture.

Use the parent's oracle/groups.py and [sources.txt](sources.txt) for
production order. The group check uses the parent's base and schema
snapshot, syntax state, tag lookup, numeric conversion and the numeric
literal function from values. The dependency files under vendor are
byte copies from the lower snapshot. The root assembler deduplicates
those paths. The controls adapter installs with
`oracle/adapter/install.py`'s `install(lower)`, where lower is the
scratch copy of contract/lower/src. It expects generated cl_ffi bindings
for cl_controls_run and the two public picker functions.

## Ownership at the call

The caller lends a checked tree of source occurrences. Each record starts
with an absolute little-endian u32 end offset, one byte of kind, and a
little-endian u32 UTF-8 byte length. Text comes next, then child records
up to the end. Offset zero is the root. The root's children start with
the auxiliary argument and the attribute list. Attribute flags distinguish
written, implied and class rows. Expression records carry the alternatives
that affect a decision. A separate occurrence-to-span map retains identity
when the same attribute is both authored and composed. The packet format
is internal. Its envelope check validates boundaries and UTF-8. The caller
is responsible for typed child arities and the current generation.

K owns the decision, branch stacks, face products, string parsing,
diagnostics and edit order. These functions have no persistent work meter,
suspension or cancellation point. An output length publishes the successful
prefix. CL_NONE requests fresh capacity and CL_NONE minus one rejects the
envelope or selector. A diagnostic begins with byte 255, the blame offset,
the error identifier, a zero separator and the message. Offset-only replies
use the operation's own schema. Request replies let the job supply class
and child projections or composed motion before the final decision.

The adapter converts syntax, plan IDs and spans, materializes selected
attribute and node edits, invokes external services and stores ordered
replies. The owning modules supply class expansion, omission of inherited
rows, grouped sheets, theme and animation composition, keyframes, icon
declarations, scrolling and overflow observations, symbol validation for
tips, expression compilation and plan publication. Native motion parsing
uses the K grammar directly. Static Rust descriptors borrow immutable
storage. Only the original constants are installed at build time.
All other methods enter K on each call. Private helpers in the replaced
Rust modules are retired in the scratch adapter.

## Evidence scope

The counts cover nine modules of contract-lower. All Rust test sources
stay in their original groups. The observer runs the original function
bodies in a scratch copy, with extra private probes. It records unique
calls and complete observable decision replies. The public picker example
links an untouched Rust library. The integrated pass uses a separate copy
without the observer or extra probes for both stock suites. Afterwards
it adds the probes, traces the generated bindings and deliberately blocks
each of 40 operations separately. These probes are counted separately.

Scaffolding has 1,505 lines directly under oracle, 834 in oracle/adapter
including capture, and 13 in check.sh. The two TSVs hold data. Generated
bindings and the vendored dependencies are excluded from the 1,998 lines
of controls K and from coverage credit.
