# Session glyphs

| Rust API | K contract | Owner |
|---|---|---|
| decode::EXSL_MAGIC, EXOG_MAGIC, MAX_GLYPH_DIM, MAX_LINE_GLYPHS, GLYPH_FLAG_COLOR | EXSL and EXOG literals, GOT_MAX_GLYPH_DIM, GOT_MAX_LINE_GLYPHS, GOT_GLYPH_FLAG_COLOR | K |
| DecodedShapedGlyph (face_index, gid, flags, x, y, advance), DecodedShapedLine (ascent, descent, leading, total_advance, glyphs) | four metric words followed by glyph rows | K publishes validated words, caller owns returned values |
| decode_shaped_line, encode_shaped_line, decode_rasterized_glyph, encode_rasterized_glyph | got_decode_line, got_encode_line, got_decode_bitmap, got_encode_bitmap | K owns packet layout and validation |
| fallback::FALLBACK_ALPHA_FACE, FALLBACK_COLOR_FACE, COLOR_BADGE_BASE, BADGE_BOLT, BADGE_FIRE, BADGE_SHIELD, BADGE_STAR | GOT_ALPHA, GOT_COLOR, GOT_BADGE, GOT_BOLT, GOT_FIRE, GOT_SHIELD, GOT_STAR | K |
| fallback::shape_line, rasterize | got_shape, got_raster | K owns UTF-8 traversal, runs, metrics, ROM and pixels |
| OsGlyphEngine::default, new, new_fallback, set_host_bridge, set_android_bridge, backend_name | got_reset and backend tags | Session owns the host handle, K selects requests |
| MAX_MEMO_GLYPHS, cache_len, rasterize_calls, GlyphRasterizer::rasterize | got_lookup, got_store | K owns positive and negative entries, eviction and charges |
| shape_line, shape_banner_doc | got_shape_request, got_shape, got_banner | K owns routing, layout and byte ranges, host performs synchronous bridge calls |
| apple_face_count, apple_face_name, AppleCoreText::new, face_count, face_name, shape_line, rasterize | Apple platform interface retained | CoreText and CoreGraphics host |
| wasm_ffi::WebOsTextBridge::default, new, OsTextBridge::shape_line, rasterize_glyph | got_scratch, got_packet | K owns retry and packet limits, host lends exclusive scratch and calls browser imports |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned lane environment. RUST_TREE names the Exact3 root and defaults to the lane's rust directory. The checker uses Cargo offline with its lockfile and creates a fresh overlay beside CARGO_TARGET_DIR. It requires Python 3, Clang, llvm-ar, Node, GNU time and the pinned Rust toolchain. The K library is the concatenation in modules order. It builds independently of the Rust checkout. The checker records native and Wasm Lean site counts, regenerates oracle/vectors.txt from stock Rust, runs the three native arms, runs Wasm under Node, rejects the mutations, then runs the original Rust suites in the overlay. A failing suite returns nonzero after writing evidence.json. Run the benchmark separately.

Excluded scaffolding comprises 532 Rust adapter lines, 397 Rust harness and benchmark lines, 189 K replay lines and 177 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Host boundary

The engine has a four-word header, 512 five-word cache entries and a growable packet store. Backend tags 1, 2 and 4 select fallback, host bridge and Apple. The caller retains the backend name and handle. A raster lookup returns a backend request, an invalid-size result or a cached span. A positive storage requirement from got_store requests growth and resubmission of the same packet. The host must never repeat the backend call on growth. A reset discards the live prefix and resets counters.

A synchronous browser operation lends two private words to got_packet. The host tries the session mutex once and reports availability to got_scratch. The returned size selects shared or separate storage. Packet operation 1 requests a host call with the given capacity, 2 publishes the returned prefix, and 0 discards it. No mutable loan escapes the call. Apple font operations and browser imports remain platform interfaces. The native dependent requires a graphics device. See [research.md](research.md) and [evidence.json](evidence.json) for the retained failure.
