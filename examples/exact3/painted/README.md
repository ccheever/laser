# Painted

Interface plan at the Exact3 pin. See coverage.csv for the implemented subset.
A snapshot supplies borrowed scene rows during a synchronous projection.
The caller owns the returned Rust values. A refusal discards scratch output.

| Rust | K boundary | Owner |
|---|---|---|
| Frame, Clip::{Unspecified, Unclipped, Rectangle} | painted frame bits and clip tags 0, 1, 2 | scene geometry, K clip choice |
| Accessible (node, role, level, name, platform_name, frame, takes_input, reachable, children), read_accessibility | painted_access | K tree projection |
| RoleDrawing (role, flags), Drawing (node, rectangle, paint, text, font, heading, colour, drawn_by_role, clip) | painted_draw | K selects facts and composes faces |
| Read (revision, accessibility, display, covered, owned), read | painted_read | K partitions paint order and reports refusal |
| Read::require_clips | painted_clips | K validates all clip tags |
| Read::accessibility_text, display_text | painted_access_text, painted_display_text | K orders and formats lines |
