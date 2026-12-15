# exact-game-2d in Laser K

Experimental work against Exact3 fa6a2bcc. Keep shipping Rust. The interface
below is a plan. [Coverage](coverage.csv) identifies implemented portions.
Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR
and RUST_TREE set. Use `./check.sh bench` for optimized paired samples.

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
