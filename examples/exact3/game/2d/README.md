# exact-game-2d in Laser K

Experimental work against Exact3 fa6a2bcc. Keep shipping Rust. The table maps the intended API. The implemented boundary below
distinguishes the current K operations from remaining host calls. [Coverage](coverage.csv) identifies implemented portions.
Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and EXACT3_PIN set. Set K_PIN or LASER_PIN, and set RUST_TREE for Rust
comparisons. Use `./check.sh bench` for optimized paired sort samples.

## Interface and ownership

Each name in a row maps to the corresponding field or operation in the
specified K family. Builders take a value, change the named field and return
it. Discriminants follow declaration order unless a wire tag is specified.
Use raw u32 words for f32 transport, u32 indices, u64 byte totals, UTF-8
byte slices and checked output windows. A rejected operation returns its
code and leaves unpublished output private. An unexpected trap invalidates
the job and loses its exact charge.

| Rust surface including generated setters | K counterpart | Authority and lifetime |
|---|---|---|
| Order (Y, Key, default), Blend (Opaque, Alpha, Add, default) | g2_pack, g2_decode_order, g2_rekey_y, g2_band | Caller owns key bits and mode. Y rejects nonfinite input. |
| Region (Cell, Rect, Layer, Picture), Picture, Shown::shown for Picture and Rectangle | G2Region, asset picture handle, g2_shown | Shelf owns picture data. Looks copy frame and handle. |
| Sprite::cell, rect, of, frame, in_layer, region, size, tint, layer, order, blend, pivot, flip | G2Sprite, g2_sprite_* | Look owner retains the value through presentation. |
| Atlas::new, from_rgba, flat, size, cells, colour | G2Atlas, g2_atlas_* | Producer owns admitted RGBA storage. Queries borrow. |
| GLYPH_SIZE, FONT_ATLAS_SIZE, builtin_glyph, builtin_glyph_bitmap, glyph_bitmap | G2_GLYPH_*, G2_FONT_*, g2_builtin_glyph, g2_bitmap | Font owns immutable rows. Caller owns raster output. |
| Number::new, value, digits, zero_pad, decimals, percent, minutes_seconds, blend, size, colour, layer, order | G2Number, g2_number_*, g2_format | Look stores options. Numbers retire trailing payloads by right-relative column. |
| Outline (width, colour), ShapeKind (Circle, Ring, Arc, Box, Line, Capsule) | G2Outline, g2_geometry | Value inputs, copied geometry. |
| Shape::new, circle, ring, arc, rounded_box, line, capsule, outline, kind, fill, layer, order, blend | G2Shape, g2_shape_* | Shape owns one payload. Rim only references it. |
| TEXT_BYTES, GlyphSetId::BUILTIN, new, Alignment (Start, Center, End) | G2_TEXT_BYTES, G2_BUILTIN, G2SetId, G2Alignment | Look owns bounded bytes and set identity. |
| Glyph::new, character, cell, advance, offset | G2Glyph, g2_glyph | Glyph table owns row. |
| GlyphSet::new, id, image_size, rgba, line_height, baseline, replacement, glyphs, kerning | G2GlyphSet, g2_prepare | Text producer validates before publishing combined atlas and sorted tables. |
| Text::new, string, size, colour, layer, order, blend, alignment, line_gap, set, Debug | G2Text, g2_text_*, g2_layout | Text owns bytes. Producer tracks live parts per scope and owner. Debug formatting stays host-side. |
| PixelArt::new, integer_scale, snapping, parallax, attach | G2PixelArt, g2_pixel_* | Producer owns factors. Renderer owns attached view settings. |
| list, hud_list | g2_list, g2_hud_list | Core owns component registry. |
| HudAnchor (TopLeft through BottomRight)::place | g2_anchor | Caller owns view, insets, size, offset and returned point. |
| HudRect::new, position, size, color, layer, order, clip | G2HudRect, g2_hud_rect | Overlay look owns value. |
| HudSprite::cell, rect, region, position, size, tint, flip, layer, order, clip | G2HudSprite, g2_hud_sprite | Overlay owns region, producer owns atlas. |
| HudText::new, text, position, size, color, alignment, layer, order, clip | G2HudText, g2_hud_text | Overlay owns string. |
| HudNumber::new, value, position, size, color, digits, zero_pad, decimals, minutes_seconds, percent, alignment, layer, order, clip | G2HudNumber, g2_hud_number | Overlay owns value. |
| Sprites::screen_hud, ScreenHud::atlas, Producer (register, forget_view, sync, draw, report) | G2ScreenHud, g2_hud_* | HUD tracks shared clips and slots. Render store releases ids on last use. |
| Sprites::KINDS, new, without_atlas, shapes, numbers, text, glyph_set, pixel_art, quad | g2_kind, G2Sprites, g2_sprites_* | One producer owns optional kinds until disposal. Keep them installed on refusal. |
| Sprites::sprite_part, register_for, register_cutout_for, Producer (until, forget_view, register, sync, draw, layer, report) | g2_sprite_part, g2_register, g2_sync, g2_draw, g2_report, g2_forget, g2_until, g2_layer | Producer owns cache and updates. Renderer lends changes and exclusive records, owns geometry, pipelines, ids and batches. |
| Sprites::layers, pictures, pictures_with, kept, kept_with, glyph_picture, particle_layers | g2_layers, g2_pictures_*, g2_kept_*, g2_glyph_picture, g2_particle_layers | Producer owns arrays and kept textures. Shelf owns readiness. |
| Sprites::sync_pictures, picture_work, seed_picture_scan | g2_pending_* | Waits belong to scope and payload. Cancel last wait on removal or resolution. |
| MAX_LAYERS, write, arrive, write_rows | G2_MAX_LAYERS, g2_write, g2_arrive, g2_write_rows | Arrival owns cursor. Renderer charges upload and publishes completed rows. |
| ParticleOptions (hz, slots, ring_entries, default), Sprites::particles, particles_with, particles_reported_with | G2ParticleOptions, g2_particles_*, g2_particle_report | Producer owns admitted generations, history, credits and deadlines by view. FX owns effect definitions. |
| DrawnKind (Sprite, Circle, Ring, Arc, Box, Line, Capsule, Glyph, TextGlyph), Reported2d (rect, depth, layer, order, blend, kind, colour), describe | G2DrawnKind, G2Reported, g2_describe | Report reader owns decoded copy. |
| ReportedText (rect, lines, characters, replaced), describe_text, text_layout_digest | G2ReportedText, g2_describe_text, g2_text_layout_digest | Caller owns summary and digest. |
| refusal::{Argument, Refusal} | core data arguments and g2_refusal | K returns ordered arguments. Rust delivers the panic. |
| Fault2d, LayerDepthSeed, Sprites::inject, seed_layer_depth, seed_number_metrics, seed_builtin_advance, seed_particle_sync, watch_glyph_cache, watch_glyph_storage, watch_glyph_payloads | g2_fault, g2_seed_*, g2_watch_* | Debug state belongs to producer. Observers borrow counters. |

