# Contract output publication, surfaces and manifest reach

This is the publish group of the [CLI plan](../PLAN.md). See
[coverage.csv](coverage.csv) for implemented scope. The table specifies
the interface before implementation, including crate-private callers.

| Rust item | K entry | State and release |
| --- | --- | --- |
| publication::publish_plan | cli_store_step and cli_transaction_begin | The publisher appends the plan after the supplied outputs. Caller retains the bytes until settlement. |
| publication::publish_plan_output | cli_store_step, cli_store_artifact, cli_store_slot and cli_publish_failure | The cursor sequences effects through commit or recovery. K decodes journal rows, selects each lock position and validates the entire rollback list before restoring in reverse order. An absent plan preserves the primary. The host holds file handles and executes each request. |
| surface::SURFACE_ARGUMENTS_FILE | CLI_SURFACE_ARGUMENTS_FILE | Immutable UTF-8 path in the module. |
| surface::arguments | cli_surface_read, cli_surface_arguments and cli_surface_failure | The reader owns the declaration result until it publishes a complete sorted map or a diagnostic. |
| surface::keys | cli_surface_read and cli_surface_keys | The reader discards the entire warning map after any unreadable entry. |
| surface::newer_rust | cli_surface_newer_rust and cli_surface_scan | Reads the default declaration path and starts the same traversal. |
| surface::newer_rust_than | cli_surface_scan and cli_surface_newer_rust_than | The cursor owns the cutoff, depth, selection and cleanup. The host holds open iterators and retains the selected OS path on request. |
| surface::shape | cli_surface_plan, cli_surface_resource and cli_surface_failure | K walks the projected Plan, resolves literals and validates record types and canvas use. |
| reach::from_manifest | cli_reach_next, cli_from_manifest, cli_reach_failure, cli_reach_source and cli_reach_resolve | K orders callbacks and updates, checks identity, navigation, catalogs and tool faces and emits module substitutes. Rust projects tool rows and commits the plan. |

The two integration files exercise the driver, lowering, code generation,
command and plan decoder. They stay Rust. Their status depends on which
of those producers actually run in K.

Use the port environment with RUST_TREE pointing to the pinned Rust tree.
Run `./check.sh` for evidence and `./check.sh bench` for paired samples.
The benchmark compares optimized Rust and K selection of the newest
eligible game source, including equal timestamps. Alternate order after
warmup and keep raw elapsed times and memory observations. No shipping
performance decision follows from this workload.

## Build and evidence

Use the pinned port environment, including `K_PIN`, `EXACT3_PIN`,
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `RUSTUP_TOOLCHAIN`,
`RUST_TREE` and `CARGO_TARGET_DIR`. The check uses the local
Rust toolchain, Python 3, Node and kmutate. Cargo runs offline and locked.
Only a scratch copy under the target directory receives an adapter.

For a K-only source, run `python3 oracle/join.py` here and redirect stdout
to a scratch file with the .lsrk extension. The join stages the unchanged
base 007 files and the Plan analysis dependencies first. It stages json_view, surface, publication, reach
and scan. It removes repeated imports and normalizes leading indentation.
Run `laser test` on the generated replay through `./check.sh`. The check
fails on a differential regression or failed entry proof. A matching red
baseline is recorded separately. Use `./check.sh --strict` to fail on
that baseline too. See [audit response](AUDIT-RESPONSE.md). [Evidence](evidence.json) records each command. The
full stdout and stderr logs remain under `$CARGO_TARGET_DIR/cli-publish`.

The second native archive builds publish_seams.lsrk separately. Run
`python3 oracle/seams.py` to exercise its imports without the Rust tree.
The staging script links the shared modules as siblings in scratch.
The generated Rust bindings use the cli_pub_seam_ prefix. No lead
record or executable definition is repeated in this group.

The publication archive builds publish_store.lsrk with the lead's
artifacts, publication_slots and transaction imports. The lead's
stage_publish.py supplies publication_steps from our unchanged driver.
Run `python3 oracle/store.py` for the K-only replay. The native prefix
is cli_pub_store_. The test-only Transaction literal forwards the
original private install test to this same driver with an empty journal.

## Ownership today

* Each refusal uses a shared one-row diagnostic batch. K chooses the
  phase, ID and file, and writes the message or refers to the surface
  parser's existing message. The shim converts the six words using
  the dictionaries in oracle/adapter/diagnostic.rs. A shape failure
  converts to the pinned site-less BakeError::Lint.
* The auth callback borrows the same source dictionary for paths and
  origins. K selects the source unit and resolves primary and related
  paths together. The compiler's original spans retain their private
  expression IDs. The host releases the loans on return.
* cli_surface_declarations tests the lead's map and declaration protocol
  against a live SourceMap in a supplementary observation. The map owner
  calls the widget and TypeScript providers. The game JSON readers do
  not receive a SourceMap at this pin. See [the handoff](NOTES.md).

* K requests the surface file, handles missing files and read errors, and
  decodes strings into a byte loan with tagged offset and length triples.
  The shim fills the required Rust BTreeMap return types. K reads resource
  and canvas IDs from the same projection as the bake group, with surface
  names appended. Declarations and Plans too large for 32-bit loans
  retain a Rust fallback, including serde for both declaration schemas.
* K searches and inserts lock rows in a sorted table of byte ranges. The host
  canonicalizes paths, holds descriptors, locks files, handles OS errors
  and supplies entropy. The journal decoder returns five words per
  Artifact. The shared K constructor admits the canonical path, flags
  and slot spelling, then selects the slot path. The host stores the
  corresponding path bytes and directory descriptors. K keeps the
  lease map until removal, when it transfers both handles exactly once.
  K owns the transaction checkpoint and completion validation. On a
  decode refusal a serde visitor discards each row and returns only
  the typed diagnostic. Header checks, marker observations and parts
  of the recovery walk still run in Rust. The adapter targets Unix.
* The manifest cursor selects auth, hatches, navigation, substitutions,
  catalog reading, faces and the final ID change. The shim retains the
  foreign Plan, Manifest, File and Sources objects. It lends a tool name table,
  projects signatures and applies results. K finds the first matching row. K expands door tags and
  formats catalog and tool errors. The isolated run retains other groups'
  callbacks. A second focused run links K tool signatures and digests.
* The unmodified test runs are separate from the eight early-return
  controls on the handwritten adapter. The controls use an additional
  scratch test first run against stock Rust. The generated bindings
  have independent skip probes. Runtime guards also detect substitution
  of either original Rust declaration reader. No control changes a checked-in Rust test.

## Scaffolding

Physical lines exclude generated bindings, the pin's tests and vector
data. No scaffolding contributes to the port totals.

| Local files | Lines |
| --- | ---: |
| Rust observation, generation, controls and timing programs | 807 |
| Python harness outside the adapter | 495 |
| JavaScript Wasm runner and shell entry | 21 |
| Private K protocol tests | 493 |
| Rust adapter including constant writer, Plan transport and skip probe | 1214 |
| Python adapter assembly and suite runner | 353 |
| Additional host fragment assembled from publication.rs, including replacements | 277 |

The scratch installer also borrows shape for oversized Plans and the
original arguments and keys functions for the substitution controls.
The separate agent join borrows its adapters directly from the agent
group. Its code and the vendored base files are excluded here.
