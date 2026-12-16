# Style effects

The seven assigned Rust files contain 1,539 lines. Six have complete
K implementations. The seventh, effects.rs, still needs Rust for
the caller-selected grammar. [Coverage](coverage.csv) records group
results. The lead owns crate-wide integration.

## Run the checks

Use the pinned environment with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
K_PIN, EXACT3_PIN, RUSTUP_TOOLCHAIN, CARGO_TARGET_DIR and RUST_TREE.
The script also accepts the lane's Rust directory when RUST_TREE is unset.
Run these commands here.

```sh
./check.sh build
KS_FAULT_JOBS=2 ./check.sh
./check.sh bench
```

The build mode uses the style production join on native and Wasm
without reading the Rust source tree. The full check writes
[evidence.json](evidence.json). It runs release Cargo offline and locked,
checks stock results against the committed vectors, runs the K replay
under optimized native, sanitizers, Pilot and Node Wasm, and checks
the Rust overlay and dependent. It reruns 79 explicit faults and checks
the sample records against their input hashes. Bench writes raw timings
and process peak RSS to [baseline.json](baseline.json).

For a fresh sample, run the following in a disposable build directory
via TMPDIR. Inspect each survivor before recording the results. Keep
one row per equivalent mutation in [the ledger](mutation-survivors.tsv).
The sweep checks an unchanged copy first and retries survivors against
the full focused replay.

```sh
export TMPDIR="$CARGO_TARGET_DIR/effects-sweep"
mkdir -p "$TMPDIR"
python3 -B oracle/sweep.py $(cat SOURCES.txt)
python3 -B oracle/sweep_state.py --record
python3 -B oracle/sweep_state.py
```

## Public interface and ownership

| Rust item | K counterpart and owner |
|---|---|
| backdrop::link, effects::link, space::link, shadow::link, stroke::link, symbols::link | ks_fx_link publishes and reads independent bits. The host serializes access and keeps the words alive. |
| effects::Effects, parse | ks_fx_route selects direct, linked or unlinked access. Rust retains the grammar table and invokes the generic picker and its result. |
| BackdropOp, BackdropFilter, parse, check, is_none, css, is_finite | ks_fx_backdrop parses the ordered operation array. ks_fx_empty, ks_fx_backdrop_css and ks_fx_finite consume the range. |
| StyleProps::border_widths, border_widths_in, border_colors, inset_color | ks_fx_width, ks_fx_border, ks_fx_shade, ks_fx_wide and ks_fx_inset_css select sides, request colors, shade both halves and handle registry refusal. |
| shadow::MAX_SHADOWS, BoxShadow, BoxShadows, GlyphShadow, TextShadow, parse, check, shadows, shadow | KS_FX_MAX_SHADOWS, ks_fx_paint, ks_fx_layers and ks_fx_layer own staged rows, color slots and publication. Rust returns borrows of the projections. |
| stroke::parse, SymbolPalette and SymbolPalette::parse | ks_fx_layers owns width, optional color, ordered palette, limits and errors. |
| BoxShadows, TextShadow and SymbolPalette css and wire | ks_fx_paint_css writes canonical layout using color text supplied by the gradient module. |
| space::velocity, rotate, translate, translate_z, perspective, font_stretch, RotateAxis::parse | ks_fx_space owns numeric storage, validation and refusal. |
| RotateAxis, Default, css, is_3d | ks_fx_initial_axis, ks_fx_axis_css and ks_fx_is_3d construct and project axis bits. |
| space::f32_row | ks_fx_value selects a scalar, a typed refusal, a stroke request or a declined row. |

The caller supplies exclusive scratch and output slices. K allocates
slots within those slices, stages unpublished work and returns a
count or refusal. On a trap or failure discard scratch and staged rows.
On success copy the published range before reusing storage. Rust
retains its public Vec, Option, String and borrowed values, maps
tags to enums and static diagnostics and dispatches requested operations
to the existing color, registry and gradient modules. Rust owns the
synchronization primitive. [ABI notes](NOTES.md) describe each request.

## Scaffolding

Line counts exclude generated bindings, vector data and shared tooling.
None of these lines count toward the port.

| Group-local scaffolding | Lines |
|---|---:|
| Rust bridge, diagnostic strings and border adapter | 274 |
| Python overlay and link adapter | 138 |
| Rust example, reference, access observer, generator, math observer and bench | 929 |
| K replay and private state tests | 379 |
| Python drivers, generation, instrumentation and mutation tools | 565 |
| Shell entry point | 15 |
