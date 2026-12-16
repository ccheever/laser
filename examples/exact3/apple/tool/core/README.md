# Core product and Tier-2 check

This group covers the five Rust files in [coverage.csv](coverage.csv).
The production order lists twelve local K files and seven borrowed files.
The adapter replaces the two production modules in a disposable Rust tree.
The shared header, the reference checkout and the Rust test files stay unchanged.

| Rust item | K call or row | Owner |
|---|---|---|
| Own::{Core, Seed, Tier2, DynamicCore}, suffix | AtOwn, at_core_suffix | The job uses an immutable four-row table in tag order. Missing is 0xffffffff. |
| Selected::{of, for_build}, packages, clipboard_writer, bar_menus, date_picker | AtSelected, at_core_snapshot, at_core_step | K owns the selection word and overlays host-written settings. Rust carries the opaque word and emitted links. Packages lends its handle. |
| is_core, is_tier2, is_dynamic_core, observed, is_some, has_tier2_stress_lab, suffix | at_core_traits, at_core_suffix | Read the same selection. Explicit and promoted Tier-2 differ. |
| promote_tier2, set_worlds, set_gestures, set_ibex_carrier | at_core_step, at_core_change | Mutate only that build. |
| select_app_providers, select_haptic_commands | at_core_providers, at_core_haptics | Borrow plan and package answers. Preserve earlier writes on refusal. |
| mark, link_frameworks, named | at_core_mark, at_core_frameworks, at_core_named | Job owns ordered appended paths, arguments and plist bytes. |
| register, emit_image_sizes | at_core_register, at_core_image_sizes | Borrow link emitter result and hook headers. Selection owns generated links and publishes registry and header together. |
| build_core, build_core_seed, build_tier2, build_app_core, build_app_core_from, build_app_core_seed, build_dev_device, build_observed_pair | at_core_next, at_core_product | Core selects options, source and action. Products owns app_product_at. Request second observed product only after first succeeds. |
| CoreArchivePlan (all fields), Selected::ios_plan, CoreArchivePlan::uses_no_std | AtCoreArchivePlan, at_core_ios_plan, at_core_no_std | The host lends strings and ordered Mac sources. Packages lends calls and local views. |
| admit, core_archive_recipe, dynamic_recipe | at_core_package, at_core_admit, at_core_archive_recipe, at_core_dynamic_recipe | K owns admission, flags, feature order, exact argument lengths and failure. |
| Selected::archive, command (test only), build_target_core_archive, build_target_dynamic_core_archive | at_core_path, at_build_target_core_archive, at_build_target_dynamic_core_archive | Core owns routing, directories, source freshness and environment. Catalogue owns command, execution and release. |
| artifact_archive | at_core_artifact | K reads Cargo bytes and publishes the last matching path. |
| core_product_tier2_plan_check | at_core_tier2_check | Core owns promotion, header ranking and sources. Selection, stamp, scene and Swift providers lend decisions and emitted bytes. |

## Ownership and publication

The core job owns request order, retry sizes, generated argument bytes,
flag selection, refusal messages and which Cargo archive wins. The
adapter lends mutable storage, interprets action numbers and retains the
first I/O error. A negative length is the required size. Bytes written
before a refusal are scratch. The adapter discards them and repeats the
call with sufficient room. OS paths remain bytes until an operation
requires UTF-8. See [NOTES.md](NOTES.md) for the field order.

The adapter lends the public CoreArchivePlan fields, maps static suffix
lifetimes, and exposes the clipboard, menu and date fields used directly by
the build. It owns process and filesystem handles. K chooses the source
path and decides when the job ends or issues another build. Clipboard, package discovery, link emission,
scene headers, Swift hooks and stamp facts come from their providers.
The joined check uses the published K selection readers, package queries
and catalogue target. The standalone overlay borrows those answers
from Rust. No linked result here establishes a port of those providers.

## Reproduction

From this directory, source the lane environment or set LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, RUST_TREE,
EXACT3_PIN and RUSTUP_TOOLCHAIN to the corresponding pinned tools and
trees. Keep the lead's directory layout. Use an empty, writable target
directory. Cargo runs offline and locked. The full check needs kmutate
for an uncached sweep, Node, Python 3.10+, the Apple toolchain and iOS
SDKs on macOS.

* `./check.sh build` builds the native core and loader libraries with
  Lean and emits the bindings. It needs no Rust reference source.
* `./check.sh replay` adds the committed tests on all three native
  arms and WebAssembly. The source guard needs the full check.
* `./check.sh` also verifies the Rust answers, checks the original
  build.rs guard and its two deletions, compares a million inputs per reader,
  checks mutation refusals and runs stock, linked and joined callers.
  See [evidence.json](evidence.json) for counts and failing output.
  The comparison requires the same active outcomes on both sides.
  A passing comparison does not mean the crate passed rung 3.
* `./check.sh refresh` explicitly replaces both vector files from Rust.
  `./check.sh bench` prints raw pairs and updates benchmark.json.

The old sweep and six follow-up challenges are pinned by the original
source join, tests, fixtures, compiler, shared types and driver hashes.
The new unit uses a separate 40-fault sweep with owner-only tests first.
Two additional native vectors check its surviving boundary edits. The
zero comparison is equivalent because that branch has already returned.
See oracle/owner_guards.json and mutation-survivors.tsv.

The entry list comes from the adapters. Each entry is disabled before
native execution and challenged after successful execution. The latter
control substitutes the result of the same caller from a separately
compiled stock Rust binary. This comparison happens at the caller because
Rust has no functions using the K continuation ABI. The core tests must
also fail on a successful call returning deliberately incorrect data.

## Scaffolding

The checker measures adapter, harness and borrowed loader lines from its
checkout. See `scaffold_lines` in evidence.json. The count excludes vectors,
evidence, production K and generated bindings.
