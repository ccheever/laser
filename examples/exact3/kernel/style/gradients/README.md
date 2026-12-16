# Gradient grammar and placement

Run ./check.sh in this directory using the same environment as
the parent. The [entry points](NOTES.md) implement the active
subset of the [parent inventory](../README.md). For a focused
sweep repeat the following command from the parent for every
file in SOURCES.txt.

```
kmutate gradients/grammar.lsrk --root . --run 'python3 -B gradients/oracle/run.py'
```

K controls layer and mask limits, UTF-8 splitting, unsupported
function detection, directions, conic angles, positions, extent
and radius selection, placement of interpolation clauses, color
text requests, position validation, errors, stop fix-up, geometry,
premultiplied ramps and size-dependent placement. The original
schema provider computes a line. The color provider parses the
interpolation method. The shared math comes from base 007.

Rust presents the public gradient and stop vectors, binds the
Wasm link, dispatches each color request, drives appearance and
wide lookups, resolves and interpolates colors and writes CSS
and wire text. During microscopic repetition it supplies the
requested resolved ramp. K publishes both fixed colors, the
positions and the interpolation policy in publish.lsrk.
The callback trace carries the exact joined token and the status
returned by the original color owner. The K replay compares that
token before consuming the status.

The fixed oracle checks both image and mask results, diagnostic
bytes, placement geometry, stop units, interpolation modes, color
request order, transparent neighbors and placement panics.
Original tests include the patch reader and writer in the style
suite. The seeded generator compares one million inputs per entry.
The math reference uses libm 0.2.16. Platform differences are
reported by call with the maximum ULP distance, with NaNs compared
by class. Positions and geometry otherwise retain all binary32 bits.

The Rust harness has 615 lines and the adapter has 321 lines.
They share another 73 lines of ABI conversions. None count as K.

## Interface and ownership

The parent inventory names the logical interfaces. The table maps them
to the group ABI. New entries marked planned are the remaining work.

| Rust | K projection or entry | Owner |
|---|---|---|
| MAX_STOPS, MAX_LAYERS | ks_grad_finish (64), ks_grad_layers (4) | grammar |
| REFUSED, refused_function, split_top | ks_grad_diagnostic, ks_grad_refused, ks_grad_split | grammar borrows UTF-8 |
| link, BackgroundImage::parse | ks_gradient_link, ks_background_image_parse (planned) | artifact link state |
| BackgroundImage, check, check_mask, gradient, layers | KsBackgroundImage span, ks_grad_layers, ks_grad_header, ks_grad_mask, first and all projections | snapshot retains ordered layers |
| Gradient, Stop, StopUnit | KsGradient, KsStop, ks_grad_stop, ks_grad_result, ks_grad_finish, ks_color_set | snapshot retains positions, authored colors and interpolation |
| GradientKind, Direction, Extent, RadialSize, Length | KsGradientKind, KsDirection, ordinal, KsRadialSize, KsGradientLength in the header | layer owns descriptor |
| Direction::axis, Geometry, Gradient::geometry | ks_grad_axis, KsGeometry, ks_grad_geometry | call publishes copied geometry |
| Gradient::needs_box, placed, placed_with | ks_grad_needs_box, ks_grad_place, ks_grad_publish, ks_grad_average | placement call owns temporary cycles, caller keeps committed ramp |
| Lookup | captured or live wide table responses | color owner retains registry through last read |
| Gradient::is_scheme_aware, interpolation | ks_gradient_is_scheme_aware, ks_gradient_interpolation (planned) | reader borrows appearance and lookup results |
| Gradient::resolved, resolved_with, interpolated | ks_gradient_samples (planned) | sampling call owns stop sequence and output cursor |
| premultiplied_ramp | ks_grad_premultiply | painter retains returned prefix |
| BackgroundImage::css, wire and Gradient::css, wire | ks_gradient_text (planned) | writer borrows layer data and publishes UTF-8 |
| ColorText, color_css, color_text | mode ordinal and ks_gradient_color_text (planned) | writer borrows registry text |
