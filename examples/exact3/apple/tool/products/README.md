# Apple product entry points

This is the products group's interface for apple/tool. Names below describe the
target boundary. See coverage.csv for implemented portions. The lead owns
the record declarations in ../types.lsrk and the build order in ../PLAN.md.

| Rust item | K interface | State and lifetime |
| --- | --- | --- |
| Options { simulator, development, reference } | AtOptions | The caller copies three flags into one build. |
| Product { bundle, executable, identifier, executable_bytes, bundle_bytes, ledger } | AtProduct | The build retains the path, text and sorted ledger handles and two u64 counts. Only a successful link transfers them. The recipient releases them. |
| BuildAction | AtBuildAction | The caller retains optional audit, provider, probe and recording loans through the build. Tags follow the frozen declaration, including the test-only seed. |
| prebuild | at_prebuild | Catalogue owns preparation. The build discards its directory after success. |
| prebuild_ibex_carrier | at_prebuild_ibex_carrier | Build requests session, shown and images_shown in order, stopping on the first error. |
| prebuild_resident | at_prebuild_resident | Prebuilt owns the preparation lock and release. |
| build_preparing | at_build_preparing | Build requests the supplied prebuild only after admission. |
| build_at | at_build_at | Build owns action, plan, inputs, archive choice, output names and child leases through compile or link. Each completion retires one request. |
| build | at_build | Build selects hello. |
| build_app | at_build_app | Build owns the default app source path. |
| build_app_from | at_build_app_from | Borrow name and source for ordinary linking. |
| build_image_field_probe | at_build_image_field_probe | Borrow name and source for probe linking. |
| build_resident | at_build_resident | Build selects the notes source. |
| build_resident_from | at_build_resident_from | Lend session, output and source to stamp. Publication owns the output lock. |
| product_directory | at_products_need_root, at_product_directory | Borrow raw environment and root bytes. K selects and fills the exclusive result window, or reports required size before writing. |
| compile_app | at_compile_app | Build selects the default source. |
| compile_app_from | at_compile_app_from | Compile consumes success without a Product. |
| app_product | at_app_product | Retain caller transport and unused flags with the default source. |
| app_product_at | at_app_product_at, at_products_finish | Forward resident, canvas and action loans. On success require a linked product. |

## Other modules exposed by build.rs

These namespaces and aliases retain their defining group's implementation.
The products group owns no second copy of their state.

| Rust exports | K owner or handoff |
| --- | --- |
| prepare_catalogue, prebuild_host, HostInputs, device_cargo | Catalogue, AtHostInputs |
| core_product_tier2_plan_check, build_app_core, build_app_core_from, build_app_core_seed, build_core, build_core_seed, build_dev_device, build_observed_pair, build_target_core_archive, build_target_dynamic_core_archive, build_tier2, core_archive_recipe, CoreArchivePlan | Core, at_core_archive_recipe and at_build_target_core_archive |
| account_origin, admit_ios_collection, collection_declaration_range, build_origin_product, build_origin_probe, build_target_origin_archive, build_target_origin_archive_with_options | Origin, at_selected and at_admit_ios_collection |
| build_target_world_archive, build_target_world_archive_with_options | World, at_world_archive |
| CapturedInputs, LinkSelection, sharing | Capture, AtCapturedInputs and AtLinkSelection |
| typecheck_caltrain_canvas_inputs | Canvas, at_canvas_product |
| build_app_with_launch_audit, outcome, resident | Publication, at_outcome |
| prebuilt | Prebuilt, AtPrepared |
| seed_patches | Seeds, AtSeedRegistry |
| plan_uses_image_load, images, haptics, clipboard, delivery, native_views, dev_host | Respective feature owners under GROUPS.tsv |
| scene_headers, SCROLL_EDGE_HOOKS, emit_image_loader_hooks, emit_row_raster_list_links, scene_catalogue, TIER2_TEXT_C_HEADER, WORKER_ENGINE_C_HEADER | Swift and window emitters, AtSwiftHooks |
| build_scroll_only_automation_seed, catalogue_archive, fold_sdk_source, byte_specimens, carrier_bindings | Path and transport providers under GROUPS.tsv |
| archive_recipes.rs include | Catalogue retains recipe state. |

