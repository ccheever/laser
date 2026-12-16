# Metal preflight

| Rust entry | K owner | Host loan |
|---|---|---|
| texture_descriptor and transient uses in Checks::command | gm_validation_texture | Device usage bits, operation and attachment actions |
| SetScissor | gm_validation_clip | Rectangle and target extent |
| Checks::reflect_compute_pipeline | gm_validation_threads | Reflected workgroup dimensions and granted limits |
| Checks::draw_bounds, vertex_bytes and index_bytes | gm_validation_draw | The current index, bound lengths and ordered layouts |
| Checks::reflect_pipeline | gm_stage | A stage lookup and a reflection observation from the manifest |
| check_draw_state and check_compute_state | gm_minimum | Each bound entry in visitation order with its type and full byte length |
| MetalDevice::shader_reflection and the Checks::variants callback | gm_library_key and gm_variant_find | Sorted shader and layout keys and matching references from the current catalogue |
| Checks::new, with_compute_limits, command, minimums and compute_minimums | Checks and validation view in Rust pending device integration | Frame and borrowed resource tables |

## Live catalogue

The [selector](oracle/adapter/variant.rs) borrows up to 64 sorted
entries per call. K assembles the 64-byte keys and chooses the first
or exact match. The host maps the returned ordinal to the original
borrowed object. Registration asks for the first reflection. Render
requires an exact layout. Compute retries explicitly after an exact
miss. Only the populated prefix is visible, even after a full window.
The loan ends before any registration can edit or replace a variant.
The host keeps the catalogue, reflection data and registration commit.

## Check the boundary

Run `./check.sh` here for the isolated differential and `../check.sh`
for the joined Metal and painter suites. The group check extracts the
original lookup from the pinned device and compares 3,158 queries with
the actual adapter. It checks returned addresses as well as values,
including reverse insertion order, later windows, replacement and
removal. A second build changes K replies in scratch. Thirteen controls
substitute the original Rust result at the adapter boundary. Each
must fail its own assertion. The three lookup controls isolate key
assembly, first match and exact match.

The parent runs 14 validation cases in isolated processes. Two cache
invalidation cases and both hostile cases require the K selector.
The empty catalogue needs no key construction. Tests using their own
Checks closures continue to exercise the other K decisions. The
[archive cases](../archive/oracle/cases.json) require lookup in 20
additional processes. Three bypass checks distinguish conflict detection,
a subsequent commit and the expected binding refusal before repair.

Scaffolding includes 532 Rust oracle lines and 89 Rust adapter lines.
The [parent inventory](../README.md#scaffolding) counts the other helpers.

## Reproduce the lookup baseline

Run from the Metal crate root with RUST_TREE set to the pinned checkout.

```sh
./check.sh build
node validation/oracle/variants.mjs "$CARGO_TARGET_DIR/metal_reports/metal_joined.wasm"
python3 validation/oracle/measure_variants.py
python3 validation/oracle/measure_variants.py noise
```

The wasm32 probe varies window lengths from zero through 64. It checks
8,450 ordinals and 4,221 malformed or short loans. The native benchmark
runs 24,000 queries against 129 rows, including early and late hits,
exact misses and unknown shaders. It checks the same returned values
and checksum for each arm. After a warm-up pair it alternates the order
of seven pairs and records elapsed time and peak process RSS. The
[paired samples](oracle/variant-baseline.csv) show a median of 0.610 ms
for Rust and 30.644 ms for the K adapter. The [noise control](oracle/variant-noise.csv)
runs the Rust path twice. These samples exclude SDK calls and staging.

On an Apple Metal host, run `python3 validation/oracle/measure_registration.py`
after the same build for the [registration suite samples](oracle/registration-baseline.csv).
The driver builds the five unchanged tests with Cargo release settings,
first with the pinned crate and then with the joined adapter. Each
timed process runs all five tests serially. Two further labels run the
same stock executable for a noise control. This includes launch, shader
baking, SDK work, archive I/O and teardown. The paired differences
overlap the variation between stock runs.
