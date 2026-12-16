# Exact terminal in Laser K

This is the intended interface. [Coverage](coverage.csv) distinguishes implemented portions from design. The reference stays in Rust. Only code exercised through the adapter counts towards integration.

Use the supplied toolchain environment with `RUST_TREE` pointing at a disposable pinned Exact3 tree. Run `./check.sh` or `./check.sh bench`. Build products live under `CARGO_TARGET_DIR`.

## Proposed interface and ownership

Each module below corresponds to its public namespace. Root and host re-exports alias their defining rows. Method sets map in order using the indicated K prefix and the same snake case suffix. Types use the Term prefix, with the same fields or tags in the order shown. Host requests return to the driver for completion. Field accessors borrow the owner's state. Slices expire on return. Use u32 indices, u64 byte counts, checked capacities and status results. Publish a successful prefix only on normal return. Discard unpublished output on a trap and treat its cost as unknown.

| Rust item or namespace | K interface | Ownership |
| --- | --- | --- |
| lib COLUMN, ROW | TERM_COLUMN, TERM_ROW | Immutable CSS pixel scales |
| __links exact_core, exact_core_engine, exact_core_eval, exact_core_fetch, exact_core_layout, exact_core_plan, exact_plan | Corresponding engine and plan imports | Product link generator |
| ibex BytecodeFormat, CallSignature, CompiledModule, EngineConfig, RuntimeFault, Shape | js/api and js/value imports | JS carrier |
| term run_interactive, run_interactive_with_driver, InteractiveDriver, TerminalSize | unix aliases below | Unix host |
| build main | build driver | Host certifies and links raster.ibx.ts |
| color ColorDepth Monochrome, Ansi16, Ansi256, TrueColor | TermColorDepth | K selects depth and palette. Host samples environment. |
| color ColorDepth detect | `term_color_color_depth_*` | K selects depth and palette. Host samples environment. |
| grid Rgb r, g, b | TermRgb | K grid owns glyph bytes, cells, links and cursor. |
| grid Style fg, bg, bold, faint, italic, underline, strike, reverse, link | TermStyle | K grid owns glyph bytes, cells, links and cursor. |
| grid Cell text, style | TermCell | K grid owns glyph bytes, cells, links and cursor. |
| grid CellRect x, y, w, h | TermCellRect | K grid owns glyph bytes, cells, links and cursor. |
| grid Grid cols, rows, cursor | TermGrid | K grid owns glyph bytes, cells, links and cursor. |
| grid CellRect intersect, contains | `term_grid_cell_rect_*` | K grid owns glyph bytes, cells, links and cursor. |
| grid Grid new, limit_colors, bounds, cell, blit_rows, fill, put, link, dim, reverse, text, row_sgr, ansi, diff_relative, diff | `term_grid_*` | K grid owns glyph bytes, cells, links and cursor. |
| handlers CallHandler call, cursor_override, should_quit, on_resize, poll_changed, live_image, poll_interval_ms, take_hot_reload, is_async, dispatch_async, on_cancelled, drain_replies, take_refresh_sources, wake_fd, clear_wake, has_engine_work, surfaces, on_capabilities_changed, on_surfaces_changed, on_surfaces_presented | TermCallHandler | Handler owns external work. Fixture owns route and request logs. |
| handlers HttpHandler fetch | TermHttpHandler | Handler owns external work. Fixture owns route and request logs. |
| handlers FixtureHttp routes, requests | TermFixtureHttp | Handler owns external work. Fixture owns route and request logs. |
| handlers FixtureHttp on | `term_handlers_fixture_http_*` | Handler owns external work. Fixture owns route and request logs. |
| host Mode Fullscreen, Inline | TermMode | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| host After Continue, Quit | TermAfter | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| host TranscriptEntry node, id, authored_id, busy, bottom | TermTranscriptEntry | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| host Host reload_epoch, mode, frames, generation, dark, colors, image_protocol, images, opened_urls, closed, cursor_override | TermHost | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| host Mode name | `term_host_mode_*` | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| host Host boot | `term_host_*` | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| host Host boot_product, reload_plan, size, colors, snapshot, companion, focused, calls, calls_mut, http_mut, engine, engine_mut, resize, surface_generation, set_capabilities, open_url_route, settle, stage_frame, stage_slice, log_node, transcript, document_rows, has_layer, layer_rows, set_anchor, sync_surface_printed, bump_seq, commit_presented, has_pending_ack, frame, is_armed, focusable_order, find_by_test_id, find_by_id, press_node, set_field_text | `term_host_*` | K session owns revision, focus, pending acknowledgements and frame counters. Engine owns plan execution. |
| ibex IbexModule  | TermIbexModule | K updates the fault count. Carrier owns module and VM lifetime. |
| ibex IbexModule from_bytes, new, replace_module, template_resets, faults, call | `term_ibex_ibex_module_*` | K updates the fault count. Carrier owns module and VM lifetime. |
| image Decoded width, height, rgba, png | TermDecoded | K selects victims and accounts for charge. Rust retains the payloads and reads files. |
| image Protocol Kitty, Iterm, Blocks | TermProtocol | K selects victims and accounts for charge. Rust retains the payloads and reads files. |
| image Images  | TermImages | K selects victims and accounts for charge. Rust retains the payloads and reads files. |
| image Decoded at, half_blocks | `term_image_decoded_*` | K selects victims and accounts for charge. Rust retains the payloads and reads files. |
| image Protocol detect, name, write | `term_image_protocol_*` | K selects victims and accounts for charge. Rust retains the payloads and reads files. |
| image Images load_companion, load_companion_with, refresh_live, get | `term_image_images_*` | K selects victims and accounts for charge. Rust retains the payloads and reads files. |
| inline Inline  | TermInline | K writer owns printed history, query FIFO and last live grid. |
| inline Inline new, on_hot_reload, rebind_after_reload, unanswered, answered, frame, frame_with_overlay, finish | `term_inline_*` | K writer owns printed history, query FIFO and last live grid. |
| input Host handle_key, scroll_primary, handle_mouse, handle_paste | `term_input_host_*` | K session owns edits and scroll state. Events transfer to engine. |
| keys Key Char, Named, Ctrl, BackTab, Chord | TermKey | K decoder owns pending bytes, paste and event queue. |
| keys MouseKind Down, Up, Move, WheelUp, WheelDown | TermMouseKind | K decoder owns pending bytes, paste and event queue. |
| keys MouseEvent col, row, kind | TermMouseEvent | K decoder owns pending bytes, paste and event queue. |
| keys TermInput Key, Mouse, Paste, CursorPos | TermInput | K decoder owns pending bytes, paste and event queue. |
| keys Decoder  | TermDecoder | K decoder owns pending bytes, paste and event queue. |
| keys Key chord, parse | `term_keys_key_*` | K decoder owns pending bytes, paste and event queue. |
| keys Decoder new, set_expect_cursor_pos, has_pending_escape, is_in_interaction, flush_escape, feed | `term_keys_decoder_*` | K decoder owns pending bytes, paste and event queue. |
| measure Glyph text, cols, byte_start, byte_end | TermGlyph | K row iterator borrows UTF-8. Caller owns published lines. |
| measure Line glyphs | TermLine | K row iterator borrows UTF-8. Caller owns published lines. |
| measure CellPlatform  | TermCellPlatform | K row iterator borrows UTF-8. Caller owns published lines. |
| measure Line cols | `term_measure_line_*` | K row iterator borrows UTF-8. Caller owns published lines. |
| measure  columns | `term_measure_*` | K row iterator borrows UTF-8. Caller owns published lines. |
| measure  cluster_cols | `term_measure_*` | K row iterator borrows UTF-8. Caller owns published lines. |
| measure  wrap_text | `term_measure_*` | K row iterator borrows UTF-8. Caller owns published lines. |
| paint Painted grid, hits, fields, scrollers, images, layer, runs, shown | TermPainted | K painter owns staged grid, field stops and ordered targets until flush. |
| paint PaintContext snapshot, companion, focus, scroll, caret, dark, colors, images, surfaces, cell_px, center_modals, override_text, cursor_override, raster_override | TermPaintContext | K painter owns staged grid, field stops and ordered targets until flush. |
| paint FieldHits  | TermFieldHits | K painter owns staged grid, field stops and ordered targets until flush. |
| paint  snap_rect | `term_paint_*` | K painter owns staged grid, field stops and ordered targets until flush. |
| paint  paint | `term_paint_*` | K painter owns staged grid, field stops and ordered targets until flush. |
| pointer Hit Run, Node, OutsideLayer, None | TermHit | K borrows presented rectangles. Run index identifies the original URL. |
| pointer  hit_test | `term_pointer_*` | K borrows presented rectangles. Run index identifies the original URL. |
| pointer  scroller_at | `term_pointer_*` | K borrows presented rectangles. Run index identifies the original URL. |
| pointer  primary_scroller | `term_pointer_*` | K borrows presented rectangles. Run index identifies the original URL. |
| raster RasterParams src_w, src_h, format, sx0, sy0, sw, sh, cols, rows, mode | TermRasterParams | K owns sample selection and output cells. Override is a host request. |
| raster PixelRasterOverride rasterize | TermPixelRasterOverride | K owns sample selection and output cells. Override is a host request. |
| raster  rasterize_pixels_c11 | `term_raster_*` | K owns sample selection and output cells. Override is a host request. |
| raster  blit_surface | `term_raster_*` | K owns sample selection and output cells. Override is a host request. |
| raster  blit_cells | `term_raster_*` | K owns sample selection and output cells. Override is a host request. |
| raster  sextant_char | `term_raster_*` | K owns sample selection and output cells. Override is a host request. |
| raster  blit_pixels | `term_raster_*` | K owns sample selection and output cells. Override is a host request. |
| reload ReloadReport carried_slots, reset_slots, carried_resources, route_reset, retired_tickets | TermReloadReport | Staged session owns replacement until commit. Live session retires old tickets. |
| reload StagedPlanReload  | TermStagedPlanReload | Staged session owns replacement until commit. Live session retires old tickets. |
| reload OverlayTone Info, Warn, Error, Success | TermOverlayTone | Staged session owns replacement until commit. Live session retires old tickets. |
| reload StagedPlanReload plan | `term_reload_staged_plan_reload_*` | Staged session owns replacement until commit. Live session retires old tickets. |
| reload Host stage_plan_reload, commit_staged_reload, reload_plan_with_carry, set_raster_override, sync_surface_layout, sync_surface_layout_if_needed, mark_surfaces_presented | `term_reload_host_*` | Staged session owns replacement until commit. Live session retires old tickets. |
| reload  render_overlay_grid | `term_reload_*` | Staged session owns replacement until commit. Live session retires old tickets. |
| surface CELL_STRIDE, cell_flag HAS_FG, HAS_BG, BOLD, FAINT, ITALIC, UNDERLINE, REVERSE | TERM_ constants | Immutable wire format |
| surface TerminalCapabilities colors, graphics, cell_px_w, cell_px_h, dark | TermTerminalCapabilities | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface PixelFormat Rgb24, Rgba32 | TermPixelFormat | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface RasterMode Sextant, HalfBlock, Quadrant, Braille, Ascii, Shape, Mosaic | TermRasterMode | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface ScaleFit Contain, Cover, Stretch | TermScaleFit | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface PixelFrame width, height, format, mode, fit, data | TermPixelFrame | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface CellFrame cols, rows, data | TermCellFrame | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface SurfaceFrame Pixels, Cells | TermSurfaceFrame | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface SurfaceGeometry cols, rows, visible, mount_gen | TermSurfaceGeometry | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface PresentAck submitted_gen, presented_gen, dropped, last_flush_ms | TermPresentAck | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface SurfaceStore  | TermSurfaceStore | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface TerminalCapabilities colors_name | `term_surface_terminal_capabilities_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface PixelFormat stride, parse | `term_surface_pixel_format_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface RasterMode parse | `term_surface_raster_mode_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface ScaleFit parse | `term_surface_scale_fit_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface PixelFrame new | `term_surface_pixel_frame_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface CellFrame new | `term_surface_cell_frame_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| surface SurfaceStore new, generation, take_layout_dirty, register, geometry, registered_ids, get_frame, present, clear, sync_layout, rebind_after_reload, mark_presented, capabilities, set_capabilities | `term_surface_surface_store_*` | K owns slot transitions, mount versions and ack decisions. Shared byte lifetimes and synchronization belong to caller. |
| term/unix InteractiveDriver wants_sigusr2, extra_fd, on_extra_fd, on_tick, intercept_key, on_sigusr2, next_deadline, overlay | TermInteractiveDriver | Driver owns descriptors, signal guards, clock and I/O. |
| term/unix TerminalSize cols, rows, cell_px_w, cell_px_h | TermTerminalSize | Driver owns descriptors, signal guards, clock and I/O. |
| term/unix TerminalSize query | `term_unix_terminal_size_*` | Driver owns descriptors, signal guards, clock and I/O. |
| term/unix  run_interactive | `term_unix_*` | Driver owns descriptors, signal guards, clock and I/O. |
| term/unix  run_interactive_with_driver | `term_unix_*` | Driver owns descriptors, signal guards, clock and I/O. |
| vt Vt  | TermVt | Emulator owns screen. K stores scrollback rows in caller buffers. |
| vt Vt new, unanswered, rebind_inline_after_reload, render, feed, scrolled, cursor, text_since, text, ansi | `term_vt_*` | Emulator owns screen. K stores scrollback rows in caller buffers. |

