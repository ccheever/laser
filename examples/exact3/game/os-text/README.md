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
| apple_face_count, apple_face_name, AppleCoreText::new, face_count, face_name, shape_line, rasterize | got_apple_face, got_apple_info, got_apple_space, got_apple_text, got_apple_step, got_apple_glyph, got_apple_raster | K owns the sorted face index, UTF conversion, line and run decisions, metrics and bitmap layout. Rust lends storage and retains platform handles |
| wasm_ffi::WebOsTextBridge::default, new, OsTextBridge::shape_line, rasterize_glyph | got_web, got_scratch, got_packet | K owns retry and packet limits, host lends exclusive scratch and calls browser imports |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned compiler and toolchain environment. Set `RUST_TREE` to the Exact3 root or provide `EXACT3_BASE` for a disposable copy. The check uses locked offline Cargo, Python 3, Clang, llvm-ar or ar and Node. Cargo artifacts come from its JSON output. Set `CARGO_TARGET_DIR` to reuse builds. The first output line names the scratch directory beside it. Without a target directory the runner creates a temporary one.

- `./check.sh --k-only` joins the committed modules, checks both targets with Lean and builds native and Wasm code without a Rust tree.
- `./check.sh` runs the seeded comparisons, checks the committed Rust vectors byte for byte, tests native parity, runs Wasm under Node, checks the fixed mutation records and compares stock and overlay Cargo tests. A build error, an incomplete suite, a different failure name or a change to any pass, failure or ignore count fails the check. A matching named failure stays in the evidence and prevents rung 3. The completed run writes `evidence.json` in scratch.
- `./check.sh bench` writes `bench.csv` in scratch. It measures peak child RSS in KiB with getrusage and converts Darwin bytes to KiB.

Publishing the two result files is a separate step. The check leaves the checkout unchanged. It compares all vendored base files with the latest published snapshot. Each file in [the provider manifest](vendor/SOURCES.tsv) names the revision with the same bytes. Provider interfaces outside base and math are pinned to those revisions. See [the audit response](AUDIT-RESPONSE.md) for the updated tests. The recorded compiler was `3214567e49a7c269f30b969994aa3e2fde1541a2` with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The checker reads the pin and Rust version on each run.

## Runtime checks

In the scratch overlay each adapter entry reports a successful native K return once per test binary. The checker requires a return for every listed operation. It reruns a binary for each operation with that call forced to return early and checks that the missing return fails the same requirement. Each injected skip must also make the original test binary exit unsuccessfully. The trace uses allocation-free writes. These negative controls are separate from the stock test counts.

The [answer control](oracle/answers.py) changes one successful K output at a time in a scratch build, using [typed edits](oracle/changes.json) to a returned value or edited buffer. Each challenge has to change the public result or fail a reference assertion. Substituting the original Rust result after calling K must then fail the challenge. Each entry runs in a fresh process. The Rust fallback is confined to this extra test binary.

Seeded packets exercise both directions of EXSL and EXOG. Cases include malformed sizes, every format byte, reserved bytes, negative or nonfinite metrics, 4095 through 4097 glyphs and dimensions 253 through 255. Generated UTF-8 includes control characters, empty strings, compound emoji and damaged byte sequences. The check compares host replies, fallback runs, banners, glyph pixels and source spans. Oversized incoming packets are refused. Outgoing buffers, document offsets and shape workspace must fit the u32 ABI. An oversized workspace or document fails explicitly before allocation. Host locks and platform calls remain Rust operations. Apple framework calls and CF ownership remain host operations. The generator prints the first difference with its input or reproducible seed and index. Floating-point results compare by bits including signed zero, with NaNs compared by class. Encoded byte strings preserve the input bits.

Excluded scaffolding comprises 1178 Rust adapter lines, 1427 Rust harness and benchmark lines, 446 K replay lines and 775 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Host boundary

The engine has a four-word header, 512 five-word cache entries and a growable packet store. Backend tags 1, 2, 3 and 4 select fallback, named bridge, Android bridge and Apple. The caller retains the backend name and handle. A raster lookup returns a backend request, an invalid-size result or a cached span. A positive storage requirement from got_store requests growth and resubmission of the same packet. The host must never repeat the backend call on growth. A reset discards the live prefix and resets counters.

K chooses the initial backend and returns the old slot to release and new slot to install. It also selects the name and availability of native face queries. The caller holds opaque objects. Document state holds the current line index, source length, vertical cursor and requested source extent. Supply each requested line and finish it with the returned spans and height. K writes separators and clamps both ends of each glyph span.

A browser operation lends four zeroed words to got_web. Operation 1 requests a single try-lock. Report zero for contention or the locked capacity on success. K chooses private or shared storage and requests shape (2) or raster (3). Resume with the import result. Grow and retry only if K requests a second call. Operation 4 publishes the prefix and 5 discards the response. Both end the loan. Apple font operations and browser imports remain platform interfaces. The native dependent requires a graphics device. See [research.md](research.md) and [evidence.json](evidence.json) for the retained failure.

## Mutation audit

[Sweep inputs](oracle/sweeps.json) record the compiler-specific key, source, tests, vectors, join scripts, vendors and result hashes. Each full check verifies the inputs. A sample with a different key is historical. The [fixed cases](oracle/mutations.tsv) have a separate [receipt](oracle/fixed.json) tied to the compiler, replay and input hashes. A cache miss or `K_REFRESH_FIXED=1 ./check.sh` runs the fixed cases again, stopping at the first differing Wasm result for each fault and using three arms on survivors. The unmodified replay always runs on all four engines.

[Initial runs](oracle/kmutate.tsv) guided the added tests. The [repeat sample](oracle/kmutate-final.tsv) rejected 190 of 200 seeded changes. [Equivalence notes](mutation-survivors.tsv) cover the remaining 10.

## Apple shaping

A session lends the K book a sorted array of 256 GotAppleFace rows and a byte store. The slot on each row stays stable as names move. Only a successful CFRetain publishes a new slot. The adapter holds the referenced objects until the session ends. The line cursor requests CoreText operations and maps each returned UTF-16 position to the first byte of its scalar. The bitmap request computes the padded rectangle, signed bearings, format, stride and draw point. K reports overflow before a CoreGraphics call when Exact3 would panic on checked i32 arithmetic.

The differential harness rebinds only the framework symbols on the original Apple backend to a scripted C ABI. It compares all calls, including object releases, UTF-16 units and draw arguments, as well as face names, line fields and pixel buffers. The same generated K bindings serve scripted and native calls. This tests the platform-independent logic. Font availability, actual drawing and Metal readback require an Apple host.

[Compiler pins by file](oracle/kmutate-pins.tsv) identify the separate discovery samples. Unchanged files retain their original samples.
The [Apple sample](oracle/kmutate-apple.tsv) rejected 38 of 40 changes. Both survivors are covered by the equivalence notes.
