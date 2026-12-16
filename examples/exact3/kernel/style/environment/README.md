# Environment and cells

This group covers the 237 lines of cells.rs and 936 lines of env.rs.
The production order is [SOURCES.txt](SOURCES.txt). The parent supplies
the unchanged records, base 007 and num snapshots, property table,
comparison pool, calc evaluator, CSS escape and numeric readers.

## Reproduce the checks

Use the parent project's pinned environment with LASER,
LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR, K_PIN, EXACT3_PIN,
RUSTUP_TOOLCHAIN and RUST_TREE. Set RUST_TREE to the pinned reference
checkout for comparisons. Select a writable target and cache outside
the checkout. Set KS_FAULT_JOBS to 1 or 2. The check disables release
LTO on both Cargo arms and verifies the compiler's own version against
K_PIN. It needs no Git metadata. Run the following in this directory.

Fresh JSON reports go under `$CARGO_TARGET_DIR/environment-run`.
The linked copies here record the last published run. The [archive
checks](archive.json) compare file contents and modification times
before and after the commands.

- `./check.sh build` builds the joined native archive and Wasm module
  with Lean and records [build.json](build.json). It runs with RUST_TREE unset.
- `./check.sh` harvests Rust answers, checks the overlay byte for byte,
  runs the three-arm replay, executes Wasm in Node and runs a million
  generated cases. It compares the original style and SVG suites and
  requires every observed example binding to change the result when
  skipped. Each seeded fault must fail an actual test after a matching
  positive control. See [evidence](evidence.json).
- The same command finishes with the [Forma check](dependent.json).
  Both suites and the negative control use one test thread.
  `./check.sh dependent` repeats that stage after a full check. It uses
  the instrumented build and the pinned Rust lockfile for additional
  dependencies. A skipped constructor must break the dependent.
- `./check.sh bench` rebuilds without fault injection, checks the seven
  answers and batch checksum, then records nine release pairs and a
  repeated Rust control in [baseline.json](baseline.json). It exercises
  snapshot updates, env and cell parsing, resolution and spacing.
  Peak RSS uses the external time program from PATH with Darwin
  or GNU flags. Measurements include process startup.
  Rerun the full check before repeating the dependent stage after bench.
- In the parent's disposable build, KS_JOINED_CHECK=1 runs focused K
  controls and faults. The lead runs the shared Cargo and Wasm checks.

The [sweep manifest](oracle/sweep-state.json) pins the current replay,
vendor files, tests, scripts, compiler and sample ledgers. The full
check verifies this manifest. Refresh a changed module's sample
before updating the manifest with
`python3 -B environment/oracle/sweep_state.py --record` at the
parent. For separate sampling run the following there with a scratch
TMPDIR, selecting the changed units.

```bash
for unit in "$@"
do
    run='python3 -B environment/oracle/run.py'
    fast="$run $unit"
    kmutate "environment/$unit.lsrk" --max 40 --jobs 2 --root . \
        --out "$TMPDIR/$unit.tsv" --fast "$fast" --run "$run"
done
```

See the [samples](oracle/sweeps.tsv) and [equivalences](mutation-survivors.tsv).
The Rust example and private accessors exercise unchanged reference
bodies. The rounding oracle checks platform ceil against libm 0.2.16.
The [float generator](oracle/float.rs) carries both zeros, both
infinities, subnormals and NaNs with explicit payloads through every
float argument. For both the inlined calls and the callable method,
compare NaN results by class. Compare other values by bits, including
the sign of zero. Save all raw NaN bit differences for inspection.
The test records the ceil comparison count, differences and maximum
ULP distance on each arm. See [research](research.md).

[Entry controls](oracle/entries.py) discover the methods in each
generated overlay and match them to the stock bodies. In a separate
build, each process selects one method. A changed K answer in that
method must be observable. Substituting its original body must defeat
that dependence check. Nested methods use separate scopes. The
ordinary suites and timed build have no original-body switches.

## Adapter boundary

