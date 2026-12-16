# Gradient grammar, rendering and placement

Run `./check.sh` with the environment described in [PORTING](../../../PORTING.md)
and the pinned source tree in `RUST_TREE`. The lane launcher supplies the
tree when it is unset. `./check.sh build` builds standalone native and
Wasm libraries with no Rust reference. `./check.sh bench` measures
ordered parsing and CSS output. `./check.sh combined` invokes the parent
style check, whose waiting ledger is maintained by the lead.

## What crosses the boundary

The K layer reader owns tokenization, provider order, stop admission,
diagnostics, fix-up and publication. It maintains a fixed staging table
and two overflow entries. It can still report a bad later argument
before rejecting a long list. No invalid layer becomes visible.
The adapter supplies exclusive backing buffers, releases them on return
and converts committed prefixes into the Rust API types. A trap discards
the transaction. [NOTES](NOTES.md) specifies layouts and retry rules.

The color owner supplies live or captured entries, appearance-resolved
bytes for non-wide colors, and role or platform text for the requested
mode. Rust still provides those other modules in the focused overlay.
K selects wide halves, interpolation policy, sample ordering and
missing-component endpoints. It also clips resolved samples, computes
repetition and publishes solid averages. K writes both text forms using
the shared shortest-number and color providers. The host retains the
artifact link bit and executes requested lookups in order. The original
Rust constants and public types remain available to dependent code.

## Evidence

The focused harness compares [fixed records](oracle/vectors.txt),
including provider traces, refusals, text, geometry, authored colors
and every channel and position of sampled ramps. It also compares
one million generated inputs per parser entry. The geometry oracle
uses libm 0.2.16 and records platform differences separately. NaNs
are compared by class in the math statistics. Fixed records compare
bytes including signed zero. The unchanged style tests include patch
codec coverage. The SVG dependent links the same library, though its
suite did not call a gradient binding. The Node tests run the portable
K exports. The Rust Wasm loader is outside that test.

[Manual faults](oracle/mutations.tsv) and [sweep results](oracle/sweeps.tsv)
are bound to the compiler and exact replay sources, including all
selected providers and vector bytes. The manual check reruns changed
inputs. For a changed sweep run the command in the last column from
the parent with `--out gradients/oracle/sweeps/NAME.tsv`, replacing
NAME with the module stem. Inspect every survivor and record proven
equivalences in [the ledger](mutation-survivors.tsv). After refreshing
all affected sweeps run `python3 -B oracle/audit.py --record` here.
The normal check validates the hashes and counts.

The Rust oracle has 820 lines including the timing driver. The adapter
has 485 lines across parse, methods, placed, image and render. They
share 128 lines of ABI conversions. None count toward the port.

## Interface and ownership

The parent inventory names the logical interfaces. The table maps them
to the group ABI.

| Rust | K projection or entry | Owner |
|---|---|---|
| MAX_STOPS, MAX_LAYERS | ks_grad_finish (64), ks_grad_layers (4) | grammar |
| REFUSED, refused_function, split_top | ks_grad_diagnostic, ks_grad_refused, ks_grad_split | grammar borrows UTF-8 |
| link, BackgroundImage::parse | ks_gradient_link, ks_background_image_parse | artifact link state |
| BackgroundImage, check, check_mask, gradient, layers | ks_grad_layers, ks_gradient_step, ks_grad_mask, ks_background_image_gradient, ks_background_image_layers | snapshot retains ordered layers |
| Gradient, Stop, StopUnit | ks_grad_stop, ks_grad_result, ks_grad_append, ks_grad_finish, ks_color_set | snapshot retains positions, authored colors and interpolation |
| GradientKind, Direction, Extent, RadialSize, Length | ks_grad_header words 0–7 for shape, angle, extent and lengths | layer owns descriptor |
| Direction::axis, Geometry, Gradient::geometry | ks_grad_axis, ks_grad_geometry (five words) | call publishes copied geometry |
| Gradient::needs_box, placed, placed_with | ks_grad_needs_box, ks_grad_place, ks_grad_publish, ks_grad_average | placement call owns temporary cycles, caller keeps committed ramp |
| Lookup | captured or live wide table responses | color owner retains registry through last read |
| Gradient::is_scheme_aware, interpolation | ks_gradient_is_scheme_aware, ks_gradient_interpolation | reader borrows appearance and lookup results |
| Gradient::resolved, resolved_with, interpolated | ks_gradient_samples | sampling call owns stop sequence and output cursor |
| premultiplied_ramp | ks_grad_premultiply | painter retains returned prefix |
| BackgroundImage::css, wire and Gradient::css, wire | ks_gradient_text | writer borrows layer data and publishes UTF-8 |
| ColorText, color_css, color_text | mode ordinal and ks_gradient_color_text | writer borrows registry text |
