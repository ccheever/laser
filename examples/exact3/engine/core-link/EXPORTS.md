# Core-link shared K interface, version 1

Copy the modules below into one directory as siblings, keeping the
basenames. Import the records from their defining modules. Paths in
this document are relative to engine/core-link. The three public
modules are usable without a Rust tree. Dispatch slots identify
operations within a field's own table. They are never addresses.

## Apple product links

Vendor [shared/cl_product.lsrk](shared/cl_product.lsrk),
[vendor/engine/core-plan/types.lsrk](vendor/engine/core-plan/types.lsrk)
and [shared/vendor/links.lsrk](shared/vendor/links.lsrk). The latter
is core-plan/admission/links.lsrk. Use a single copy of core-plan's
types. See [the importing client](shared/tests/product_tests.lsrk).

* `cl_style_column(column)` accepts Web 0, Ios 1, Mac 2, Neutral 3,
  Material 4 and Terminal 5. Check an external number before use.
* `cl_dynamic(column)` and `cl_dynamic_images(column)` return a
  `ClProduct` by value. Read `links` as a `CpLinks`, `style` as a
  `CpStyleUnit` and `sources` as a `CpSourceLinks`. Each value owns
  its selectors. Its lifetime is independent of the input.
* `cl_in_column(product, column)` returns a copy with the session
  column changed. It preserves the original parser specialization.
  Apple starts with Web and rebinds to the host column. The image
  variant changes paint, while both property masks include IMAGES.
* `selection` is Links::selection. `cl_select_product(p)` computes it
  after a mask edit. For these products data, edits and routes are
  enabled. A missing link is 0xffffffff. The dynamic style unit is
  indexed by 1 + parser column, plus 6 for image paint. The parse
  slot is 1 + parser column and paint is 1 for bound or 2 for image.
  `paint_rows`, `region_rows` and `style_choices` are the masks for
  dynamic_bound_with, tab_regions_with and baked prepare_with.

All other present CpLinks fields select slot 1 in their respective
dynamic tables. The required providers are admit_clipboard(true),
core-eval lower/supports/run, driver_all_without_inline, ROUTES,
delivering tab regions with descriptions and delivered lookup,
bound_clips(true), development DATA, listing with paged failure records,
THEME, TAB_COLUMNS and the full native table. Style slot 1 per field
uses DYNAMIC_STYLES, including border, block and display checks,
grid, offsets, math, font, typography, insets, named lengths, metric,
baked preparation and painted binding. Source fields use core-plan's
source descriptor conventions. Preview alone can upgrade data to
slot 2 (accounts) and theme to slot 2 (FULL_THEME). The provider owns
actual callable implementations and session storage.
