# Effects

From this directory run `./check.sh` with the crate environment.
`./check.sh build` checks the production library without a Rust tree.
See [the ABI notes](NOTES.md) and [the file ledger](coverage.csv).

| Rust surface | K entry | Work still in Rust |
|---|---|---|
| effects::parse, link, Effects | ks_fx_route | Publication, generic picker and invocation |
| BackdropFilter::parse, check, css, is_finite | ks_fx_backdrop, ks_fx_backdrop_css, ks_fx_finite | Link, BackdropOp vector and is_none |
| StyleProps::border_widths, border_widths_in, border_colors and inset_color | ks_fx_width, ks_fx_shade, ks_fx_wide | Gather sides, dispatch colors, resolve references, convert and intern wide colors |
| BoxShadows and TextShadow parse, check, css and wire | ks_fx_paint, ks_fx_paint_css | Link, requested colors, BoxShadow and GlyphShadow storage and borrows |
| velocity, rotate, RotateAxis::parse and css, translate, translate_z, perspective, font_stretch and f32_row | ks_fx_space, ks_fx_axis_css, ks_fx_value | Link, default axis, is_3d, public carriers and error types |
| stroke::parse | ks_fx_paint | Web link and requested colors |
| SymbolPalette::parse, css and wire | ks_fx_paint, ks_fx_paint_css | Web link, requested colors and list publication |

The generated comparison uses the same value adapter as the
integrated build. The stock observer returns each color reply
unchanged. The replay compares requested bytes before supplying
the recorded reply. A malformed word and a valid word followed
by an unrelated error must produce the same requests as Rust.
Binary32 and binary64 are compared by bits including signed
zeros, with NaNs compared by class. The math harness records
differences from the platform and takes reference answers from
libm 0.2.16. Web gating is also exercised by a disposable native
copy of the web branch. The actual K replay runs under Node.

The integrated build adds 56 forwarding lines across the seven
modules, one module declaration, 144 lines of shared Rust bridge
and 56 error-table lines. The test copy of the web module takes
52 lines. Other instrumentation includes 24 Rust lines for
access and tracing, a component observer extracted from border,
and the 33-line platform counter. The Rust example, reference
helpers and generator use 789 lines. None count as ported source.

## Interface for the ownership pass

The table above describes the starting point. The target interface follows
the shared style record declarations. The scalar adapter translates Rust
enums and borrows to these representations. Each call owns its scratch
arrays and publishes only the count returned on success.

| Rust item | K entry and owner |
|---|---|
| backdrop::link, effects::link, space::link, shadow::link, stroke::link, symbols::link | ks_fx_link owns the one-way state transition. The host serializes access to the state word. |
| effects::Effects, parse | ks_fx_route selects the grammar source. The host supplies the opaque generic picker. |
| BackdropOp, BackdropFilter, parse, check, is_none, css, is_finite | ks_fx_backdrop owns the operation array and order. ks_fx_empty, ks_fx_backdrop_css and ks_fx_finite read the published range. |
| StyleProps::border_widths, border_widths_in, border_colors, inset_color | ks_fx_width, ks_fx_border, ks_fx_shade and ks_fx_wide own side selection, color requests, shading and refusal fallback. |
| shadow::MAX_SHADOWS, BoxShadow, BoxShadows, GlyphShadow, TextShadow, parse, check, shadows, shadow | KS_FX_MAX_SHADOWS, ks_fx_layers and ks_fx_layer own staged and published rows and packed color references. |
| stroke::parse, SymbolPalette and SymbolPalette::parse | ks_fx_layers owns width, optional color and palette order. |
| BoxShadows, TextShadow and SymbolPalette css and wire | ks_fx_paint_css writes canonical bytes with the gradient owner's color spelling. |
| space::velocity, rotate, translate, translate_z, perspective, font_stretch, RotateAxis::parse | ks_fx_space owns numeric storage and accepts or refuses the whole value. |
| RotateAxis, Default, css, is_3d | ks_fx_initial_axis, ks_fx_axis_css and ks_fx_is_3d project the three axis bits. |
| space::f32_row | ks_fx_value selects a scalar, a typed refusal, a stroke request or a declined row. |

Rust callers retain their public return values and references. Registry
entries, theme resolution and gradient color text belong to their
respective modules outside these seven files.
