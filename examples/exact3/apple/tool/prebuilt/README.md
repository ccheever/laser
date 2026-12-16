# Resident host preparation

This group covers the eight paths in coverage.csv. The table maps each
interface to the work implemented so far. The evidence and notes distinguish implemented calls from
pending providers. Production joins follow order after selection, seeds
and catalogue. Handles refer to the caller's job stores in ../types.lsrk.
The all-ones u32 is absent. A borrowed byte window expires on return.

| Rust item | K counterpart | Ownership |
| --- | --- | --- |
| prebuilt::links, registry | at_prebuilt_links, at_prebuilt_registry | K emits adjacent list rows, router and publisher into a private split frame. Selection lends the grid or handles the ordinary image. |
| digest | at_prebuilt_digest | K SHA-256 state and lowercase output |
| key, input_key, Identity, Identity.key | at_prebuilt_metadata, at_prebuilt_environment, at_prebuilt_key, AtIdentity | K walks Cargo metadata, sorts the closure and environment, orders files and hashes borrowed frames. Rust discovers configuration files and the SDK and builds the Identity. |
| TRIPLE | AT_PREBUILT_TRIPLE | immutable deployment bytes |
| authored_inert | at_prebuilt_inert | K scans borrowed binding rows |
| status_observation | at_prebuilt_observation | K returns a selection tag. Rust expands the actual arguments and source paths. |
| ResidentKind, Core, Calls, Canvas, CanvasCalls | AtResidentKind tags 0, 1, 2, 3 | value owned by preparation, absent payload |
| ResidentKind::for_plan, draws, calls | at_prebuilt_for_plan, at_prebuilt_kind, at_prebuilt_draws, at_prebuilt_calls | selection borrows the image and returns its names or the first error |
| Recipe, Recipe::new, archive, rust_flags, swift_defines, ordinary_swift_flags | AtRecipe, at_prebuilt_recipe, at_prebuilt_archive, at_prebuilt_rust_flags, at_prebuilt_defines, at_prebuilt_ordinary | K chooses ordered bytes per kind. The consumer owns the published argument list. |
| swift_flag_selection | at_prebuilt_swift | K selects overlapping argument pairs |
| Building, Building.0, Drop | AtBuilding, at_prebuilt_release | one guard per private workspace, best effort removal once |
| BuilderIdentity, claim_host_build_with, commit_inputs | at_prebuilt_decode_holder, at_prebuilt_holder, at_prebuilt_lease, at_prebuilt_commit_inputs | K validates the holder and orders verification. The host lends file, lock and process results. |
| prepare, prepare_for (Unix and fallback), Prepared, Prepared.host | at_prebuilt_prepare, AtPrepared | K drives the lease and workspace claims. Its preparation job models the input lock through verification. Rust runs preparation and builds Prepared. The platform fallback remains in Rust. |
| stamp, stamp_with, stamp_with_session | at_prebuilt_stamp | The isolated K job orders checks, compilation, assembly and signing. Rust runs the live stamping and publication. |
| compile_clock_object | at_prebuilt_clock | K selects compile or reuse and the link argument. Rust executes the tool. |
| dev_host::pack_dev_sim, pack_dev_device | at_pack_dev_sim, at_pack_dev_device, at_prebuilt_ledger, at_prebuilt_manifest, at_prebuilt_commit_error | K pack job borrows the prepared or built host, strips placeholders, publishes ledger before manifest and leaves earlier writes visible on failure |
| resident/stages::warm_failures (test only) | at_prebuilt_warm | Rust keeps the assertions and failure list oracle |

## Execution and ownership

The Rust overlay in oracle/adapter changes only the disposable copy.
The packers use K at run time to choose the next request, normalize the
commit, select paths, classify link-map rows through symbols and emit both
JSON files. Rust lends buffers, performs file and process operations,
and calls the existing product and copy providers. A failed later request can leave the ledger on disk.

In the resident path the overlay replaces list output, binding tests,
kind and flag decisions, file filtering and ordering, streaming hash,
builder locking policy, holder I/O format, workspace creation order,
publication order and cache validation. K decodes Cargo metadata from
the raw command output and schedules the checks before publication.
Rust still owns configuration discovery, preparation and live stamping. The integrated plan call asks Rust selection for its count.
The joined K graph separately uses selection's wire reader. A successful
Cargo test is evidence only for the calls it reached.

## Reproduction

With the pinned environment loaded and RUST_TREE pointing at the Rust
checkout, run ./check.sh. It uses LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and EXACT3_PIN. The lane environment also supplies K_PIN.
The full run compares the Rust vectors, tests native and Wasm builds,
joins the lead graph, verifies mutation inputs and runs the linked suites.
The complete stock and linked tool runs must have the same failing
test names and totals. Incomplete logs or build errors fail the check.
Test names, counts, the explicit PID exclusion and failure output stay in
that file. On macOS the additional host builds use a scratch home and a
private source tree. The two live simulator launches remain excluded.

Use ./check.sh build for the standalone native archive and ./check.sh
replay for all four replay modes. Neither reads a Rust tree. The complete
plan reader is in the joined build only. Run ./check.sh bench for raw
paired timings of commit normalization. An empty final field in commit.tsv
and rows.tsv is encoded as a single dot. The harness decodes that field
before byte comparison with the Rust output.

The generated suites run at least a million cases per listed entry.
The pack and selection reference harnesses extract the original private
functions and supply controlled process responses. The adapter build
script pins all three installed sources. oracle/controls.py builds it
and checks skip and result-discard substitutions before Rust compilation.
The source pins are a review boundary. Updating the pins can accept a
new adapter, so a source check alone does not establish ownership.

oracle/mutation-pins.json binds the per-file samples in oracle/mutations.tsv
to the tested sources, vectors, providers, scripts and compiler. The
earlier results are also recorded in oracle/baseline.json. Refresh only
the affected sample using kmutate with its fixed-vector fast stage and
at most two jobs. Run python3 -B oracle/costs.py after the full check to
repeat the paired graph and holder measurements. The test harness and
overlay are excluded from Rust coverage. Shipping Rust stays in place.