| Trait implementations | K interface | Ownership |
| --- | --- | --- |
| CellPlatform StyledPlatform.measure | term_measure | K measures joined runs |
| FixtureHttp HttpHandler.fetch, unit HttpHandler.fetch and CallHandler.call | term_handlers_fetch, term_handlers_call | Fixture or refusal |
| Default, Clone, Copy, Debug, Eq, PartialEq, Hash, From CarryReport | Term value construction, copy, inspection, comparison, hash and report projection | Value owner |
| unit InteractiveDriver | term_unix defaults | Driver |

## First slice

The raster entry accepts an unsigned mask and returns a Unicode scalar. The K implementation chooses the two exceptional half blocks and adjusts the indices around them. Rust still certifies and runs the full pixel rasterizer. The oracle and adapter are scaffolding. See the accounting below.

## Implemented boundaries

See coverage.csv for the work retained in Rust per module. The K names are in files with the module's stem, with the cell scales in lib.lsrk. Public enum payloads cross the ABI as scalar tags and ordered slice offsets. The host owns backing buffers and remains responsible for projection to Rust types.

* Color uses 0xRRGGBB and 0x1000000 for absence. The depth is a bit count. The parameter writer needs 17 bytes and reports an invalid destination with u32::MAX.
* Pointer queries return one-based indices into the original paint arrays. Bit 30 denotes a run and bit 31 a click outside the active layer. Zero means no hit. Invalid array lengths return u32::MAX. Grid containment and intersection use wrapping i32 arithmetic. Separate K operations identify checked overflows on the evaluated path for debug adapters.
* Surface transitions edit nine persistent u64 words per slot. K looks up slots by ID. Each call executes under the store lock. The frame token instructs the adapter to keep, drop or replace the Arc. The counter delta is published atomically. Rebinding a still visible surface keeps its generation across a reload.
* The decoder owns the streaming parser state in 23 u32 words. K returns one event and the next byte index. The adapter projects payloads and supplies bounded scratch space for paste bytes. Large inputs use 1 MiB windows with one byte of lookbehind and two bytes of lookahead. K distinguishes a window edge from the end of the original feed.
* The wrap iterator consumes validated UTF-8 and a parallel grapheme boundary and width stream. K segments graphemes, computes natural widths and chooses display glyphs. Unicode data is committed with the implementation. For texts over 65,536 bytes the adapter lends scalar-aligned windows. K carries the boundary state forward, folds long cluster widths in reverse, and wraps batches of at most 1,024 clusters with 64-bit byte positions and column counts. A full low word in a definite offer sends the caller to term_measure_columns for the full limit. The width cap in the short path exceeds the maximum size of a short row. The output is a prefix of start, end and width triples. Discard on refusal.
* The image reader asks for the header before requesting any body bytes. The eviction heap selects unmounted sources by tick and lexical order. Rust lends unsorted key spans and retains decoded payloads. K builds the mounted set and compares tied paths byte by byte.
* The grid renderer takes a 24-byte descriptor for each cell and contiguous text and URL payloads. It validates each range, compares URL contents across grids, backs up to a wide character's lead cell, and emits complete absolute or relative updates. The prior-frame flag distinguishes a present zero-column grid from a missing grid. The high result word carries the relative cursor row. Discard the output on u64::MAX.
* The TermField arena stores byte ranges and stops. K selects a viewport, maps hits, moves the caret and produces clipped drawing requests. The field layout publishes one row, column, width and glyph tag per stop. Tags select the original grapheme, a mask, an empty break or a space. The final stop represents the caret after the last grapheme. The hit map carries only positions and indices.
* The image writer encodes 3,072-byte inputs into at most 4,096 Base64 bytes per step. K writes Kitty continuation flags or the iTerm envelope. Rust allocates the destination. Pixel fitting returns both a target cell rectangle and four double-precision source coordinates.
* K removes the OSC 11 reply in place while preserving early keystrokes. Unix readiness uses the platform's input, output, hangup and error masks. The result distinguishes final data from closure on the wake descriptor. Rust still polls and owns all file descriptors.
* The native library imports TermKey from shared.lsrk for surface, image and reload. It describes one byte span. K compares authored IDs first and distinguishes absent from empty IDs. Native and Wasm replay use the same imported record. Focused mutations assemble just the declarations and functions they reach.
* K builds the TermShown table in an arena, carries first-show generations across publications and writes the resulting table into a typed slice. The driver lends the current table and retains the published one. Inline history uses a separate packed FIFO of node and authored keys. A 17-word buffer stores the length and cursor rows for up to 16 outstanding queries. K consumes the oldest row and calculates the mouse anchor before the host applies it.
* K stores grid link bytes and offsets. The raster path projects K requests into Grid.put after K handles clipping, width and styles. Grid cells themselves still carry Rust strings.
* TermResponse carries status and a body span. Rust projects public fixture routes and keeps the request log. K chooses the response and writes the body or refusal. Open-ended application handlers stay in Rust.
* The VT emulator supplies screen rows. K appends trimmed lines and missed-row notices, commits cumulative offsets and extracts the requested suffix. The driver owns buffer capacity.

