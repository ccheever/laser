# Core plan styles

The tables below are the interface plan. The implementation notes after
the tables and coverage.csv distinguish the shipped pieces of this trial
from requests still open with other owners. All names below refer to the joined K graph. The lead owns
the definitions in types.lsrk and shared/. Session owns publication and
retirement. A plan, its UTF-8 pool and provider dispatch table stay borrowed
until the last mounted reader retires. An inactive link never grants a call.

| Rust in computed.rs | K interface | State owner |
|---|---|---|
| Declaration (Set, Clear, EmptyShadow, Palette, Shadows, Gradient, EmptyAnim, KeyframeAnims, Paint, PlaceholderColour, Invalid) | CpDeclaration | Styles keeps payload indices, paint owns paint data |
| Bind, StyleLink, BlockGuard, TypographyLink | CpStyleUnit.bind, parse, block, typography | Product link table |
| StyleUnit and its borders, block, display_scope, grid, offsets, math, font_math, typography, insets, named, metric, baked, paint, parse, bind | CpStyleUnit with like-named fields | Product link table |
| GridLink and guard_in_scope, configure, columns | CpGridLink with like-named fields | Grid provider |
| SCALAR_STYLES | CP_SCALAR_STYLES | Immutable link selection |
| BoundStyle, BoundStyle::publish | CpBoundStyle, cp_bound_style_publish | Mounted styles retain choices. Turn commits writes |
| bind_style, bind_selected_style, bind_guarded_style | cp_bind_style, cp_bind_selected_style, cp_bind_guarded_style | Styles allocates alternatives and cancels on failure |
| guard_calls, open_style_supported | cp_guard_calls, cp_open_style_supported | Inspection borrows binding facts |
| bind_scalar_style, bind_painted_style | cp_bind_scalar_style, cp_bind_painted_style | Styles owns dynamic bindings and tracked scalar keys |
| math_px, parse_scalar_open | cp_math_px, cp_parse_scalar_open | Styles scratch and caller result |
| bind_border, bind_guarded_border | cp_bind_border, cp_bind_guarded_border | Mounted styles |
| forms, guarded_forms, display_forms | cp_forms, cp_guarded_forms, cp_display_forms | Styles owns ordered temporary choices |
| solvers, flex_columns, literal_value | cp_solvers, cp_flex_columns, cp_literal_value | Inspection borrows display, list and bytecode facts |

| Other Rust items | K interface | State owner |
|---|---|---|
| theme::colour, family, fixed_scalar, fixed_literal, any_token | cp_colour, cp_family, cp_fixed_scalar, cp_fixed_literal, cp_any_token | Borrow original value spans from plan |
| themed, themed_full, rows, rows_full, FULL_THEME | cp_themed, cp_themed_full, cp_rows, cp_rows_full, CP_FULL_THEME | Styles chooses substitution. Rows owns tree and lends field slots |
| field::publish, valid_level, repeated | cp_field_publish, cp_field_valid_level, cp_field_repeated | Styles issues requests. Core turn owns fields. Session owns journal |
| Session::relink_columns | cp_session_relink_columns | Mounted state holds column link handle |
| root_font::readers, Size, RootFont, WithFont, RootFont::new, stage | cp_styles_readers, CpStylesSize, CpStylesFont, session state, cp_styles_font_new, cp_styles_stage | Styles owns root slots and pending size until session commit |
| Session::root_font_preference, MountedState::parts_mut, effective, resized | cp_session_root_font_preference, cp_styles_parts, cp_styles_effective, cp_styles_resized | Mounted font and last accepted host |
| splits::OwnerBlock, SavedPane, PaneStyleState, apply_column_styles | Core OwnerBlock loan, CpStylesPane, saved and modal tables, cp_styles_apply_columns | Styles stages pane preimages and bounds. Session installs after core accepts |
| Session::has_content_owner, update_owner, local_safe_area, port_observation | cp_session_has_content_owner, cp_session_update_owner, cp_session_local_safe_area, cp_session_port_observation | Styles owns saved panes. Layout lends ancestor rectangles |
| translate::linked_literal, linked_declaration, names_text_style | cp_linked_literal, cp_linked_declaration, cp_names_text_style | Inspection borrows plan and resolved declarations |
| mount_order, schedule, scene, with_support | cp_mount_order, cp_styles_schedule, cp_styles_scene, cp_styles_with_support | Styles owns traversal, rule staging and wire buffer until success |

## Implemented interfaces and ownership

All seven rows are partial. The standalone source has 915 lines of local
production K, excluding copies and projections under vendor. The oracle,
test generator, check driver and K-only checks have 1,070 lines. The
adapter and direct ABI probes have 635 lines, including the scalar wrapper for the lead's bound
request. Neither count includes data tables, generated FFI or test vectors.
There are no assigned test-file claims.

