# Session glyphs

| Rust API | K contract | Owner |
|---|---|---|
| decode::EXSL_MAGIC, EXOG_MAGIC, MAX_GLYPH_DIM, MAX_LINE_GLYPHS, GLYPH_FLAG_COLOR | got_ packet constants | K |
| DecodedShapedGlyph (face_index, gid, flags, x, y, advance), DecodedShapedLine (ascent, descent, leading, total_advance, glyphs) | four metric words followed by glyph rows | K publishes validated words, caller owns returned values |
| decode_shaped_line, encode_shaped_line, decode_rasterized_glyph, encode_rasterized_glyph | got_decode_line, got_encode_line, got_decode_bitmap, got_encode_bitmap | K owns packet layout and validation |
| fallback::FALLBACK_ALPHA_FACE, FALLBACK_COLOR_FACE, COLOR_BADGE_BASE, BADGE_BOLT, BADGE_FIRE, BADGE_SHIELD, BADGE_STAR | got_ face and badge constants | K |
| fallback::shape_line, rasterize | got_shape, got_raster | K owns UTF-8 traversal, runs, metrics, ROM and pixels |
| OsGlyphEngine::default, new, new_fallback, set_host_bridge, set_android_bridge, backend_name | got_reset and backend tags | Session owns the host handle, K selects requests |
| MAX_MEMO_GLYPHS, cache_len, rasterize_calls, GlyphRasterizer::rasterize | got_lookup, got_store | K owns positive and negative entries, eviction and charges |
| shape_line, shape_banner_doc | got_shape, got_banner | K owns routing, layout and byte ranges, host performs synchronous bridge calls |
| apple_face_count, apple_face_name, AppleCoreText::new, face_count, face_name, shape_line, rasterize | Apple platform interface retained | CoreText and CoreGraphics host |
| wasm_ffi::WebOsTextBridge::default, new, OsTextBridge::shape_line, rasterize_glyph | got_packet | K owns retry and packet limits, host lends exclusive scratch and calls browser imports |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.
