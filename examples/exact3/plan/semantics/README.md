# Plan semantics

Experimental interface for plan/src/lib.rs and plan/src/components.rs at
fa6a2bcc. This table specifies the target. See coverage.csv for delivered
behavior. Adjacent groups supply the public modules and reexports below.
The lead owns types.lsrk. Join order follows PLAN.md.

| Rust surface | K counterpart | Owner |
|---|---|---|
| asm, bytecode, is_literal | plan_asm_*, plan_bytecode_*, plan_is_literal | code |
| builder, generated::* | plan_builder_*, Plan*Row, plan_*_read and codecs | builder, schema, codec |
| bytes, pool, entry_identifier | plan_reader_*, plan_writer_*, plan_strings_*, plan_entry_identifier | lead |
| units, Units, collection, launch_set | PlanUnits, plan_units_*, plan_collection_*, plan_launch_set_* | account, collection, launch |
| page, shared, value, HeapStr, InlineStr, Items, Str, Value, mismatch | PlanPage, PlanHeapStr, PlanInlineStr, PlanItems, PlanStr, PlanValue, plan_mismatch | values |
| strings, i18n, surface_arguments | plan_validate_texts, plan_compile_message, plan_undeclared | texts |
| StrId, IconPathId, Code, Bytes | PlanStrId, PlanIconPathId, PlanCode, PlanBytes | session owns pools, descriptors copy by value |
| IconPathId::raw_for_icon, Debug | plan_raw_for_icon, PLAN_ICON_DEBUG | icon reader only |
| PlanError, CodeError, CodeError::at | same names with Plan prefix for code, PLAN_* tags in declaration order, plan_code_error_at | lead owns the tags, plan_semantics_display formats the borrowed labels and payloads |
| MAX_SITE_DEPTH, STATIC_PAGES, ACTIVITY_PLACEMENTS, HAPTIC_KINDS, RUNNER_OWNED_SOURCES, SERVING_ORIGIN, MISSING_SERVING_ORIGIN | PLAN_ constants with same suffix | immutable K data |
| is_portable_asset_path, is_css_family_name | plan_is_portable_asset_path, plan_is_css_family_name | caller lends UTF-8 |
| is_account_source, account_source, runner_owned_source, host_owned_source, account_field | plan_is_account_source (both names), plan_runner_owned_source, plan_host_owned_source, plan_account_field | caller lends UTF-8 |
| ResourceSource (Ordinary, Runner, Account, CredentialedFetch, AccountDependent), unscoped, host_owned, account_scoped | PlanResourceSource (0 through 4), plan_unscoped, plan_host_owned, plan_account_scoped | caller holds classification |
| Plan::list_maximum, list_length_violation, pagination, persistable, owner_region | plan_list_maximum, plan_list_length_violation, plan_pagination, plan_persistable, plan_owner_region | borrowed plan, zero means no maximum, PLAN_NONE means no row |
| Plan::validate_semantics, validate_mutation_slot | plan_validate_semantics, plan_validate_mutation_slot | read-only validation, private DFS stacks and colors |
| Plan::is_component_region, component_action_prop, def_frame, use_frame, component_prop | plan_is_component_region, plan_component_action_prop, plan_def_frame, plan_use_frame, plan_component_prop | read-only, row indices and packed (def low, index high) |
| Plan::validate_components | plan_validate_components | K owns region indices, edges, walks, visit state and first error |
| Plan::redecode | plan_semantics_terminal for surface selection | pending K codec, Rust still stages bytes and new plan |
| Plan::without_compiled_values, clear_account_initials | plan_without_compiled_values, plan_clear_account_initials | new data and reference map in candidate |
| Plan::hatch_platform_bit, add_hatch, handles_hatch | plan_hatch_platform_bit, plan_add_hatch, plan_handles_hatch | immutable masks, candidate owns inserted strings and rows |
| Plan::package_extensions, view_event_name, view_named, fetch_named, fetch_parts, module_named | plan_package_extensions, plan_view_event_name, plan_view_named, plan_fetch_named, plan_fetch_parts, plan_module_named | borrowed plan, caller owns result indices |
| Plan::add_view, set_module_substitute, set_tool_face | plan_add_view, plan_set_module_substitute, plan_set_tool_face | exclusive candidate owns interning and edits |
| Plan::with_design | plan_with_design | codec supplies structure and live mask, result borrows next or owns private remap |
| Plan::resource_each, route_guard_resources, route_hold_slot, route_static_pages | plan_resource_each, plan_route_guard_resources, plan_route_hold_slot, plan_route_static_pages | loaned codes or indices, client owns result arena |

The decoder or builder publishes a candidate only after structural and
semantic validation. It retains all lent input until every reader returns.
Ordinary failure returns the first PlanError. Release local scratch on every
exit. Drop unpublished edits on refusal, cancellation or trap and retry
from the last publication. There is no resumable work charge in these rows.

Run ./check.sh with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, RUST_TREE and
CARGO_TARGET_DIR from the lane environment. Use ./check.sh bench for the
portable asset path workload. Compare alternating optimized calls on the
same corpus, including a repeat Rust control, paired median and quartiles.
Retain shipping Rust on a loss or unresolved comparison.

## Integration boundary

Run ./check.sh build for a Rust-free production build. Use snapshot 002
text from ../vendor/base once. The schema group's K-generated accessors
are frozen under oracle/typed.lsrk for that build. See NOTES.md for the
production order and error mapping. Both a standalone join and the lead
record import experiment run. The Wasm subset covers source predicates,
paths and CSS names.

The runtime adapter replaces the component module and redirects the
public semantic validator, table queries, string predicates, resource
classification, data compaction, design edits and package helpers in
a scratch copy. The original test files are unchanged. All component
logic is in K. The lib.rs row is partial. Rust supplies the codec's
structure images and value mask, runs encode/decode for redecode, owns
the Rust Plan and Cow carriers and materializes publication from K
results. K handles IconPathId conversion and redaction, CodeError::at
and PlanError::Display. Rust supplies trait signatures, enum projections,
derived Debug, the Error marker, public type declarations and constants.
Their K counterparts use the lead layouts. Uncalled original
private validators in the overlay carry no coverage. The semantic
adapter assumes structurally admitted input, just like its caller.

## Scaffolding

The 1,252 production K lines exclude 1,458 generated schema lines,
848 Rust oracle, probe and benchmark lines, 1,008 adapter lines (Rust,
Python and K), 22 private-state K test lines, 28 Wasm runner lines,
a 278-line Python driver, the 11-line launcher, 84 generated layout
lines and a 19-line mutation runner. Generated bindings and the row
packer output live in scratch. The component vectors are also committed. The evidence file records counts, digests and commands.

## Replaying the component mutation audit

From this directory with the tools on PATH, run the following. In
a checkout without a lane, omit the source command inside --run and
provide LASER and TMPDIR in the environment.

```
kmutate components.lsrk --root .. --jobs 2 --timeout 55 \
  --run 'source "$LANE_ROOT/lane-env.sh" && python3 semantics/oracle/component_replay.py' \
  --out "$TMPDIR/components.tsv"
```

The runner joins the copied plan tree. It first checks the forward
17-definition chain so a broken DFS descent fails before a reverse
edge can loop. Then it runs the complete component vector file with
all three arms. The full check regenerates the vectors and table
layouts and checks both against the committed data. The compressed
file contains K tests in UTF-8. Two cases test a private guard.
The remaining answers are from stock exact-plan. See
mutation-survivors.tsv for the equivalent changes. The default
sample is 40 faults with seed 1.
