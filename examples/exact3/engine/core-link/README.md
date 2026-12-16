# Core link in Laser K

**Experimental, partial.** The 12 production files have K code. The
33 link-map examples and 20 Rust test files remain uncredited. The
[ledger](coverage.csv) uses physical Rust lines at the Exact3 pin.
The [evidence](evidence.json) records the two blocked full builds
alongside the independently runnable checks. No whole-crate
integration is claimed.

Six source files have K implementations covering their local logic.
They are the CLI, box values, development configuration, fonts, native
configuration and Tier 2. Calls into other files still cross the mixed
workspace. In particular, an emitter can select its target in K and
then reach Rust for common product generation. Admission, boot,
kernel style parsing, driver attachment and general math evaluation
are incomplete. The overlay exists only in the test build.

## Shared K callers

[EXPORTS.md](EXPORTS.md) lists the frozen sibling modules, ownership
and request order for Apple, semantics/difftest and the CLI. The first
two use a common column-bound product. The CLI uses the same selection
and retains plan, target and source identities across adviser calls.
Compile the importing clients without a Rust tree using
`python3 oracle/peers.py test` with the compiler, pin and target
environment below. The default check also runs the native differential.

## Interface and ownership

Entries marked planned give the intended boundary. The caller lends a validated plan for a synchronous operation. IDs,
offsets and lengths use u32. The caller publishes only the reported
prefix on success. A refusal discards scratch storage. A trap publishes
nothing and loses the exact charge. Each session retains its column and
plan. No borrowed pointer may survive a yield.