The adapter converts public mutable Rust fields to the declared K
records. K selects the payload offsets and presence mask, edits
the header, copies font bytes, publishes typed rectangle rows and
selects diagnostics. Rust supplies Vec,
String and array backing for the public interface, a mutex and the
requested host operations. Drop releases the backing. K retains no
borrow past return. Const strings and numeric constants come from
the K source. Rust's enum arrays provide the ABI mapping. Both
constructors run K at runtime. Rust constant evaluation cannot call
the bindings, so the disposable adapter loses the const qualifier
on Rect::new and Env::new.

The calc owner supplies comparison text and flattened nodes. The
grid owner lends component order, repeated tracks and calculation nodes.
K computes the dependencies and publishes the typed row projection.
The [callback module](callbacks.lsrk) uses the shared hook, region
and calculation operations. K builds the sampled calculation tree
and returns local diagnostic requests. Dimension::resolve is an
external call requested by ks_cells_request. K evaluates the same
snapshot at both requested bases. The adapter supplies no samples.
Only the two assigned source modules are replaced. Results apply
to the group and the crate-wide flag stays false.

The local scaffolding comprises 739 Rust adapter lines, 1,591 Rust
example, control, accessor, grammar and benchmark lines, 954 Python lines
including the 71-line overlay generator, 1,243 K replay lines and
23 shell lines. These exclude generated bindings and the parent
drivers, grammar runner, Wasm runner and calc projection reused
from their owners. No scaffolding is counted as ported Rust.

## Interface and ownership

The [field inventory](../README.md) fixes the tag order and the
[contracts](NOTES.md) describe publication. The table covers both assigned files.

| Rust surface | K counterpart | Owner |
|---|---|---|
| Edge, Region, SegmentVar, TitleBarVar and ALL, name or prefix, from_index, from_name | ks_edge_*, ks_region_*, ks_segment_var_*, ks_title_bar_var_* | K ordinal and spelling tables |
| SegmentVar::MAX_INDEX, TitleBarVar::PREFIX, ENV_NAMES, LOCAL_PREFIX, KEYBOARD_BOTTOM | ks_segment_var_max_index, ks_title_bar_var_prefix, ks_style_env_env_names, ks_style_env_local_prefix, ks_style_env_keyboard_bottom | K immutable constants |
| Rect::new, is_finite, SegmentVar::of, TitleBarVar::of | KsRect, ks_rect_new, ks_rect_is_finite, ks_env_target_side, ks_segment_var_of, ks_title_bar_var_of | K value |
| Env, default, new and with_{segments,cell_borders,cell_spaces,screen,regions,titlebar_area,insets,viewport} | KsEnv, ks_environment_new, ks_env_project, ks_env_publish, ks_env_replace, ks_env_with_* | K snapshot and exclusive payload words, caller retains backing through last read |
| Env::{inset,root_inset,local_inset,region_inset,is_finite,segments_consistent,segment,titlebar} | ks_env_* | K selects and validates snapshot data |
| EnvRefusal::reason, parse, reads_local_region, css, browser_css | ks_env_refusal_reason, ks_env_parse_term, ks_env_named_term, ks_env_emit_segment, ks_env_emit_regions, ks_style_env_* | K grammar and output, calc supplies comparison text |
| link, linked, enable_strict_local_insets | ks_env_install, ks_env_session, ks_env_notify | K state transitions, host synchronization and diagnostic delivery |
| uses_env, root_font_readers | ks_env_properties, ks_env_root_font_readers, ks_style_props_row_projection, ks_env_grid_inputs | K mask scan, borrowed row and expression projections |
| decode, resolve_inset, resolve, resolve_wide | ks_env_wire_segment, ks_env_substitute, ks_env_sample | K returns an optional segment, points, the original value or Auto |
| COLUMN, ROW, border, space, gap, parse, of | ks_style_cells_*, ks_cells_convert, ks_cells_gap_env | K constants, rounding, numeric parser and row policy |
| Dimension::spaced | ks_cells_basis, ks_cells_request, ks_env_cell_tree, ks_cells_evaluate, ks_cells_comparison, ks_dimension_spaced | K sampling and rounding, enclosing Dimension supplies resolution |