The five test files stay in Rust. Their fixture writers own staged source,
partitions and temporary directories. The simulator runner owns its lease
and observations. A directory calculation alone cannot replay a device test.

Run ./check.sh in a sourced lane or supply RUST_TREE, EXACT3_PIN, K_PIN,
LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR and CARGO_TARGET_DIR.

## Implemented boundary

The build interface is experimental. AtBuildAction.tag is encoded in
the low four bits of the request. Tag 12 is reserved here for a stamp
request and never becomes an AtBuildAction. Bits 4 through 10 carry
transport, unused, default path, default app name, resident presence,
canvas presence and discard-success. The default name and source are
written by K. Explicit payloads remain borrowed through the synchronous
child call. Success transfers a product or publication to the caller.
A compile success discards the optional product. A missing link result
has its own error. These rules live in entries.lsrk.

The Rust adapter still owns OS environment access, converting OS strings
and PathBuf, allocating the exact K-requested return window and holding
foreign loans. K asks for the workspace root only
when the private path is absent or the name is declared shared. The
adapter then passes that decision with an empty shared list, preserving
the chosen branch without scanning twice. A complete byte window must
fit u32. No chunked adapter for
longer vectors has been qualified. Keep the entry file partial.

The 23 words of at_products_inputs start with AtJob then AtRequest.
Initialize zeroed storage with a nonzero generation in cell 0 and credit
in cell 7. A fresh job takes an empty completion of eight zero words.
A request returns 1. Echo generation, sequence, operation and handle in
the next completion. Set error on refusal or provide a slot in cell 6.
On status 3 add credit and resume with an empty completion. Status 2
refuses a protocol violation without consuming an effect. Status 0
retires the job. Cells 17 through 21 retain parent, manifest, launch
link, worlds and contacts. Cell 22 is the release depth. Only a successful
retirement transfers all five to the caller. Cell 8 holds the published
manifest index or 0xffffffff. A failed or cancelled operation releases
all acquired slots in reverse order through operation 33, including the
result of an effect completed during cancellation. Cleanup is infallible
and consumes no credit. A trap discards the job with unknown charge.

Build policy, app-specific fixture flags, names, output and session selection
live in build.lsrk, fixtures.lsrk, identity.lsrk and session.lsrk.
The linked overlay borrows the landed world contact and canvas admission
implementations in writer order. K owns their call decisions. Rust still
holds the typed values. features.lsrk, assembly.lsrk and staging.lsrk own
build_at from the vector bake through the launch sources (below). The
rest of build_at stays Rust: the compile and admission block before the
bake (plan compilation, haptics, app-source and admission refusals, which
call other groups) and the original swift_link compile_and_link child.

## Feature lattice

features.lsrk owns build.rs from the vector bake through every_row:
56 derived flags, which provider is asked and with which arguments, the
order of every request (including Rust's short-circuit and `|=`
evaluation) and the order of the Swift sources. `at_products_features`
replays the lattice over the answers the caller has so far. It returns
the script length, a status (done, need an answer, provider failure or
the sharing refusal) and the request count, with the (id, args) pairs
in `requests`. The caller performs the last request once, keeps the
typed result (hosts, owner policy, image events, dialog entries, the
refusal text and any pushed paths) and appends one answer word. A
provider failure sets bit 31. The script lists `apple/...` sources, `@qN`
for the paths request N pushed, and `@eB` or `@vB` for the editor and
event source writers with three argument bits. Flags publish only on
status 0. A short script window returns the negative required size.
The request ids are the 50 predicate and provider calls numbered in
oracle/features.rs. Rust still owns those provider bodies, the typed
values they return and the plan they read.

## Swift assembly