## What runs

Only the portions in [coverage.csv](coverage.csv) are implemented. The table above also describes planned types and responsibilities. Rust still owns product linkage, the engine, retained session and grid data, synchronized surfaces, PNG decoding, VT emulation, scene traversal and the certified raster kernel. K selects the next settlement request, publication generation and revision action. The host supplies each result. K also controls the Ibex request sequence, but the original tests do not invoke the VM. A separate example compiles a module, runs 128 carrier calls before and after adaptation and requires the same values, errors and fault counts plus a successful term_ibex_next trace. The feature test count excludes this example.

The adapter is generated from [oracle/adapter](oracle/adapter) in a scratch copy of the pinned Rust tree. Tests are unchanged. The only substitutions computed at build time are COLUMN and ROW, the two Rust constants in lib.rs. The call trace in [evidence.json](evidence.json) lists successful direct returns by test. The independent answers test asserts values and output buffers for every export missing from the original tests and every function whose bypass only affected their trace. The gate reruns that test with each of its K calls disabled and requires an assertion failure. For each entry seen by each package the check also changes a successful result after the call. It requires a failing Rust test or a reproducible difference in the actual consumer output. This second control does not accept a missing trace as evidence. The default suite does not exercise every entry. Key parsing, surface parsing, image protocol output, OSC parsing and several error cases have direct differential checks. The Unix driver has sequence tests without live TTY manipulation.

