# Contract lowering of assets

This group follows [the shared interface](../PLAN.md). The table fixes names and
ownership for the port. [Coverage](coverage.csv) records the delivered subset.
Run `./check.sh` with the environment in [PORTING](../../../PORTING.md) and
`RUST_TREE` set to the Exact3 checkout. Run `./check.sh bench` for repeated
optimized sfnt reads on identical in-memory faces, comparing the bit patterns
and reporting elapsed times per batch and process peak resident memory.

| Rust | K | Owner |
|---|---|---|
| font_axes::Axes { wght, wdth }, read | ClAxes, cl_font_axes_read | K scans the directory and publishes optional f32 pairs as bits into caller storage |
| sounds::Wav { frames, rate, channels }, parse, Lowerer::declare_sounds | ClWav, cl_assets_declarations, cl_assets_sound_key, cl_sounds_parse, cl_assets_sound_step, cl_assets_add_sound | Job owns source set, bytes, digest and plan rows. K stops at the first refusal |
| fonts::Lowerer::declare_fonts | cl_assets_declarations, cl_assets_sfnt_range, cl_declare_fonts, cl_assets_add_family | Job owns generic and declared stacks, automatic file observations and merged faces |
| fonts::font_use, font_uses, Lowerer::font_use | cl_assets_font_walk, cl_assets_measure, cl_font_use, cl_font_uses | Borrowed token and family tables, caller owns resulting uses |
| Lowerer::family_stacks, literal_arms, literal_family_arms, replace_family | cl_family_stacks, cl_literal_arms, cl_literal_family_arms, cl_replace_family, cl_assets_plan_member | Job owns expression copies, member rows and stack cache |
| Lowerer::declare_color_profiles | cl_assets_syntax_attrs, cl_declare_color_profiles, cl_assets_add_profile | K resolves descriptors, job publishes scope, plan rows and ordered errors |
| images::hint, check_tag, check_value | cl_assets_image_page, cl_images_hint, cl_images_check_tag, cl_images_check_value | Read-only hint schema, caller owns input expressions and first diagnostic |
| bundled::check, image_svg_paths | cl_assets_sources, cl_bundled_check, cl_image_svg_paths | Job owns inlined node traversal, observed paths and separate errors and warnings |
| icon_svg::Svg { view_box, path, even_odd, not_template, fix }, read | ClSvg, cl_icon_svg_read, cl_assets_text_page | K owns inherited paint stack, path collection and distinct ordered reasons and fixes |
| icons::confined::read and icons::read_confined, Unread { Missing, Leaves, Failed } | cl_icons_read_confined, ClUnread | Job owns pending request, checked descriptor and accumulated bytes until success or cleanup. Host executes requested operations |
| icons::Home { root, package }, written_in, Home::of, svg, leaves, read | ClHome, cl_icons_written_in, cl_icons_home_of, cl_icons_home_svg, cl_icons_home_leaves, cl_icons_home_read | Home borrows package and app IDs. `cl_assets_home_action` selects ordinary or confined reads. Job owns observed paths even on refusal |
| icons::Resolved { name, sf, view_box, path, svg }, form, TEMPLATE | ClResolved, cl_icons_form, CL_ICONS_TEMPLATE | Job owns resolved names, K serializes the host form |
| icons::Target { name, from }, described, targets, shipped_targets, draws, shipped, non_apple_targets, without | ClTarget, cl_icons_described, cl_icons_targets, cl_icons_shipped_targets, cl_icons_draws, cl_icons_shipped, cl_icons_non_apple_targets, cl_icons_without | Job owns sorted unique target names and ordered origins |
| icons::declare, clear, mark_refused, is_refused, named, role_or_accessory, used, computed, kept | cl_icons_declare, cl_icons_clear, cl_icons_mark_refused, cl_icons_is_refused, cl_icons_named, cl_icons_role_or_accessory, cl_icons_used, cl_icons_computed, cl_icons_kept | Lowering context owns resolved, refused and retained sets and computed flag |

The caller supplies disjoint storage and releases scratch on every return.
Only a reported prefix is public. Capacity failures discard provisional writes.
No pointer crosses a suspension. Test-only Rust observers stay with their tests.

## Running the checks

