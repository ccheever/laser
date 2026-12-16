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
| Plan::list_maximum, list_length_violation, pagination, persistable, owner_region | plan_list_maximum, plan_list_length_violation, plan_pagination, plan_persistable, plan_owner_region | borrowed plan, zero means no maximum, region absence is 2^32 |
| Plan::validate_semantics, validate_mutation_slot | plan_validate_semantics, plan_validate_mutation_slot | read-only validation, private DFS stacks and colors |
| Plan::is_component_region, component_action_prop, def_frame, use_frame, component_prop | plan_is_component_region, plan_component_action_prop, plan_def_frame, plan_use_frame, plan_component_prop | read-only, row indices and packed (def low, index high) |
| Plan::validate_components | plan_validate_components | K owns region indices, edges, walks, visit state and first error |
| Plan::redecode | plan_encode, plan_redecode, plan_decode | fresh K-owned tables, strings, labels, payload and bytecode published through the host |
| Plan::without_compiled_values, clear_account_initials | plan_without_compiled_values, plan_clear_account_initials | new data and reference map in candidate |
| Plan::hatch_platform_bit, add_hatch, handles_hatch | plan_hatch_platform_bit, plan_add_hatch, plan_handles_hatch | immutable masks, candidate owns inserted strings and rows |
| Plan::package_extensions, view_event_name, view_named, fetch_named, fetch_parts, module_named | plan_package_extensions, plan_view_event_name, plan_view_named, plan_fetch_named, plan_fetch_parts, plan_module_named | borrowed plan, caller owns result indices |
| Plan::add_view, set_module_substitute, set_tool_face | plan_add_view, plan_set_module_substitute, plan_set_tool_face | exclusive candidate owns interning and edits |
| Plan::with_design | plan_with_design, plan_publish_pool | codec supplies structure and live mask, result borrows next or owns private remap |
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
For a fresh mutation sweep put kmutate on PATH or set KMUTATE to its executable.
The generated differential compares one million cases per entry for
paths, CSS names, route guard resources and static pages. These four
interfaces return no floating point results. Code and data are bytes.
Any new float interface needs bitwise comparison with both zeros, both
infinities, NaN and a subnormal in the generated inputs.
Use `./check.sh bench` for the
portable asset path workload. Compare alternating optimized calls on the
same corpus, including a repeat Rust control, paired median and quartiles.
Retain shipping Rust on a loss or unresolved comparison.

## Integration boundary

Run `env -u RUST_TREE ./check.sh build` to build without Rust sources.
Join the shared text implementation once. Both the production and
test joins read the committed generated/constants and generated/typed
K files after schema/wire and schema/rows. See NOTES.md for the
production order and error mapping. The native adapter links libdirect.a. Its module
imports the lead's records, rows, typed table accessors and Plan
operations from shared/. The original standalone join and record experiment also
run. Node replays predicates, component calls, edits, redecode and
publication checks on Wasm.

The runtime adapter replaces the component module and redirects the
public semantic validator, table queries, string predicates, resource
classification, data compaction, design edits and package helpers in
a scratch copy. The original test files are unchanged. All component
logic is in K. The lib.rs row is partial. The shared K codec supplies
both structure images and the value mask. It encodes the plan, then
plan_redecode selects the surface and calls the owned decoder. One K call owns the intermediate image. A second
entry handles both structure images, the design decision and packing
the remapped pool. Rust projects arguments and publishes Plan and Cow
from K outputs. Rust retains the public growable vectors that callers
can edit after return. See repro/lend_rows.lsrk for the fixed loan
that already fails to escape. K handles IconPathId conversion and redaction, CodeError::at
and PlanError::Display. Rust supplies trait signatures, enum projections,
derived Debug, the Error marker, public type declarations and constants.
Their K counterparts use the lead layouts. Uncalled original
private validators in the overlay carry no coverage. The semantic
adapter assumes structurally admitted input, just like its caller.

### Shared Plan operations

The public adapter packs table rows and length-prefixed strings into
one loan with a split offset. The K consumer in oracle/adapter/plan_ops.lsrk
uses plan_pool and plan_str and calls the shared operations below.
It validates both parts of the loan and reads the affected typed row
from the resulting table. Only the edited table needs owned cells.

| Rust API | Imported K operation |
|---|---|
| add_hatch | plan_edit_add_hatch |
| add_view | plan_edit_add_view |
| set_module_substitute | plan_edit_module_substitute |
| set_tool_face | plan_edit_tool_face |
| view_named | plan_view_by_tag |
| package_extensions | plan_packages_by_extension |

The resulting operation, row index, fields and added string boundaries
come back together. Rust converts them to its public Vec, Strings,
borrowed row or BTreeMap. Keeping the pooled prefix preserves the
identity callers use for caches. The standalone tests retain the
local K entry for direct mutation checks of the original algorithms.
The Rust overlay calls plan_semantics_apply and plan_semantics_catalog.
Seven additional tests exercise the imports on all three native arms
and Wasm. One further case checks short projections. The controls
change K answers after return and verify that substituting each
original Rust body is detected even when K still ran.

The overlay also checks each of the 40 lib.rs and six components.rs
method bodies against the stock source and an independent list of
expected calls. The omission controls cover shared dispatch tags
separately, including plan_semantics_lookup:2 for module_named.
The generated validator is checked through the original component
cycle test. See oracle/methods.py and oracle/bypass.py.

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

The full check verifies oracle/mutations/manifest.json against each
implementation, compiler pin, script hashes, vectors, guards and receipt.
The joined K digest covers the precise shared, sibling and vendored
declarations that the native replay reads. Any changed input invalidates
the corresponding receipt. For a separate run
from this directory use the same environment and an empty output path.

```sh
python3 oracle/mutate.py "$TMPDIR/campaign"
```

The runner joins the copied sources and calls every test in the
relevant vector file through a native K entry. The component replay
checks the forward chain before a bad reverse edge can loop. Each
compressed file contains UTF-8 K tests. The full check regenerates
them with stock Rust, compares the bytes and executes those tests
plus the guard cases on optimized native, ASan/UBSan and Pilot.
It also checks the source lines and survivor explanations in the
receipts in scratch. Archived results live under oracle/mutations. A survivor makes kmutate
exit 1. See mutation-survivors.tsv for the equivalence arguments.
The sample is capped at 40 faults and two jobs per file. Seed 57
covers the first region in topology.lsrk. Other files use seed 1.
The fast command runs native replay. Only a surviving fault proceeds
to the full replay with laser test. The unchanged copy must pass both.

The new Plan projection has a separate sweep in plan_checks.py.
Its receipt covers the compiler pin, imported providers, projected
source, guards and driver. Run `python3 oracle/plan_checks.py "$TMPDIR/plan-sweep"`
for a fresh campaign. Its two surviving redundant guards are explained
in research.md.

## Scope and reproduction

The twelve implementation files in order total 1,315 lines. The
adapter has 2,045 source lines including its probes. The other oracle
sources have 3,240 lines across Python, Rust, K and JavaScript, plus
the 13-line shell launcher. These are scaffolding counts and exclude
receipts and compressed vectors.
See AUDIT-RESPONSE.md for the fault list. Compiler pins and counts
are in evidence.json.

To time the integrated calls, pass the scratch directory printed by a
successful full run to `python3 oracle/integrated_cost.py`. It builds
the same example in the two isolated workspaces using the release
profile and emits paired timings and whole-process peak RSS as CSV.
