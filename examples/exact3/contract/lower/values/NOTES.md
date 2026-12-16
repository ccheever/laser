## For the lead

No frozen record changes requested. Use sources.txt for production order.

For grouped metrics, pass the published bytes from cl_values_grouped
to cl_values_metric_assert in debug builds. Zero accepts the metric.
A positive length gives the schema assertion message to raise at the
Rust boundary. CL_NONE means invalid bytes or insufficient capacity.
The release path needs only the spelling. Check lengths and ordinals
before projecting into u32 and discard incomplete output on refusal.

The edits interface is callable. Pass a three-u32 result to
cl_edits_role_hint(text:, colour:, edit result:). Zero means no edit,
one stores start and exclusive end in UTF-8 bytes and an opaque fix.
CL_NONE reports malformed input. Preserve the original word slice.
cl_edits_clause(word:, fix:, edit dst:) and
cl_edits_lead(attr:, text:, word:, hint:, edit dst:) return byte counts
or CL_NONE on insufficient space. cl_edits_shifted(edit hint:, offset:)
moves the interval into a larger value and preserves the fix.
The non-colour path is available for decorations. The colour path
also handles unrecognized Exact and UIKit spellings.

## Style and property validation

The first call to `cl_values_check_style_value` returns a packed u64.
High words 1 through 7 are failures with the diagnostic length below.
Zero is done, 10 requests mode pins and 11 requests the measure row
followed by validation with the syntax in the low word. Keep the first
failure and let the theme producer contextualize the main token error.
Use `cl_values_style_tasks` on preorder result nodes, including the
conditional, match and let parents. The mask bits in ascending order
are metric, platform colour, gradient template, intrinsic height, text
and final intrinsic height. Preserve the root attribute span and use
expression spans for the other nodes.

For text pass the original spelling to `cl_values_style_text` in phases
0 through 3. Pass measure presence, authored status and metric presence
separately. Tags 12 through 16 request transition, background, mask,
shadow and corner validation respectively. `cl_values_style_literal`
returns 20 for number, 21 for auto, 22 for percent and 23 for text.
`cl_values_probe_row` requests a dynamic setter with 17. Keep setter
state across the ordered rows of that literal. Use `cl_values_reason`
for edit, SVG, named and fallback precedence. Check faces and computed
string arms after the literal probes. A gap's known results come from
components_frames and keyframes. Resume `cl_values_check_gap_results`
after the selected reply, stopping on the first check failure.

`cl_values_prop_request` selects media, image hint, role, material or
symbol work before `cl_values_check_prop_value`. Preserve checked type
and design generations through all requests. The standalone driver uses
the shared vendor files and the locales and params modules in addition
to tags and foundation. The full join supplies these already.

## Parent integration

Still needed from the parent are checked expression and scope projections
from contract-types, theme pins and measures, shorthand and known-value
projections, kernel setters and unset predicates, colour, gradient and
motion parse results, Forma design validation, role, image, symbol and
media providers, font faces, SVG and native predicates. The overlay uses
the Rust producers for these operations. It can query pure types eagerly,
including unused initializers. K controls arm visits, lexical lookup and
memoization. The stock test runs and added probes are reported separately.