| Rust public item | K destination | State owner |
|---|---|---|
| `emit_collection` | `cl_emit_collection` | K selects and writes links from six Rust collection facts. |
| `DYNAMIC` | `cl_DYNAMIC` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `dynamic` | `cl_dynamic` | K builds a column-specific CpLinks, style and sources with bound paint. Providers own the typed callbacks. |
| `dynamic_images` | `cl_dynamic_images` | K selects image paint independently of the region and property masks. |
| `terminal` | `cl_terminal` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `admit` | `cl_admit` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `admit_ios` | `cl_admit_ios` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `translate` | `cl_translate` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `boot` | `cl_boot` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `boot_at` | `cl_boot_at` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `boot_at_with_facts` | `cl_boot_at_with_facts`, `cl_boot_answer` | K selects the text column, controls, product and facts. The core-plan provider owns linked admission, support checks, session construction and error strings. |
| `layout_link` | `cl_layout_link` | Link selection owns flags and output. Core plan owns sessions. |
| `emit` | `cl_emit_profile` | K selects flags. Rust still composes the common product. |
| `emit_images` | `cl_emit_profile` | K selects flags. Rust still composes the common product. |
| `emit_tier2` | `cl_emit_profile` | K selects flags. Rust still composes the common product. |
| `emit_images_tier2` | `cl_emit_profile` | K selects flags. Rust still composes the common product. |
| `emit_terminal` | `cl_emit_profile` | K selects flags. Rust still composes the common product. |
| `emit_terminal_module` | `cl_emit_profile` and `cl_terminal_module` | K selects flags. Rust still composes the common product. |
| `linked_styles` | `cl_linked_styles` (planned) | Link selection owns flags and output. Core plan owns sessions. |
| `development` | `cl_development` and `cl_dev_catalogue` | K writes both constant source expressions and selects the runtime data, theme and mask. |
| `plan_uses_custom_fonts` | `cl_plan_uses_custom_fonts` | Font scan owns selection and JSON order. |
| `plan_uses_font_typography` | `cl_plan_uses_font_typography` | Font scan owns selection and JSON order. |
| `plan_uses_android_typography` | `cl_plan_uses_android_typography` | Font scan owns selection and JSON order. |
| `serialize_custom_font_stacks` | `cl_serialize_custom_font_stacks` | Font scan owns selection and JSON order. |
| `plan_uses_select` | `cl_plan_uses_select` | Font scan owns selection and JSON order. |
| `plan_uses_images` | `cl_plan_uses_images` | Plan scan owns decisions and site order. |
| `plan_uses_native_tab_bar` | `cl_nodes` | Plan scan owns decisions and site order. |
| `plan_uses_material` | `cl_surface` and `cl_surface_word` | K evaluates active binding domains with the schema image. |
| `plan_uses_element_scroll` | `cl_queries, cl_command` | Plan scan owns decisions and site order. |
| `plan_uses_field_commands` | `cl_queries, cl_command` | Plan scan owns decisions and site order. |
| `plan_uses_window_commands` | `cl_queries, cl_command` | Plan scan owns decisions and site order. |
| `plan_uses_host_commands` | `cl_queries, cl_command` | Plan scan owns decisions and site order. |
| `plan_uses_set_scheme` | `cl_queries, cl_command` | Plan scan owns decisions and site order. |
| `plan_uses_open_window` | `cl_queries, cl_command` | Plan scan owns decisions and site order. |
| `plan_uses_color_scheme` | `cl_plan_uses_color_scheme` | Plan scan owns decisions and site order. |
| `plan_uses_accent_color` | `cl_plan_uses_accent_color` | Plan scan owns decisions and site order. |
| `plan_uses_colour_roles` | `cl_border_roles` (partial) | K owns side overrides and inherited colour policy. Rust expands and proves closed outcomes. |
| `plan_uses_dialogs` | `cl_queries` | Plan scan owns decisions and site order. |
| `plan_uses_video` | `cl_plan_uses_video` | Plan scan owns decisions and site order. |
| `plan_uses_native_views` | `cl_plan_uses_native_views` | Plan scan owns decisions and site order. |
| `plan_uses_paragraphs` | `cl_plan_uses_paragraphs` | Plan scan owns decisions and site order. |
| `plan_uses_vectors` | `cl_plan_uses_vectors` | Plan scan owns decisions and site order. |
| `plan_uses_hrefs` | `cl_queries` | Plan scan owns decisions and site order. |
| `plan_uses_standalone_translate` | `cl_nodes` | Plan scan owns decisions and site order. |
| `plan_uses_android_transforms` | `cl_android_transforms` | K checks translations and whole turns. Core-plan Rust supplies planar angles. |
| `plan_uses_scroll_edge` | `cl_surface` and `cl_surface_word` | K evaluates active binding domains with the schema image. |
| `plan_uses_refresh` | `cl_refresh` | Plan scan owns decisions and site order. |
| `refresh_sites` | `cl_refresh` | Plan scan owns decisions and site order. |
| `plan_uses_foreground_blur` | `cl_blur` (partial) | K classifies parsed filters. Rust enumerates values and parses CSS. |
| `plan_uses_box_shadow` | `cl_decode_layers, cl_layers` | Paint scan owns decisions and binding order. |
| `plan_uses_gradient` | `cl_decode_layers, cl_layers` | Paint scan owns decisions and binding order. |
| `plan_uses_translate` | `cl_decode_layers, cl_layers` | Paint scan owns decisions and binding order. |
| `plan_uses_press_feedback` | `cl_press` | Paint scan owns decisions and binding order. |
| `press_feedback_bindings` | `cl_press` | Paint scan owns decisions and binding order. |
| `plan_uses_animations` | `cl_decode_layers, cl_layers` | Paint scan owns decisions and binding order. |
| `animation_bindings` | `cl_decode_layers, cl_layers` | Paint scan owns decisions and binding order. |
| `emit_native` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `emit_native_with_colours` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `emit_uikit` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `emit_uikit_development` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `emit_appkit` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `emit_appkit_development` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `emit_module_development` | `cl_target` | K selects all target options and delegates to the mixed `emit_for`. |
| `clipboard_writer` | `cl_queries` and `cl_value_grant` | K checks live arities and the grants of the supplied Value. |
| `app_clipboard_writer` | `cl_queries` and `cl_app_manifest` | K requests a read, parses bytes and formats errors. Rust supplies bytes or OS errors. |
| `tier2::promotions_skipping` | `cl_promotions_skipping` | K owns subtree exclusion and core plan produces promotions. |
| `plan_tier2_text_promotions` | `cl_plan_tier2_text_promotions` | K owns subtree exclusion and core plan produces promotions. |
| `plan_needs_tier2_text` | `cl_plan_needs_tier2_text` | K owns subtree exclusion and core plan produces promotions. |
| tier2 | tier2.lsrk | The root promotion queries also appear under tier2. |
| build_math_table, math_dimension, lower_dimension, resolve_math | `cl_dimension_store`, `cl_lower_dimension`, `cl_axis`, `cl_eval_font_ops` (partial) | K controls interning and leaf lowering. Rust holds the mutex, opaque trees, general evaluator and table builder. |
| parse_style | `cl_box_lower`, `cl_grid_placement`, `cl_returns`, `cl_padding_step`, `cl_easing` and paint helpers (partial) | Rust still resolves columns, themes, roles and kernel declarations. |
| tier2_carried_style, Tier2Promotion, format_tier2_promotion_diagnostic (also under tier2) | cp_tier2_carried_style, CpTier2Promotion, cp_format_tier2_promotion_diagnostic | Core plan reexports. |
| dialog_commands_required, needs_tier2_text, tier2_text_promotions | cp_dialog_commands_required, cp_needs_tier2_text, cp_tier2_text_promotions | Core plan reexports. |
| is_literal | plan_is_literal | Plan bytecode owns value policy. |
| CLI main (private) | `cl_step` and `cl_message` | K orders requests and writes diagnostics. Host provides I/O, plan decoding and calls requested library APIs. |


