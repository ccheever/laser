# Gradient grammar, rendering and placement

Run `./check.sh` with the environment described in [PORTING](../../../PORTING.md)
and the pinned source tree in `RUST_TREE`. `./check.sh build` builds standalone native and
Wasm libraries with no Rust reference. `./check.sh bench` measures
ordered parsing and CSS output. `./check.sh combined` invokes the parent
style check, whose waiting ledger is maintained by the lead.
The check writes evidence.json and baseline.json under
`$CARGO_TARGET_DIR/gradients`. It never updates the committed reports.
Run the commands separately because they share disposable workspaces.

## What crosses the boundary

The K layer reader owns tokenization, provider order, stop admission,
diagnostics, fix-up and publication. It maintains a fixed staging table
and two overflow entries. It can still report a bad later argument
before rejecting a long list. No invalid layer becomes visible.
The adapter supplies exclusive backing buffers, releases them on return
and converts committed prefixes into the Rust API types. A trap discards
the transaction. [NOTES](NOTES.md) specifies layouts and retry rules.

The gradient session borrows shared K paint rows, wide entries and color
tables. It calls the published parser, role and wire writers, lookup,
interpolation and resolution functions. The host supplies the link bit,
theme substitution and registry operations, including the user-provided
wide lookup. K retains one answer per occurrence. When the method is
implicit, the first lookup pass selects the method and the second pass
supplies the samples. A caller can return different colors on these
passes. A previously selected legacy method stays legacy. The K library
also exports the independent packed-word sampler for vector replay.

The parent flattens the production sources and shared modules. The
focused check uses the same production join and tests a separate K
consumer importing the five selected modules. See [the lead notes](NOTES.md)
for the current parent ledger and callback boundaries.

## Evidence

The focused harness compares [fixed records](oracle/vectors.txt),
including provider traces, refusals, text, geometry, authored colors
and every channel and position of sampled ramps. It also compares
one million generated inputs each for image checks, mask checks,
splitting, unsupported functions, headers, stops, linked image parsing
and color parsing. The geometry oracle
uses libm 0.2.16 and records platform differences separately. NaNs
are compared by class in the math statistics. Fixed records compare
bytes including signed zero. The unchanged style tests include patch
codec coverage. The SVG dependent links the same library, though its
suite did not call a gradient binding. The Node tests run the portable
K exports. The Rust Wasm loader is outside that test.

[Manual faults](oracle/mutations.tsv) and [sweep results](oracle/sweeps.tsv)
are bound to the compiler and exact replay sources, including all
selected providers and vector bytes. The manual check reruns changed
inputs. For a changed sweep run the command in the command column from
the parent with `--out gradients/oracle/sweeps/NAME.tsv`, replacing
NAME with the module stem. Inspect every survivor and record proven
equivalences in [the ledger](mutation-survivors.tsv). After refreshing
all affected sweeps run `python3 -B oracle/audit.py --record` here.
The normal check validates the hashes and counts.

A positive trace collects every adapter binding reached by the fixed
oracle. Each binding is then skipped in one run and its return replaced
after a real call in another. Each run must fail or produce a different
result. The committed sweeps retain the original programs for unchanged
files. The session replay additionally tests all sample records through
the shared callback surface. Two directed mutations verify the independent
admission checks exposed by the sweep.

## Interface and ownership

The parent inventory names the logical interfaces. The table maps them
to the group ABI.

| Rust | K projection or entry | Owner |
|---|---|---|
| MAX_STOPS, MAX_LAYERS | ks_grad_finish (64), ks_grad_layers (4) | grammar |
| REFUSED, refused_function, split_top | ks_grad_diagnostic, ks_grad_refused, ks_grad_split | grammar borrows UTF-8 |
| link, BackgroundImage::parse | ks_gradient_link, ks_background_image_parse, ks_grad_open_image, ks_gradient_linked | artifact link state |
| BackgroundImage, check, check_mask, gradient, layers | ks_grad_layers, ks_gradient_step, ks_grad_mask, ks_background_image_gradient, ks_background_image_layers | snapshot retains ordered layers |
| Gradient, Stop, StopUnit | ks_grad_stop, ks_grad_result, ks_grad_append, ks_grad_finish, ks_color_set | snapshot retains positions, authored colors and interpolation |
| GradientKind, Direction, Extent, RadialSize, Length | ks_grad_header words 0–7 for shape, angle, extent and lengths | layer owns descriptor |
| Direction::axis, Geometry, Gradient::geometry | ks_grad_axis, ks_grad_geometry (five words) | call publishes copied geometry |
| Gradient::needs_box, placed, placed_with | ks_grad_needs_box, ks_grad_place, ks_grad_publish, ks_grad_place_positions, ks_grad_placed_layer, ks_grad_average | placement call owns temporary cycles, caller keeps committed ramp |
| Lookup | captured or live wide table responses | color owner retains registry through last read |
| Gradient::is_scheme_aware, interpolation | ks_gradient_is_scheme_aware, ks_grad_route, ks_gradient_how | reader borrows appearance and lookup results |
| Gradient::resolved, resolved_with, interpolated | ks_grad_capture, ks_grad_pixels, ks_grad_linear | sampling call owns stop sequence and output cursor |
| premultiplied_ramp | ks_grad_premultiply | painter retains returned prefix |
| BackgroundImage::css, wire and Gradient::css, wire | ks_gradient_text | writer borrows layer data and publishes UTF-8 |
| ColorText, color_css, color_text | ks_grad_reference, ks_color_reference_css, ks_color_wire_text | writer borrows registry text |