## Implemented boundary

The crate is experimental and incomplete. The table above describes
the intended value API. The callable functions are the g2_ exports
in the files listed by [modules](modules). Each public entry accepts
fixed-width values, shared records and borrowed slices. Check the row notes before
assuming an entire Rust owner has moved.

| Family | K decides and writes | Still held outside K |
|---|---|---|
| Sort and encoding | Range boundaries, finite Y, raw key and rekey, blending refusal, UV, quad, every payload byte and the kind directory | Rust value projections and panic transport |
| Images | Tagged sprite edits, profile-aware byte count and refusal, grid admission, flat fill, cell and rectangle placement, layer sizes and coordinates, sample reads, wait and cancel policy, late placement rewrite, packed picture directory | Pixel windows, shelf, registration, wait identity and upload lifetimes |
| Text | Inline byte validation and copying, set validation order, packed atlas placement and blit, retained packed glyph and kerning rows, replacement, raster, formatting, kerning, layout, sorted set lookup, indexed parts, text edits and report digest | Rust const constructors, backing storage, custom set handles and renderer ids |
| HUD | Safe-area anchor, validation, key, layout and complete glyph payloads, shared clip keys, counts, held-slot edits, instance keys, pending views and compaction | Rust keeps opaque clip ids and invokes the renderer before releasing old clips |
| Sprite and shape | Shape edits and rim requests, sprite effects, batch selection, pose flags, geometry, ordering policy, registration choices, glyph reuse, payload edits and cache digest, parallax, camera bytes, alpha cutout, record description, bounds and projection sequence | Changes traversal, actual projection, record operations, storage and pass callbacks |
| Shader | One word of feature flags, callback order, exact WGSL emission, text, pixel, cutout, depth, layer and glyph picture patches, particle minification and assembly | Host supplies the output window, installs extensions and executes callbacks |
| Particles | Installation checks and grid, generation comparison, sticky prefix admission and both credits, generation bytes, latest deadline, dirty writes, display clock, arrival, history actions, generation lookup, frame style and rotated corners | Rust groups scope rows and executes requests, retains history, calls FX evaluation, synchronizes payloads and draws |
| Refusals | Delivery code, arity, arguments, seeded truncation, debug message and integer and binary32 decimal text | Rust supplies borrowed text and raises the error |
| Examples | Hash, lower-case hexadecimal line, frame and measurement requests, stationary arrival sequence, packet bytes, picture specification, catalogue and digest bytes, startup order, registration mode, waiting sequence, tint and result | Page memory, scene runners, console, live game objects and the row upload callback |