The common emitter also calls `cl_fetch_link` to produce resource
selectors. The layout and Tier 2 adapters convert returned bytes to
static Rust literals. Neither keeps an interning cache.

## Calling convention

The linked library is assembled in [join order](join.txt). The join
includes immutable vendor files and selects declarations listed in
[providers.py](oracle/providers.py). Core-plan and core-eval keep their
own type declarations. Core-link introduces no competing schema.
All byte offsets, lengths and row indices fit u32. The host lends
initialized slices. K chooses the used prefix, order and refusal.
The caller discards all unpublished output on a trap.

* For `cl_step`, lend UTF-8 arguments without argv[0], cumulative ends
  including an initial zero, six zeroed state words and two answer
  bytes per argument. Fulfill exactly one request and return 0 for
  success or false, 1 for true or 2 for failure. Request 9 terminates.
  The other requests are documented in [cli.lsrk](cli.lsrk).
* `cl_app_manifest` takes a query bitmask, path and completion. Pass 0
  to start, then 1 with bytes, 2 for missing or 3 with error text.
  The low return word selects false, true, read, diagnostic or grow
  (0 through 4). The high word carries the diagnostic size.
* `cl_box_lower` takes six words (property, kind, two payloads,
  relative unit and relative bits), enum text and authored text. It
  writes two result words. Tag 40 requests the dimension interner.
  `cl_dimension_store` takes a zeroed three-word state, a five-word
  key, a five-word reply and an initially two-word zeroed store. Lend
  the store only under the mutex. Requests 1 through 6 acquire, compare
  an opaque tree, retain a tree, decode a result, release and resize
  to reply word 0. Zero completes with the one-based ID in state word 2.
  The first two store words count rows and opaque owners. K chooses
  each five-word slot and compares signed zero numerically.
* `cl_fetch_link` takes fetch, failure and page facts plus resource IDs.
  Lend an order slot per ID. K deduplicates by decimal spelling, writes
  the link and returns its byte length. Retry a short byte loan on
  UINT32_MAX. One less indicates a short order loan.
* `cl_padding_step` takes a style ID, code and three zeroed words.
  On 1, parse string state[1] and reply 1 for Math, 2 for Inset or 0
  otherwise. On 2, apply the pending declaration and reply 1 on success.
  Zero completes and 3 refuses. Never replay a completed callback.
* `cl_border_roles` accepts authored edits for one node. See the
  [shared records](border_types.lsrk) for the bit layout. `cl_easing`
  accepts four raw binary64 words for cubic easing, writes four binary32
  words on success and returns the variant or UINT32_MAX.
* `cl_grid_step` takes IDs, a terminal flag, four zeroed state words,
  an order slot per ID, offsets and words. On action 1, parse the raw
  value at state[0]. Supply the success flag and canonical bytes on
  the next call. On 6, grow to state[3] words and repeat that completion.
  Actions 0, 2, 3 and 4 select pass-through, normal or terminal install
  and refusal. Indices refer to the original loan after replacement.
  The controller uses `cl_grid_configure` and `cl_template_append`.
  `cl_template_append` takes canonical CSS and its requested index.
  Lend an initially empty word buffer and one more zeroed offset than
  template IDs. K appends five words per track and publishes the next
  end only on success (0). Grow to the returned capacity and retry on
  a short loan. UINT32_MAX refuses the template. Only the prefix through
  the last published offset is valid. The typed map is built from the
  selected slices for driver installation.
* For each Tier 2 entry, lend three site words per binding occurrence.
  Sum the node range lengths, including repeats of a shared range.
  A short result loan returns UINT32_MAX. The adapter provisions the
  full upper bound before the call. K chooses all sites and exclusions.