A call lends its buffers until return. The adapter checks counts and offsets at entry. Unbounded policy ceilings such as maximum rows saturate at the largest representable buffer. Packed return values split into tag and payload. Link insertion preserves the Rust u16 wrap at 65,536, while a repeated lookup at that index returns a distinct overflow result that reproduces the Rust build’s overflow behavior. The generated comparison checks both outcomes against the original method. Frame validation distinguishes overflow, empty pixels and insufficient bytes in that order, including public error strings.

## Verification

Set LASER, LASER_LEAN_CHECK, K_PIN, EXACT3_PIN and the pinned RUSTUP_TOOLCHAIN. For comparisons set RUST_TREE to the reference root. Use CARGO_TARGET_DIR outside the checkout and a fresh target directory when changing reference pins. Supply a writable LASER_CACHE_DIR or let the script create one. Cargo uses locked offline dependencies. Native compilation needs Clang, and the Wasm check uses wasm-ld and Node. On hosts missing a matching versioned linker name, the script looks for the driver on PATH and in the Rust toolchain.

The [audit response](AUDIT-RESPONSE.md) maps findings to regression cases. The check compares vendor/base against the published snapshots in this checkout and requires the latest. It writes products to `$CARGO_TARGET_DIR/terminal-check`. The committed evidence and samples are copies made after successful runs. Commands leave the tracked files unchanged.

