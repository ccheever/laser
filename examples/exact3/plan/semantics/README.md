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

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and K_PIN (or LASER_PIN) set. Set RUST_TREE to the
Exact3 checkout and RUSTUP_TOOLCHAIN to the version in its
rust-toolchain.toml for the oracle. Cargo runs offline and locked. Use
an external TMPDIR for scratch output. The last line prints the path
to the new evidence.json. A checkout's tracked copy stays unchanged.
The lead can also collect evidence from its empty scratch destination.
Use `./check.sh bench` for the
portable asset path workload. Compare alternating optimized calls on the
same corpus, including a repeat Rust control, paired median and quartiles.
Retain shipping Rust on a loss or unresolved comparison.

## Integration boundary

Run `env -u RUST_TREE ./check.sh build` to build without Rust sources.
Join the shared text implementation once. Both the production and
test joins read the committed generated/constants and generated/typed
K files after schema/wire and schema/rows. See NOTES.md for the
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

## Refusal and publication

The adapter checks usize counts with Rust try_from and the generated
bindings check each slice length. List lengths and edit indices reach
K as u64. A bad edit index fails after interning, so Rust publishes
the suffix before raising the panic. An invalid fetch range fails
before Rust creates its iterator. Bad mutation references return
PLAN_INVALID. An owned slot still wins over a bad slot type. The
ordinary validation path requires structurally admitted rows. The
scratch panic example runs under unwinding against both builds.

## Replaying the mutation audit

With LASER and TMPDIR set as above and kmutate on PATH, run this from
the semantics directory. Set the worker count to suit the host.

```sh
while read -r file; do
    group=${file%.lsrk}
    kmutate "$file" --root .. --jobs 2 --timeout 45 \
        --run "python3 semantics/oracle/audit.py $group" \
        --out "$TMPDIR/$group.tsv"
done < order
```

The runner joins the copied sources and calls every test in the
relevant vector file through a native K entry. The component replay
checks the forward chain before a bad reverse edge can loop. Each
compressed file contains UTF-8 K tests. The full check regenerates
them with stock Rust, compares the bytes and executes those tests
plus the guard cases on optimized native, ASan/UBSan and Pilot.
It also checks the source lines and survivor explanations in the
committed receipts under oracle/mutations. A survivor makes kmutate
exit 1. See mutation-survivors.tsv for the equivalence arguments.
The default sample is 40 faults with seed 1 per implementation file.