The clip table holds five words per key plus one spare row on acquire.
Keep renderer ids in lockstep with K's returned index. Publish the new
draws before returning the deferred old key for release. A pending
particle response either compacts a live row or fills one 48-byte slot
and requests one write. Its caller must preserve slot indices and
return the shelf reply before the next request. Neither path retains a
borrowed pointer. K returns statuses for expected invalid input. The
adapter maps them to the original Rust failure surface.

## Reproducing the evidence

Run at this directory with the compiler, checker and cache variables
described above. RUST_TREE names the Exact3 root containing game.
Use the pinned rustc toolchain, Node, Python 3.9 or later, and the
Bun version required by the reference workspace for full coverage.
Discovery checks BUN, PATH and the versioned home installation.
Without a suitable Bun, the registration case is listed as unrun and
Node runs the assertions with Cargo metadata. If a direct WgpuDevice
probe reports no adapter, [the device list](oracle/adapter/device.tsv)
identifies required skips and tests that can still run their CPU portion.
The result lists every omission. Other device failures stop the check.
The runner creates a fresh workspace beneath CARGO_TARGET_DIR and
prints the directory containing numbered command logs. It verifies
the Rust inventory and keeps all overlay changes in that directory.
The command leaves the checkout untouched. Its fresh evidence.json,
vectors.txt, visits.tsv, sites.tsv, captured.txt and mutations.tsv are in that
directory. The corresponding files here are snapshots of a verified run.

- `./check.sh build` builds and checks K on native and Wasm without
  reading Rust sources. It also compiles the generated Rust binding.
- `./check.sh quick` adds Rust fixture harvesting, direct three-arm
  tests, generated text, report and pixel comparisons, exact WGSL byte checks
  and execution of the Wasm tests. It also compares the actual Atlas
  bodies at rustc -O, default rustc and the checked game release setting.
  The last profile links the Cargo release library. See
  [the response](AUDIT-RESPONSE.md) for the flag and window limits.
- `./check.sh` also refuses seeded mutants, exercises both Cargo
  packages and the two ignored timing fixtures. It runs the original picture
  arrival example and the actual overlaid page on the native host with and
  without the waiting configuration. Each run also tests five other
  page paths, all HUD slots, and atlas pixel and panic cases. The
  waiting configuration also checks stationary particle arrivals against
  the original loop before handing the packet to the page. The
  checker replays sampled calls with the original encoder, rejects
  each individually bypassed binding and probes real atlas, encoding, sort and HUD
  wrappers with full and partial Rust fallbacks. The probe also substitutes
  a different answer after the native call. The live adapter must
  propagate the change. Shader checks alter one emitted byte in each of six configurations.
  Encoding checks change each UV coordinate,
  payload byte and packed bit in isolation and invert the alpha result.
  A compiler output check looks for unused results in the live
  library, delivery configuration, constant generator and page calls.
  The last step builds a separate negative control for every generated
  entry using [its original operation](oracle/stock-sites). It prepends
  a call and drops the unwrapped answer before Rust does its original work.
  The same analysis must reject exactly the discarded entry. These are
  compile-only controls with synthetic arguments. A build failure earns
  no credit. The live wrapper substitutions run separately. The runner checks the trace
  against coverage.csv and [mixed-suite witnesses](oracle/adapter/required.tsv).
  Only the full command writes [evidence](evidence.json). The negative runs intentionally return a
  failing test status. Every seed must make its own Pilot test return
  false, with the three-arm runner reporting failure. The additional
  offset control is separate. Changing the arithmetic to checked
  produces an overflow trap at exactly 2^64. All three arms must
  report it on the designated case. The unchanged program has to
  return the same slice error as Rust.
- `./oracle/sweep.sh` runs the independent kmutate sample on every
  module. Pass module stems to repeat selected samples. Its setup
  command `./check.sh pack` keeps each selected K source file intact
  and stores the rest of the joined source and tests in a Python driver.
  Each copy joins its own module back in before selecting the test
  closure. It runs each unchanged suite first, then uses the Lean Wasm
  build and Node to run every vector test that can call the selected
  module. The output tables include line numbers and seed outcomes.
  To recheck survivors after adding cases, run
  `python3 oracle/retry.py "$tables"/*.tsv` with the reported directory.
  It tests each matching token because kmutate omits the column.
  [Equivalent edits](mutation-survivors.tsv) have an argument for each
  exemption. A column is specified when the argument is local to just
  one comparison. Treat timeouts as unresolved outcomes.