* **Theme.** The token functions read eight u32 words per row. Three
  start/end pairs address name, value and role in one borrowed UTF-8
  buffer. Kind and slice count follow. A successful u64 span holds the
  start in the low word and the exclusive end in the high word. A miss
  returns 0xffffffff. The first matching row wins. Stack ends index a
  flattened member vector. Values 0 through 7 denote generics, and 8 plus
  the family index denotes a named face. K resolves quoted members,
  composite matches and fallback order. cp_rows writes a pair for every
  projected field. Zero keeps the original value, one selects a span,
  and two selects a stack. Rust still enumerates the recursive keyed
  nodes, supplies plan and bytecode facts, and holds ThemeLink.
* **Computed.** K checks the supported property domain and CSS numbers,
  parses translation axes, chooses environment errors, orders and
  deduplicates projected forms and selects solver requirements. K uses
  shared/bound for the request, answer and publication checks. The
  standalone bridge uses the expression offset within one provider loan.
  The session's own binding id must accompany a cross-site publication.
  cp_bind_selected_style models the provider reply. The original
  alternatives collector, dynamic parser, stored declarations,
  BorderBinding, layout lookups and turn writes still require product
  providers. The Rust display walker feeds the solver decisions.
* **Field.** K selects all operand, unset, repeated-field and column
  operations. K formats numeric value text and journal diagnostics and
  chooses native dialog effects. The adapter converts enum tags, lends
  buffers and invokes the requested provider. The journal, declaration
  and names table are borrowed from the Rust turn. Native-only paths
  have K checks but no native-product integration claim.
* **Columns.** cp_session_relink_columns writes one mounted dispatch
  identity and refuses an absent mount, sentinel id or short slot. The
  test bridge uses a single-entry loan for the replacement. The static
  callback and its allocation remain Rust-owned.
* **Root font.** The batch input contains name span, argument count,
  value kind, numeric bits and text span. K selects roots, evaluates
  preferences, decides command retention and stages the last valid size.
  Decision zero journals a refusal, one consumes and two forwards.
  Size tags are host, fixed and share. A pending record is valid only
  after acceptance. Rust owns the mounted state, command and journal
  vectors, slot handles and the core turn. Session must commit a host
  resize only after the layout succeeds.
* **Splits.** K computes detent membership, scaled widths, owner geometry,
  overlap, reach and restoration of eight pane property loans. Zero
  denotes no operand. cp_styles_pane_apply returns the write mask and
  updates a candidate, including recaptured reactive writes. The caller
  discards a refused candidate. Rust still walks routes and layout
  ancestors, projects operand equality, owns saved and modal maps and
  drives placeholder activation and core publication.
* **Translation.** K checks href, classifies projected link and support
  outcomes, orders static mounts around a region interval, interns text
  and emits LAY1 or LAY2 records with checked parent indices. The scene
  result has the initialized length in the high word on success. Codes
  10, 11 and 13 indicate bounds, capacity and invalid plan. Never publish
  scratch bytes on any failure. Rust supplies ordered declaration facts,
  property resolution, node kinds, text and encoded StyleIr. The
  original expression decoder, rule selection and provider effects
  remain in that graph.

## Running the checks

Use the environment from the brief and set RUST_TREE to the disposable
pinned checkout, CARGO_TARGET_DIR and LASER_CACHE_DIR to writable build
directories. The default `./check.sh` runs the comparison and integration
arms. It writes evidence.json. An unmodified stock failure is recorded,
and the comparison requires matching named cases, outcomes and census
bytes. Only a fully green run can set integration_ok. A nonzero exit,
a missing baseline, an unrelated failure or a changed census fails parity
except for the paired stock census failure.

| Command | Scope |
|---|---|
| `./check.sh build` | Standalone production native library and Lean, no Rust sources |
| `./check.sh replay` | Committed data with optimized, sanitizer and Pilot tests |
| `./check.sh harvest` | Explicitly refresh oracle/vectors.tsv from the pin |
| `./check.sh generated` | Optimized generated comparisons |
| `./check.sh differential` | Rebuild, compare, check wasm32 and seed faults |
| `./check.sh probes` | Direct binding controls for calls outside passing Cargo tests |
| `./check.sh integration` | Stock and isolated adapted Cargo tests, census, trace and bypass controls |
| `./check.sh bench` | Alternating fixed colour lookups, one warm-up pair, nine measured pairs |

The default check combines the integration, direct ABI and differential outputs.
The differential, probes and integration subcommands also work independently. integration.json records
the specific adapter run. probes.json records separate ABI checks. integration-initial.json preserves the first,
narrower overlay. Failures and uncovered ABI calls stay in the reports.
The stock arm uses the original checkout, the adapted arm a scratch copy
and its own Cargo build directory. Do not set a shared build directory
for both arms. K files in join.txt rely on the lead's providers, listed
in NOTES.md. The standalone check uses local copies, without shared
record imports at the Rust boundary.