| Command | Result |
| --- | --- |
| `./check.sh build` | Verify with Lean and emit the ABI and archive without a Rust source tree |
| `./check.sh replay` | Run the committed vectors on optimized native code, ASan/UBSan and Pilot without a Rust source tree |
| `./check.sh` | Run the stock suite, verify width data and vectors, compare generated cases, run native and Wasm replay, integrated suites, bypass and result controls, retained sweep validation and semantic faults, then write evidence.json |
| `./check.sh generated` | Compare generated cases alone after building the archive |
| `./check.sh harvest` or `./check.sh width` | Regenerate vectors.txt or data.lsrk in scratch for review |
| `./check.sh bench` | Write bench.csv and, on Linux, memory.csv in scratch |

The check requires version 2 test reports, a complete entry for the requested path and a pass for every named replay case. A semantic fault must finish with an actual failed test. A missing or invalidated entry fails the gate.

The supplementary kmutate campaign uses the committed replay and the transitive call graph for each module. Run it from this directory with TMPDIR set to writable scratch.

```bash
# Repeat only for a changed implementation or its cases.
file=measure.lsrk
kmutate "$file" --root . --timeout 600 --max 40 --jobs 2 \
    --fast "python3 -B oracle/fault.py ${file%.lsrk}" \
    --run "python3 -B oracle/fault.py --all" \
    --out "$TMPDIR/sample.tsv"
python3 -B oracle/recheck.py "$TMPDIR/sample.tsv"
```

