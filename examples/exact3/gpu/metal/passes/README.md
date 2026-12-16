# Render and compute passes

| Rust | K | Ownership |
|---|---|---|
| compute and render | gm_passes_event | K caches the pipeline and last group, determines lookups, marks changed groups and vertex spans, and drains the dirty masks on draw or dispatch. |
| prepare_compute_pipeline | gm_passes_threads | K saturates the three-dimensional product and decides admission against the compiled pipeline. |
| compute and render size buffers | gm_passes_sizes | K retains 31 lengths and a validity word per stage. It invalidates an upload after a pipeline switch or a changed length and issues each required upload once. |

The host lends one zeroed 32-word row for compute and two independent
rows for vertex and fragment. Action 0 selects a new pipeline while
preserving lengths. Action 1 records the full byte count for one slot.
Action 2 consumes an outstanding upload. The visitor requests it only
if the stage has a sizes buffer slot. Rust retains the objects, compares
borrowed pointers, resolves binding names, packs fields in manifest
order and performs the requested SDK calls.

Run `./check.sh` here for the isolated replay and the stage probe. Run
`./check.sh` at the crate root for the unmodified parity suites, trace
requirements and readback controls. After a parent `./check.sh build`,
run these commands at the crate root for the portable check and timings.

```sh
node passes/oracle/sizes.mjs "$CARGO_TARGET_DIR/metal_reports/metal_joined.wasm"
python3 passes/oracle/measure_sizes.py
python3 passes/oracle/measure_sizes.py noise
```

See [the measurements and controls](research.md). The Rust scaffolding
contains 225 oracle and probe lines, 37 timing lines and 45 adapter
lines. The [parent inventory](../README.md#scaffolding) includes the
overlay edits, portable probe, replay and shell driver.