assembly.lsrk owns build.rs from the registry selection through
TestIdentifiers: navigation, appearance, paint, text style, catalogue,
report, scroll and clock flags, the captured-input choice, the worker
engine and its 33 exclusions in Rust's short-circuit order, the session
constructor name and its C declaration, the createAppSession choice,
every Swift source path and every header and registry append in order.
`at_products_assembly` takes the lattice context and flag word, the host
answer and a second word (worlds, tier 2, probe, image field probe,
account, Canvas secure field, owner enabled, image events). Unlike the
lattice it has no batched script: each effect is one request, performed
immediately by the caller, so provider appends and K appends interleave
exactly as in Rust. Effect 200 pushes a path (`@out/` is the product
directory), 201 and 202 append text to the header or registry. Text
`\x01q<n>` names what effect n returned, with `.0` and `.1` for a pair;
`\x01InlineParagraph` and `\x01WORKER_ENGINE_C_HEADER` name text whose
owners publish it. The dialog provider answers which suffix it added, so K
composes the constructor declaration and the createAppSession arguments
itself. The result word publishes 23 flags and the captured inputs on
success. A provider failure (bit 31) or the origin refusal, whose message
K writes, ends the replay. Rust still owns the 40 provider bodies, the
plan, the strings they return and the files they write.

The low two bits of at_products_output choose the named product (0),
the resident output (1) or the compile matrix child (2). Bit 2 requests
the matrix for the Swift cache. Bit 3 replaces the selected output
with a test seed after lookup. Bit 4 selects the simulator SDK and bit
5 passes the app manifest to the deployment target provider. The host
retains the path handles, runs the requested operations and holds the
manifest loan.

## Swift staging

staging.lsrk owns build.rs from `let ordinary_resident` through
publication::add_launch_sources: all 87 boolean fields of the SwiftHooks
record, the window host configuration, header search, chrome badges, menu
and context-popover choice, pinned headers, the haptic action prefix and
press feedback, clipboard and haptic links, the transport and launch
decisions, the Links.h, Links.swift, hello.sites, hello.selections,
font-stacks, fixtures and Scene writes, the asset refresh, the wire and
Applier sources, the transport carrier prefix and the navigation and
development sources, in order. `at_products_staging` takes the lattice
words, the assembly result word and its second word, and a third word
(resident kind draws, Canvas clock and fixture, package calls, clipboard
writer, transport, app fonts, plan fetches, route splits, the action and
whether a plan was compiled). It uses the assembly protocol. Effect 110
publishes the record as one byte per boolean in the literal's order; the
caller fills the six data fields (image events, owner, world surface,
contacts, and the delivery and auth hooks it computed for requests 126
and 127). Effect 203 writes a file whose payload is the path, a newline
and the content, where `\x01header` and `\x01registry` name the text
under construction. The outcome word publishes has_acceptance,
launch_marks, transport, launch_transport, haptic commands, press
feedback and pinned headers. Without a compiled plan K asks only for
Reference.swift and the launch sources. Rust still owns the 40 provider
bodies, the record's methods (swift_hooks belongs to another group), the
returned text and the file system.

## Reproduction and scaffolding

* Run `./check.sh` to regenerate and compare Rust answers, build with
  Lean, test all three native arms, run the Wasm module, check seeded
  faults and run stock and linked suites. It compares named failures.
  See evidence.json for both exit codes even if the comparison passes.
* `./check.sh replay` uses the committed vectors without the Rust source.
  `./check.sh sweep inputs.lsrk` repeats one bounded mutation survey.
  The default run checks each survey's source, generated tests, joined
  dependencies, runner and compiler identity. A change reruns that file.
* `./check.sh bench` prints the paired optimized measurements. The
  original directory implementation is extracted from the pin solely
  for that control. Scratch output is under CARGO_TARGET_DIR.
* The lead's combined.build with the nonempty GROUPS.tsv writers in order
  produced joined.json. The group checker separately builds the smaller
  provider set used at runtime. The frozen shared declarations are unchanged.

The nine Rust oracle and benchmark sources total 1646 lines. The six
Rust adapter sources total 1033 lines. Generated bindings, fixture drivers
and original sibling adapters are excluded. None count as K. The Python
scripts prepare and run the comparison. They carry no production K data.