* For `cl_body_links`, lend offset and length pairs, the raw code pool,
  an order slot per pair and two step words per byte of the longest
  body. Status 2 means grow the output and retry before publication.
  Status 1 returns the reference error bytes. The successful output is
  the product prefix through its opcodes field.
* For `cl_queries`, lend the core-plan bytecode [tables](vendor/engine/core-plan/bytecode/oracle/adapter/tables.rs),
  string bytes and code. Scratch needs one u32 per table word. Start
  with twice the sum of table words and code bytes plus eight u64 words
  for results. Grow the latter on 0xfffffffe. The value 0xffffffff
  refuses the descriptor. Other results are the flags in [queries.lsrk](queries.lsrk).
* The scalar mask and data-link inputs are documented by
  [product.rs](oracle/product.rs). Grid records match the five-word
  core-layout input. The projection of a MathOp uses its tag and four
  raw payloads to preserve bit patterns. The [projection](oracle/projection.rs)
  defines the other table loans.

## Check

Set LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR,
K_PIN or LASER_PIN, EXACT3_PIN and RUST_TREE. Use the pinned rustc,
Cargo offline dependencies, Python 3.9 or newer, Node and kmutate on PATH.
Use the compiler from Update 7 or later. The full gate checks its
`--version` output at both ends of the run and records the git and
source identifiers. Keep the shared base snapshots from this checkout. The gate compares
every vendored base file with the latest published snapshot. The
[audit responses](AUDIT-RESPONSE.md) links the regression cases.

Floating-point comparisons distinguish signed zeros. The font evaluator
narrows a NaN result to zero and blur refuses NaNs. There is no computed
NaN output in these comparisons. Authored raw bits in emitted MathOp
source are data and must match exactly, including NaN payloads.

| Command | Scope |
|---|---|
| `./check.sh` | Regenerate and compare all reference answers, run three-arm and Wasm tests, force a fault, attempt both full builds, run the mixed suites and CLI comparisons, and verify the mutation ledger. Writes evidence.json. |
| `./check.sh full` | Run the same checks and require the unmodified full builds to succeed. Exit 3 identifies the known fixture failure. |
| `./check.sh build` | Native and Wasm library builds without a Rust tree. |
| `./check.sh replay` | Replay frozen vectors and private misuse cases. |
| `./check.sh integration` | Rebuild the oracle and run the mixed workspace checks. |
| `./check.sh cross` | Compare stock and mixed APIs on 16 apps and eight collections, reject skipped calls and discarded replies, then check generated box, CLI and binding cases. Included in the default gate. |
| `./check.sh generated` | Compare generated manifests, opcodes, canonical tracks, commands, return paths and scroll edges. Included in the default gate. |
| `./check.sh bench` | Nine paired image scan timings plus five paired process RSS samples on macOS. |
| `./check.sh record` | Deliberately refresh the frozen vectors from the pinned reference. Run the full check afterward. |

The default exit status covers the claims in [coverage.csv](coverage.csv).
Both full builds must still be attempted. Only matching E0063 errors for
the missing Links.clipboard field in unchanged reference expressions
can leave the claimed scope green while blocking rung 3. The record then
sets `claimed_rungs_passed` to true and both `passed` and `rung3_passed`
to false. Unexpected failures stop the check. The independent targets
run without edits to tests or fixtures.

The [mutation index](mutation-index.json) records the compiler, commands,
counts and a digest of the result rows. Each input digest covers the
compiler pin, join order, shared and vendored K, vectors, generated
replay, private checks and scripts used by the two fault stages.
`python3 oracle/mutate.py FILE.lsrk` checks one file and refreshes a
stale result. With no arguments it checks every group. The gate checks
each retained row against its digest and the survivor register.
A fresh sweep tries up to 40 changes with two workers. The fast stage
runs that file's Wasm checks. Survivors must also pass the whole frozen
Wasm suite. The native generated comparisons run on the original
library. The gate separately seeds nine named regressions every time.
See [research](research.md) for the mixed boundary and measurements.

Scaffolding totals 8,248 physical lines, including 6,686 in the test
harness and check script, 332 in shared projections and 1,230 in
`oracle/adapter`. Unchanged vendor Rust helpers add 290 lines. These
counts exclude vectors, result tables, generated bindings and vendored
K. The 33 local implementations and one shared record file contain 1,978 K lines. The three
shared implementations add 254 K lines.
