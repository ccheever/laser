## For the lead

No shared declaration changes requested. The range descriptor stays private.

The Contract syntax port uses two spaces and the base modules use tabs.
All vendored files are byte-identical. In web/oracle/join.py assemble,
replace the line appending to body with this indentation normalization
for the scratch source, matching contract/syntax/oracle/join.py.

    body.append(re.sub(r'^\t+', lambda m: '  '*len(m.group()), line))

Without this, joining embed and edits stops with “K line 1751: mixed
indentation. Use one tab or two spaces per level throughout the file”
at CsRange in vendor/syntax/shared.lsrk. The edits group has an order
file. No shared web record needs to change.

Consumer follow-up for the partial rows

* The candidate proof currently receives a Plan projection, including
  mode::read token names and kernel theme admission. It returns changed
  binding and theme bitmaps. A future Plan owner must provide structure
  and encoded views after applying the theme and binding masks.
* web_edits_render needs mode::leaf output for each changed binding
  under the old and new plan. The adapter passes text spans and the
  presence, themed, root-height and paired bits. web_surface_paint needs
  the same callback at the control tuples.
* The design owner supplies immutable site handles and commits the
  selected generation. K uses a private ordered index over those handles.
  No layout change to WebPaintPublication is needed for these steps.

The final embed plus edits check reproduced the indentation error at
line 1751. Normalizing leading tabs only in scratch made the two-module
check pass. Lean then approved 2,038 of 3,354 sites in that combined
module. Group-only verification counts are in evidence.json.