The pin variables are `EXACT3_PIN` and `K_PIN`. Supply `LASER`,
`LASER_LEAN_CHECK`, `LASER_CACHE_DIR`, `CARGO_TARGET_DIR`, `RUST_TREE`
and `RUSTUP_TOOLCHAIN=1.100.1`. Use a separate target per checkout.
The standalone join reads the shared files beside this group.
`./check.sh k-only` verifies and builds the production K with no Rust tree.

* `./check.sh` rebuilds the Rust probes offline, compares the complete TSV,
  verifies the joined K, builds an optimized archive, runs all three
  native arms and Node Wasm, refuses seeded faults and runs the two
  Cargo suites in a scratch workspace. The generated wrappers record
  successful returns for the adapter calls required by `oracle/required.json`.
  An injected early return must fail each observing executable.
  Thirty-one more probes corrupt successful results and check downstream
  assertions or plan bytes. A public API driver
  compares plan bytes, diagnostics and target decisions on stock and adapted
  builds. A separate test binary compares private observations. The
  seeded [generator](oracle/generated.rs) exercises one million cases per
  reported category against the release archive, plus every Unicode scalar.
  Logs and fresh `evidence.json` go to `$CARGO_TARGET_DIR/lower-assets`.
  The [reviewed snapshot](evidence.json) stays unchanged. When the lead
  stages a separate directory without evidence, the check creates it there.
* `./check.sh replay` tests the committed vectors without harvesting.
  `./check.sh harvest` writes fresh `vectors.tsv` in the same scratch area.
  To update either snapshot, compare the output before copying it back.
* `./check.sh mutate` is the separate sampled `kmutate` sweep. It defaults to
  six seed-2 trials per implementation file. `ASSET_SEED` sets the seed and `ASSET_MUTATIONS` changes the
  sample size. `ASSET_JOBS` defaults to one. The copy contains the whole
  changed file, all replays that call it and their transitive dependencies.
  Each unchanged copy must pass. Timeouts and unexplained survivors fail. The default
  check uses the reproducible edits in [faults.py](oracle/faults.py).
* On a 64-bit Unix host with `cc`, run `python3 -B oracle/wide.py`
  after `./check.sh k-only` with the same target and `RUST_TREE`.
  It maps zero-filled pages, touches only the headers and compares
  the real Rust and K adapters on six wide fonts and six wide WAVs.
  It also compares nine multi-block SHA-256 results with `hashlib`.
* `./check.sh bench` emits alternating pairs of elapsed nanoseconds and
  process memory from the platform time utility. The columns always read
  Rust then K. The separate [index workload](oracle/index_bench.rs)
  measures K with prepared buffers at four declaration counts. To rerun it
  from this directory after `./check.sh k-only`, use the same target.

```sh
work="$CARGO_TARGET_DIR/lower-assets"
cp oracle/index_bench.rs "$work/"
(cd "$work" && rustc --edition=2024 -O index_bench.rs -Lnative=. -lstatic=assets && ./index_bench)
```

## Boundary and lifetime

The frozen records above describe logical results. Scalar and slice calls
use caller-owned, disjoint scratch. A count selects the published prefix.
Text enters as validated UTF-8, with exclusive byte ends for lists.
OS paths are opaque Unix bytes in the host bridge. `CL_NONE` is the absent
index or an invalid or short projection. Never publish speculative bytes
after a failed call. A trap discards the job with unknown charge.

* `cl_assets_open` imports the shared syntax document, publishes its
  file and indexes occurrences. `cl_assets_declarations` returns names
  and source handles for fonts, sounds and profiles. `cl_assets_syntax_attrs`
  returns ordered attributes, including duplicates, and their sites.
* `cl_assets_sources` walks the inlined component through the syntax
  visitor, folds constant templates and returns source ranges and
  spans. `cl_assets_visit` checks seven-word source
  observations, filters repeated locations and requests eligible SVG reads.
  The host lends inlined syntax and filesystem bytes.
  K selects image visits in windows of 128 seven-word rows and
  retains first occurrences in the catalog. K validates file text on
  scalar boundaries and gives malformed UTF-8 diagnostics at u64 offsets.
  The bundled SVG provider runs from the same K archive.
