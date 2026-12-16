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

## Difftest boot and provider diagnostics

Add [shared/cl_boot.lsrk](shared/cl_boot.lsrk),
[shared/vendor/admission_types.lsrk](shared/vendor/admission_types.lsrk)
and [shared/vendor/admission.lsrk](shared/vendor/admission.lsrk) to the
product files. Both admission files come from core-plan/shared. See
[the importing client](shared/tests/boot_tests.lsrk).

* `cl_observe_boot(plan, root, facts, now_bits)` returns a fresh
  `ClBoot` for session 1, zero constraints and Web. Lend the root
  string "/" and the complete launch facts, even when default.
* `cl_boot_at_with_facts(plan, session_id, width, height, location,
  now_bits, column, facts)` also accepts arbitrary session inputs.
  Sizes are signed 1/64 points. The clock is raw binary64 milliseconds.
  Plan and location handles must be nonzero. Zero facts means None.
  Session IDs and clock bits are u64. Use the returned text column for
  SessionInputs. Material and Terminal use Web text metrics. The parser
  keeps its own column. The product property mask includes CONTROLS.
* Hold each operation's loans in its own table. Keep the returned
  product at links slot 1. Process only the current `request`, then
  call `cl_boot_answer(edit boot, reply, result, diagnostic)`. Reply
  repeats that request. Supply one nonzero success handle or one
  nonzero diagnostic handle. Keep the provider's original diagnostic
  text, including any authored slot, derive or type name.

| Request | Provider action | Successful result |
|---|---|---|
| 1 | Transfer or retain the plan | Transferred plan handle |
| 2 | admit_linked with DATA and all SELECT bits | Admission and counts handle |
| 3 | require_supported with all SELECT bits | Same handle as step 2 |
| 4 | boot_with_facts with that admission, session, constraints, location, clock and `cl_boot_facts(boot)` | New session handle |

Read the result on the same cursor. Request 6 publishes `session`.
Request 5 publishes `diagnostic` and `failed_at`, without a session.
Request 7 refuses an invalid column before any provider call. Use
`cl_boot_column_error` for its UTF-8 text (UINT32_MAX on a short loan).
Return 8 rejects a completion without changing the cursor. Once a
terminal result has been consumed, release temporary handles. The
session provider retains its own loans. The observer still owns
mapping the provider error and hydrating persisted slots.
