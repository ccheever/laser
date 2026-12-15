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