- `./check.sh bench` writes paired.csv under the printed directory.
  See the [first pairs](oracle/order-first.csv) for a baseline.
- `python3 oracle/frames.py WORK` uses the full run's work directory
  to stage optimized shipping and mixed builds. It removes the observer
  from the measured binding, times warm CPU frames, checks output bytes
  and writes frames.csv to a separate scratch directory. RSS is the
  process peak in bytes including setup and encoding. The timed loops
  exclude encoding, device submission and setup.

For private methods the harness builds a scratch copy of the original
modules and adds probes. See [research](research.md) for the cases
using projections or allocator doubles. The adapter replaces bodies
only in a separate scratch tree. It checks test bytes against the
reference. Each row of oracle/visits.tsv contains package, file, case
and a comma-separated list of observed bindings. A dash means no binding
was observed. The visit table identifies test-thread entry into a K
binding after the actual native call. The [call counts](oracle/sites.tsv) distinguish the Rust
wrapper and K entry for every observed test thread. The checker also
compares the test inventory, original per-case entry requirements and
the counts in every fully executed case. The scratch page harness
imports the three overlaid page sources directly and checks their
individual traces. The console runs as its own Cargo example.
See [the response](AUDIT-RESPONSE.md) for limits of that coverage.

K owns the zero rule in g2_projection, g2_layout and g2_anchor.
No host probe or mode argument is needed. When opposite zeros tie,
K selects negative zero for a minimum and positive zero for a maximum.
The harness counts sign differences separately and requires zero
differences in every profile. It also probes all four pairs through
the actual projection binding against optimized Rust on this host.
A different target sign fails this check. The full run compares
the pinned projection loop and all nine anchors against the K library
at Rust optimization levels 0, 1, 2, 3, s and z.

## Scaffolding

There are 3,017 lines of local implementation K across 21 modules.
The oracle, replay checks and drivers take 6,239 lines, check.sh 21
and the adapter 4,243, including Rust, Python and the binding trace.
Vectors, mutation data, generated bindings and unchanged vendor code
are excluded from those counts. No harness or adapter line is counted
as ported behavior.

Arithmetic NaN results compare by class. Other arithmetic
results compare bit for bit,
including signed zero. Encoded words and payload bytes always
compare exactly, including NaN payloads. The build reads K_PIN or LASER_PIN
and EXACT3_PIN from the environment and records rustc --version.
The full run also records the compiler and Lean checker digests.
On Darwin it records the version of ld64.lld found on PATH when
available. If the native link fails with an unknown arm64e.x1-macos
architecture in libSystem.tbd, check the linker against the installed
SDK. The verified environment has LLD 22.1.8 on PATH. A failed
link stops the run before any native parity credit.
If either differs at the end, the run fails before writing evidence.
The test driver requests a 1 MiB Wasm stack. Its last run combines both vector sets
without optimization to check the large local arrays.


## Ownership probes and audit data

Use `python3 repro/check.py` with the same environment to reproduce the
private renderer fields and const-call limitations in [BLOCKERS.md](BLOCKERS.md).
Pass the work directory printed by the full run to
`python3 repro/held.py WORK` to count retained source lines.

The [source completion sweep](oracle/completion-sweep.tsv) covers
hud, text, lib, layers, particles, sync, pictures, particle_report, late
and examples. [The manifest](oracle/completion-manifest.json) identifies
the exact revision for each invocation of `./oracle/sweep.sh STEM`.
Each SHA-256 vendor digest covers sorted lines of the form
`digest  vendor/path` with a final newline. The trial hash includes
the packed sibling code, checks and vectors. The key hashes the sorted
Python JSON object before the key is added. [Six retries](oracle/completion-recheck.tsv)
identify the tests that rejected previously surviving edits.

The earlier `./oracle/sweep.sh examples atlas` produced the targeted
[round four sample](oracle/round4-sweep.tsv). The preceding
[round three table](oracle/round3-sweep.tsv) recorded samples for
atlas, examples, text, sort, encode, kinds and font. For the remaining six
modules use the [previous table](oracle/round2-sweep.tsv) at the
pins in [the report](REPORT.md). Run
`python3 oracle/retry.py oracle/round3-sweep.tsv` to repeat all
non-equivalent positions in that table. The earlier
[atlas sample](oracle/round3-atlas.tsv) predates the extracted
g2_flat_window guard. Its strict comparison moved from line 38 to
line 163. [The recheck](oracle/round3-recheck.tsv) records all five
positions including that one. All five are also permanent seeds.
Historical samples refer to the source at the time of the run.