The check validates the raw samples, rechecked columns, equivalences and digests in oracle/ownership-*.tsv and oracle/sweep-inputs.json. The manifest covers each implementation, the focused replay including its reachable helpers, shared and vendor files, the sweep scripts and the pin recorded for that sample. It also identifies the combined replay sources and vectors. After reviewing a changed sample, regenerate the manifest with `python3 -B oracle/sweeps.py`. The manifest binds the assembled evidence to this checkout. Older samples keep their original compiler and are historical. Shared records and lib constants had no candidates. Historical data and earlier explanations remain under oracle. The default gate also changes the cell width constant.

The optional optimized timing and large-input probes use the same environment as the full check. They build the Unicode dependencies offline with one job and write products under the target directory. The large case needs a 64-bit process and room for a zero-filled 4 GiB string.

```bash
./check.sh build
python3 -B oracle/bench/build.py
probe="$CARGO_TARGET_DIR/terminal-check/bench/compare"
"$probe"
"$probe" large
# Linux peak resident memory, one process per workload and side
for workload in ascii mixed queue; do
    "$probe" "$workload" rust
    "$probe" "$workload" k
done
```

## Accounting

The 19 local K files contain 2,768 lines. Vendor sources are separate. The adapter has 537 Rust lines including 41 in include fragments, plus 963 Python lines and a 74-name witness list. The oracle has 3,456 Rust, 942 Python and 1,397 K test lines. The shell and Node runners add 33 lines. The optional probe in oracle/bench adds 104 Rust lines and 50 Python lines. These figures exclude generated bindings, vector data, reports and manifests.
