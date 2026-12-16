# Control lowering

The public API is the first four rows. The remaining rows specify the
crate-private calls for elements, attributes and diagnostics. See
coverage.csv for the implemented subset. Names in braces correspond
in order. All operations are synchronous.

| Rust | K | State and publication |
|---|---|---|
| fields::Profile (Web, Terminal) | ClProfile (0, 1), cl_fields_default | Job owns profile, Web is the default |
| controls::PICKER_ADMISSION | CL_CONTROLS_PICKER_ADMISSION | Immutable K bytes |
| controls::accept_tokens | cl_controls_accept_tokens and cl_controls_accept_part | K writes normalized tokens in order into a caller loan |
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
The full run writes fresh evidence under
`$CARGO_TARGET_DIR/lower_controls/evidence.json`. It also runs the
normally ignored operand-limit tests in both binaries and checks that
every observed packet was replayed. The lead stages a copy without an
evidence file to receive a copy of that output. The optional
`bash check.sh bench` stops after the optimized media workload.
`bash check.sh k-only` uses the committed inputs without the Rust checkout.
The driver compares fresh captures against both TSVs without modifying them.
For a deliberate refresh, review picker.log and test.tsv in the scratch
directory. The driver validates the committed per-file sweeps even on
a clean target. Each record identifies its seed, tool, compiler, sources,
shared and vendored inputs, builder, test code and the selected vectors.
A changed input triggers a new sweep of the affected family with two jobs
and a small K-only replay before its full replay. The full check still
runs the 14 independent audit mutations every time. The adapter loan
sweep has a separate record because only the adapter joins that export.
Reserve `bash check.sh resweep` for the coordinated freeze.
`python3 -B oracle/anatomy.py` runs the supplemental joined fixture.

Use the parent's oracle/groups.py and [sources.txt](sources.txt) for
production order. The group check uses the parent's base and schema
snapshot, syntax state, tag lookup, numeric conversion and the numeric
literal function from values. Color and motion files match the parent
vendor tree. The base files are checked against the latest published
snapshot, including the shared math used by motion. The assembler deduplicates
those paths. The controls adapter installs with
`oracle/adapter/install.py`'s `install(lower)`, where lower is the
scratch copy of contract/lower/src. It expects generated cl_ffi bindings
for cl_controls_run, cl_fields_default, cl_controls_accept_tokens,
cl_controls_accept_part, cl_controls_media_accept and cl_controls_loan.
For the Rust adapter append `oracle/adapter/loans.lsrk` after the ordinary
join as `adapter_program()` does. The parent K job consumes checked syntax
directly and has no Rust loan adapter.

## Ownership at the call

Public picker inputs longer than 1 MiB use bounded loans. On a list,
K publishes the bytes to append, the last non-whitespace byte count
and the end of each token. Rust owns the growing Vec and passes the
two u64 byte counts to the next call. The media check validates the
prefix with the first chunk and lends that same prefix with successive
subtype chunks. Reply growth saturates at the ABI maximum.

For menu removal, menu keys, field appearance and headings, the adapter
also lends individual fields longer than 128 bytes in UTF-8 chunks of
at most 1 MiB. K carries the state across chunks. These four replies
never quote the original field. K produces a short spelling that gives
the same control decision, then runs the ordinary dispatcher on the
projected tree. The menu state retains one spelling of each repeated
modifier. The heading state tracks the exponent, decimal position, 64
significant digits and a sticky digit for rounding ties. Field appearance
tests a finite set of short string literals. Long values cannot match any
of them. The original syntax stays with the caller.

The projected record tree still uses u32 offsets. A tree with more than
4,294,967,295 projected bytes, or a single field that large in an operation
without this projection, cannot cross this interface. The streaming test
uses a repeated 1 MiB loan followed by a suffix. It does not construct
a multi-gigabyte Rust syntax tree.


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
The default surface operation returns code 4 when a conditional class
arm violates the checked-input contract. The adapter restores the Rust
panic after the absence, menu and authored-surface guards.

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
it adds the probes and traces the generated bindings. A separate process
skips each entry by returning an empty reply, false, or the wrong profile.
The probes compare private replies to the reference trace before decoding
and check public results directly. A second negative run for every
operation substitutes the exact Rust answer. The adapter verifies the
native call completed on the same thread. Neither stock suite reads
those reference answers.

The seeded generator streams fresh Rust observations to the native K
library. It checks valid and invalid picker bytes, every Unicode scalar's
whitespace classification, menu placement, removal and key grammar, file
inputs, local drop types, field appearances, heading levels, transitions and animations.
The seed and the failing packet identify the first mismatch. Numeric
results here are public strings or decision codes. NaN payloads are never
compared. Raw UTF-8 bytes and all other reply bytes must match exactly.
The separate motion math harness compares each entry against libm 0.2.16
by bits, including signed zeros, and treats two NaNs as equal. Counts
and maximum ULP differences against platform math are host measurements.

Scaffolding, captured data, generated bindings and vendored dependencies
are excluded from the controls implementation and coverage totals.
