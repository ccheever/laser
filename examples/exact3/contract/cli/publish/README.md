# Contract output publication, surfaces and manifest reach

This is the publish group of the [CLI plan](../PLAN.md). See
[coverage.csv](coverage.csv) for implemented scope. The table specifies
the interface before implementation, including crate-private callers.

| Rust item | K entry | State and release |
| --- | --- | --- |
| publication::publish_plan | cli_publish_plan | The publisher appends the plan after the supplied outputs. Caller retains the bytes until settlement. |
| publication::publish_plan_output | cli_publish_plan_output | The cursor sequences effects through commit or recovery. Rust canonicalizes destinations, manages the lock set and walks the prior journal. An absent plan preserves the primary. The host holds file handles and executes each request. |
| surface::SURFACE_ARGUMENTS_FILE | CLI_SURFACE_ARGUMENTS_FILE | Immutable UTF-8 path in the module. |
| surface::arguments | cli_surface_arguments | The reader owns the declaration result until it publishes a complete sorted map or a diagnostic. |
| surface::keys | cli_surface_keys | The reader discards the entire warning map after any unreadable entry. |
| surface::newer_rust | cli_surface_newer_rust and cli_surface_scan | Reads the default declaration path and starts the same traversal. |
| surface::newer_rust_than | cli_surface_scan and cli_surface_newer_rust_than | The cursor owns the cutoff, depth, selection and cleanup. The host holds open iterators and retains the selected OS path on request. |
| surface::shape | cli_surface_shape | K decides one row at a time. The caller supplies rows in plan order and stops on the first lint. |
| reach::from_manifest | cli_from_manifest | K checks identity, navigation, catalogs and tool faces and emits module substitutes. Rust still sequences the callbacks and commits the plan. |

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
`RUST_TREE` and `CARGO_TARGET_DIR`. The lane environment also allows
`RUST_TREE` to default to its local Rust copy. The check uses the local
Rust toolchain, Python 3, Node and kmutate. Cargo runs offline and locked.
Only a scratch copy under the target directory receives an adapter.

For a K-only source, run `python3 oracle/join.py` here and redirect stdout
to a scratch file with the .lsrk extension. The join stages the unchanged
base 006 files first. Then it stages json_view, surface, publication, reach
and scan. It removes repeated imports and normalizes leading indentation.
Run `laser test` on the generated replay through `./check.sh`. The check
returns nonzero on a failed Cargo suite even when the stock and adapted
failure lists agree. [Evidence](evidence.json) records each command. The
full stdout and stderr logs remain under `$CARGO_TARGET_DIR/cli-publish`.

## Ownership today

* The caller lends canonical documents, editable output and scratch.
  K owns offsets, validation, table insertion, ordering, output lengths
  and refusal status. Discard all scratch after the call. A short written
  prefix is never a result. The callers still materialize native Rust
  maps and tool faces from the returned JSON. The surface adapter still
  performs file reads, plan lookups and diagnostic formatting.
* The host holds paths, iterators, locks and file descriptors until the
  corresponding release. K selects install, rollback and cleanup steps
  and checks identities, slot spellings and stage ownership. Rust still
  decodes the Artifact journal, chooses the canonical lock set, opens
  slots and runs the recovery walk. The adapter targets Unix.
* The isolated integration run retains other groups' Rust callbacks. A
  second focused run links the agent group's K signatures and digests.
  Authentication, native hatches, the full plan view, plan analysis and
  the compiler driver still require their original implementations.
  The group cannot supply complete compiler replay on this branch.

## Scaffolding

Physical lines exclude generated bindings, the pin's tests and vector
data. No scaffolding contributes to the port totals.

| Local files | Lines |
| --- | ---: |
| Rust observation, generation, controls and timing programs | 592 |
| Python harness outside the adapter | 413 |
| JavaScript Wasm runner and shell entry | 25 |
| Private K protocol tests | 262 |
| Rust adapter including constant writer | 748 |
| Python adapter assembly and suite runner | 172 |
| Additional host fragment assembled from publication.rs, including replacements | 319 |

The separate agent join borrows its adapters directly from the agent
group. Its code and the vendored base files are excluded here.