* `cl_assets_read_open` and `cl_assets_read_complete` adapt the shared
  read owner for app, package, font, sound and bundled reads. Each read
  gets a unique generation. A page stays private until K has observed EOF,
  closed the descriptor and accepted the complete ledger. Echo the requested
  handle, serial and offsets unchanged. Direct confinement probes use
  the underlying protocol.
* `cl_icons_read_confined` consumes one generation and serial at a time.
  The host executes the operation returned by `cl_assets_request` and
  retains the descriptor until K requests its release. The K job owns
  the accepted byte count, device/inode match, cancellation and first
  failure. `cl_assets_manifest` selects an admitted value or successive
  paths. K consumes JSON bytes and returns sorted triples of start, end and
  origin mask. For an admitted value the host lends keys and type
  tags down to the third key level. K quotes the keys. A deep value below
  those keys cannot exhaust the disk parser's depth allowance.
  `cl_assets_symbol_role` indexes the schema's static strings.
* `cl_assets_icon_commit` publishes the refusal and export ordinals only
  after validating the whole batch. The context owns paths from unsuccessful
  reads as well as successful ones. `cl_icons_kept` uses the shared catalog
  to match interned names and returns ordinals in declaration order.
  Pass a zeroed export mask for queries. Only declaration publication
  accepts actual export bits.
  `cl_icon_svg_read` first uses six local work arrays. Status 2 asks the
  host to lend larger arrays and returns their element count in `meta[0]`. Design supplies source roots, spans,
  Apple role and export callbacks. The job drops its tables at clear or exit.
* The standalone join resolves Plan imports in `sources.txt` and
  `builder.txt` from the published records, rows, tables and builder.
  The host calls `cl_assets_plan_family`, `cl_assets_plan_stack`,
  `cl_assets_plan_sound` and `cl_assets_plan_profile`. Each admits
  one transaction and reads back the typed result. Rust attaches those
  rows to its enclosing builder and translates local family IDs.
  The live K functions accept the job's own arenas. See [the lead
  notes](NOTES.md) for the additional imports the aggregate needs.
* `cl_assets_font_step` drives canonicalization, probe, read and metadata.
  `cl_declare_fonts` merges nine-word face rows in place. The cache uses
  NUL-prefixed list keys. `cl_assets_stack_step` asks for each member or
  publishes a cached, single or composite stack. The host projects syntax
  and applies K's edit instructions to borrowed expressions.
  `cl_assets_font_walk` resolves let bindings for each use. K selects
  the measure, tuple slots, stack and packed faces from the shared
  stores. Rust supplies scale expansion and each cache snapshot.
  The plan builder owns returned family and stack IDs.
* `cl_assets_sound_step` requests root and file resolution and the read,
  skips duplicates, then returns a diagnostic or WAV fields and SHA-256.
  K indexes one-based sound ordinals across syntax loans and checks
  full spellings on collisions. The visit table uses open addressing. See [assembly notes](NOTES.md) for slot and window lifetimes.
  WAV status 10 requests another loan at the u64 offset in `state[0]`.
  A declaration uses 15 words, including SHA-256 state. After parsing,
  K rewinds and hashes full blocks with final padding at the logical end.
* Profile output gives one-based source and intent ordinals across
  128-attribute pages. Error ordinals are local to the current page.
  K selects template fragments. Caller text is inserted after splitting
  the template so embedded NULs remain intact. Image validation uses
  128-name pages and bounded expression prefixes. K selects pending
  children by their syntax handles. The first cursor
  word counts pending children and the second counts visits.
  The surrounding lowering job appends plan rows and holds the kernel's
  declaration scope. Image hints retain the test observer for work counts.

The Rust scaffolding adapts existing job, builder, filesystem and AST
interfaces. `oracle/adapter` has 2,235 Rust lines. Harness sources directly
in `oracle` have 4,831 lines excluding vectors, measurements and logs.
The SVG provider contributes another 779 bridge lines and 28 staging
lines under `vendor/svg/oracle`. Generated bindings live only in scratch.
None of these lines count toward coverage.


The [audit response](AUDIT-RESPONSE.md) distinguishes the integrated
rung from source ownership. The other projections still use u32 extents.
A conversion or an expanded scratch allocation can fail before the stock
64-bit implementation would run out of index space.
