# Session glyphs

| Rust API | K contract | Owner |
|---|---|---|
| decode::EXSL_MAGIC, EXOG_MAGIC, MAX_GLYPH_DIM, MAX_LINE_GLYPHS, GLYPH_FLAG_COLOR | EXSL and EXOG literals, GOT_MAX_GLYPH_DIM, GOT_MAX_LINE_GLYPHS, GOT_GLYPH_FLAG_COLOR | K |
| DecodedShapedGlyph (face_index, gid, flags, x, y, advance), DecodedShapedLine (ascent, descent, leading, total_advance, glyphs) | four metric words followed by glyph rows | K publishes validated words, caller owns returned values |
| decode_shaped_line, encode_shaped_line, decode_rasterized_glyph, encode_rasterized_glyph | got_decode_line, got_encode_line, got_decode_bitmap, got_encode_bitmap | K owns packet layout and validation |
| fallback::FALLBACK_ALPHA_FACE, FALLBACK_COLOR_FACE, COLOR_BADGE_BASE, BADGE_BOLT, BADGE_FIRE, BADGE_SHIELD, BADGE_STAR | GOT_ALPHA, GOT_COLOR, GOT_BADGE, GOT_BOLT, GOT_FIRE, GOT_SHIELD, GOT_STAR | K |
| fallback::shape_line, rasterize | got_shape, got_raster | K owns UTF-8 traversal, runs, metrics, ROM and pixels |
| OsGlyphEngine::default, new, new_fallback, set_host_bridge, set_android_bridge, backend_name | got_install, got_inspect and got_reset | Session owns the host handle, K selects requests |
| MAX_MEMO_GLYPHS, cache_len, rasterize_calls, GlyphRasterizer::rasterize | got_lookup, got_store | K owns positive and negative entries, eviction and charges |
| shape_line, shape_banner_doc | got_shape_request, got_shape_space, got_shape, got_doc_next, got_doc_finish | K owns routing, layout and byte ranges, host performs synchronous bridge calls |
| apple_face_count, apple_face_name, AppleCoreText::new, face_count, face_name, shape_line, rasterize | Apple platform interface retained | CoreText and CoreGraphics host |
| wasm_ffi::WebOsTextBridge::default, new, OsTextBridge::shape_line, rasterize_glyph | got_web, got_scratch, got_packet | K owns retry and packet limits, host lends exclusive scratch and calls browser imports |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned lane environment. RUST_TREE names the Exact3 root and defaults to the lane's rust directory. The checker uses Cargo offline with its lockfile and creates a fresh overlay beside CARGO_TARGET_DIR. It requires Python 3, Clang, ar or llvm-ar, Node, GNU time for benchmarks and the pinned Rust toolchain. The K library is the concatenation in modules order. It builds independently of the Rust checkout. The checker records native and Wasm Lean site counts, requires the stock Rust capture to match oracle/vectors.txt byte for byte, runs the three native arms, runs Wasm under Node, rejects the mutations, then runs the original Rust suites in the overlay. A failing suite returns nonzero after writing evidence.json. Run the benchmark separately.

Excluded scaffolding comprises 579 Rust adapter lines, 409 Rust harness and benchmark lines, 288 K replay lines and 225 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Host boundary

The engine has a four-word header, 512 five-word cache entries and a growable packet store. Backend tags 1, 2, 3 and 4 select fallback, named bridge, Android bridge and Apple. The caller retains the backend name and handle. A raster lookup returns a backend request, an invalid-size result or a cached span. A positive storage requirement from got_store requests growth and resubmission of the same packet. The host must never repeat the backend call on growth. A reset discards the live prefix and resets counters.

K chooses the initial backend and returns the old slot to release and new slot to install. It also selects the name and availability of native face queries. The caller holds opaque objects. Document state holds the current line index, source length, vertical cursor and requested source extent. Supply each requested line and finish it with the returned spans and height. K writes separators and clamps both ends of each glyph span.

A browser operation lends four zeroed words to got_web. Operation 1 requests a single try-lock. Report zero for contention or the locked capacity on success. K chooses private or shared storage and requests shape (2) or raster (3). Resume with the import result. Grow and retry only if K requests a second call. Operation 4 publishes the prefix and 5 discards the response. Both end the loan. Apple font operations and browser imports remain platform interfaces. The native dependent requires a graphics device. See [research.md](research.md) and [evidence.json](evidence.json) for the retained failure.

## Mutation audit

The last full run used compiler `2f0700f0` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. Run from this directory in the same tool environment. The mutation runner reads the copied module order and committed vectors. It needs no Rust checkout.

```bash
for file in decode.lsrk fallback.lsrk engine.lsrk session.lsrk packet.lsrk; do
    kmutate "$file" --root . --seed 1 --max 40 --run 'python3 -B oracle/mutate.py'
done
```

[Initial runs](oracle/kmutate.tsv) record 200 sampled faults with 176 initial rejections. Follow-up tests cover 13 surviving changes. The remaining 11 equivalent changes are explained in [mutation-survivors.tsv](mutation-survivors.tsv). The bounded sample is separate from the individual mutations required by check.sh.
