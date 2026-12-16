# GPU painter

Experimental K port of exact-gpu-painter. The table specifies the target interface.
See [coverage.csv](coverage.csv) for the subset implemented and checked. Names
in the K column have the prefix `gp_`. A record uses the corresponding public
Rust field names or the same field order in a flat buffer. Tags follow Rust
declaration order unless documented. Coordinates are f32, lengths and indices
u32, public mask search indices and byte and credit totals u64. No borrowed view survives a call.

| Rust surface including reexports | K representation or operation | Ownership and publication |
|---|---|---|
| Color, FillRule, LineCap, LineJoin, StrokeStyle and default | RGBA bytes, rule, cap, join, style and default_style | List holds values |
| CompositeOp, unbounded, reads_destination | op, unbounded, reads_destination | Pure tag predicates |
| PainterCommand (Save, Restore, Draw, Clip, Blurred, Fill, Stroke, GlyphRuns, BlurRect), PaintList, default, save, restore, clip, glyph_doc, blur_rect | command tags, list_init, append, list_next, request | List owns ordered descriptors and referenced path and document storage |
| Point, Allowance, unlimited, take, Exhausted | point, remaining credit, MAX, take, failure status | Geometry caller lends credit, each producer charges before append and keeps prior charges on failure |
| Transform, identity, translate, scale, rotate, multiply, map_point, clip_to_device | matrix, map_point, device_points | Pure affine math, temporary polygon storage belongs to clipper |
| PathVerb (Move, Line, Quad, Cubic, QuarterArc, Close), Path, default, new, verbs, move_to, line_to, quad_to, cubic_to, close, rect, round_rect | verb stream, append_verb, box_path | Path owns finite input stream, readers borrow it |
| Contour, Path::flatten, flatten_within, user_contours_within, stroke_within | contour ranges, path with space and credit, stroke | Job releases pending work and publishes points only on success |
| STRIP_HEIGHT, RasterStats, RowSpan, at, SparseStripMask, coverage, rasterize | STRIP_HEIGHT, stats, span, row_at, Search, lookup_start, lookup_step, lookup_byte, raster | Rasterizer owns active edges, events and coalesced spans |
| ClipState (Unclipped, ScissorRect, Mask), ClipStack, new, current, save, restore, clip, apply | ClipFrame, save, restore, push_clip, clip | K selects a slot with a u64 cursor. The host lends the same Rc mask until pop |
| BLUR_SAMPLES, blur_samples | BLUR_SAMPLES, blur_samples, box_pass | A status bit separates refusal from any u64 charge. Replay charges before rasterizing, blur owns temporary image |
| SCRATCH, COPY_BUDGET, Budget, CompositeOp::reads_destination | SCRATCH, copy limits, budget, reads_destination, refusal | Copy planner charges regions and breaks, closes groups before conflicting draws |
| EXGL_MAGIC, EXGL_MIN_VERSION, EXGL_MAX_VERSION, EXGL_FLAG_RTL, EXGL_DECO_UNDERLINE, EXGL_DECO_LINE_THROUGH | same constants | Immutable |
| ExglDoc, ExglLine, ExglRun, ExglGlyph, decode_exgl, encode_exgl_v3 | flat text, line, run, glyph ranges, decode_exgl, encode_exgl_v3 | Decoder validates before publication, document owns UTF-8 and ordered rows |
| GLYPH_ATLAS_DIM, GlyphFormat, GlyphBitmap, GlyphRasterizer::rasterize, GlyphKey, CachedGlyph, GlyphUpload | GLYPH_ATLAS_DIM, format tag, bitmap, raster request, key, read_cache, location, upload | Host supplies requested bitmap, job retains shared pixels |
| GlyphAtlasCache, default, new, dim, clear, cached_count, take_uploads, insert_with | GlyphInput, Packing, bank_init, find, pack_cache, cache_count, cache_budget, bank_rebind, pad, pending_push, pending_next, uploads | Cache owns two shelf sets and pending uploads, in-flight shelves pinned until completion |
| BLUR_MAX_RADIUS, BLUR_TILE_DIM, BLUR_UNIFORM_STRIDE, gaussian_weights | same constants, gaussian_weights | Tile planner owns ordered halos and weights |
| PAINTER_WGSL, DESTINATION_WGSL, GLYPH_WGSL, BLUR_WGSL, vertex_layout | shader, vertex_layout | Immutable shader assets, device consumes descriptors |
| PAINTER_MEMORY_CAP_BYTES, SUBMISSION_STAGING_BYTES, Shade::sample, Ink (Solid, Shaded, Floored) | named constants, sample request, ink tag and payload | Host samples shader, encoder requests covered pixels only |
| Replay, new, new_with_rasterizer, new_overlay | list and job loans, admit, route, raster_key | Job owns remaining batches, first refusal and last submission |
| Progress (Submitted, Pending, Complete), Painter, new, with_target_format, target_format, with_destination, with_glyph_shader, with_blur_shader, with_glyph_atlas_dim, glyph_cache | progress code, state words, setup, dimension and bank view | Session owns keys, handle range, two slots and cache |
| charged_bytes, peak_charged_bytes, take_other_replies, observe_replies, observe_embedded_replies, rebind_external_submission, reset_for_generation, can_encode | charged, peak slot, Inbox, Message, enqueue, dequeue, forget, observe with mode, rebind, reset, can_encode | Session retires by id, undoes refused creations and drops generation state on loss |
| encode_step, encode_trim_step, step, replay, replay_with_rasterizer, trim_step, trim | begin, work, placed, compile_steps, stage_tile, passes, region, view, commit, trim, turn | One frame per step, session reserves id and resources, host owns executor and waits |

## Ownership in this build

The table describes the desired ownership. [Coverage](coverage.csv)
records the achieved subset. The five native libraries accept scalars, numeric
records and slices. The engine imports [payload.lsrk](payload.lsrk)
and emits Rust bindings from those same record definitions. The join order and exported ABI are in
[check.py](oracle/check.py) and the modules it calls.

* K owns path and raster work arenas, mask operations, clip snapshots,
  filters, tile and copy plans, and the EXGL codec including diagnostic text. Output loans are
  published by count. A failed geometry job can spend credit. Callers
  discard unpublished buffers.
* K owns shelf placement and eviction, raster request indices, glyph
  positions, palette conversion, frame resource descriptors and pass
  order. The device implements the requests. Base 007 supplies UTF-8
  checking and shared libm functions. The copied device schema supplies
  the descriptor tags.
* K controls list admission, batch selection, staging limits, uniform
  pairs, atlas offsets, upload cursors, draw merging, flight slots,
  driver phases, retries, resets and trim.
  The host lends slabs, forwards status codes, polls and submits to the
  device and supplies shader or raster results by key.
* [inbox.lsrk](inbox.lsrk) chooses the slot and writes the messages and bytes, manages FIFO
  delivery and releases the live prefix. The pending creation triples
  stay in the session slab. Rust translates device enum values and
  mirrors public scalar fields. Fill opacity enters `gp_ink` as u32 bits
  so K preserves signed zero and the sign and payload of a quiet NaN.
* [cache.lsrk](cache.lsrk) selects the bank, computes the space needed
  for a new entry, decodes resident glyphs, places new entries and returns upload geometry and
  staging charge. A hit returns its original dimensions and no upload.
  The host retains Arc bitmap identity and calls the supplied rasterizer.
* [journal.lsrk](journal.lsrk) converts the merged step rows directly
  into pass inputs. It publishes tile rows, stages their copy ranges and supplies the
  scissor and region for each transfer. No Rust vector of reconstructed
  steps or retained per-submission BlurTile objects intervenes.
* The three partial rows still require Rust to assemble typed batches,
  hold incoming glyph and blur loans, dispatch open host operations,
  and construct the device's Frame and Command objects. Rust owns the
  allocation of the backing slabs. K owns the indices and live contents.

## Reproduction

Run from this crate with the pinned Laser tools on the host. Export
`LASER`, `LASER_LEAN_CHECK`, `LASER_CACHE_DIR` and `CARGO_TARGET_DIR` as
absolute paths. The two directories must be writable. For the Rust
comparisons set `RUST_TREE` to the root of the pinned Exact3 checkout,
`RUSTUP_TOOLCHAIN` to 1.100.1 and `K_PIN` to the actual compiler commit.
For a source archive without Git metadata also export `EXACT3_PIN`.
Cargo uses its offline registry with locked dependencies. Python 3.9+,
a C compiler, Node and the Wasm linker are used by the harness.

For graphics tests use a working wgpu adapter. On Linux this run used
Mesa lavapipe, the CPU Vulkan driver. For a preinstalled private Vulkan
runtime, export its ICD manifest in `VK_DRIVER_FILES`, layer directory
in `VK_LAYER_PATH` and library directory in `LD_LIBRARY_PATH`. Put
`vulkaninfo` on PATH to capture the available devices in evidence.
Use a writable private `XDG_RUNTIME_DIR`. The measured run used
`RUST_TEST_THREADS=1`, `LP_NUM_THREADS=2` and disabled Mesa's shader
cache. No driver is downloaded or selected by the harness.

```bash
python3 oracle/build.py
./check.sh bench
./check.sh
```

The first command needs only the K tools and Python. It builds the five
archives under `CARGO_TARGET_DIR/painter-standalone` from local K and
committed shader data. The benchmark alternates two optimized Rust controls
and K on the same operator sweep and measures process peaks separately.
The full check also checks the vendored base files against the sibling
base snapshots, builds the Rust oracles, refreshes the vectors and runs
native, sanitizer, Pilot and portable Wasm cases. It creates a disposable
Rust copy under `CARGO_TARGET_DIR/gp-oracle`, runs the painter and
exact-canvas-painter suites, checks runtime calls and compares encoded frames.
It compares 20 formatted refusals, 512 atlas operations and 256 submissions
against unmodified Rust in addition to the fixed cases. The latter include
whole encoded frames, errors and reply state. Public mask coverage is
compared with stock Rust in four build profiles. For direct rustc builds
outside the Cargo wrapper, pair an explicit overflow override with
`--cfg painter_overflow_checks` or `--cfg painter_wrapping`. The two
default profiles need no extra flags. The check compares both overrides
and verifies that a flipped K return bit reaches the caller.

Both compiler and documentation builds receive the same five K libraries.
The integration gate compares stock and adapted exit status, complete
test totals, failed test names and doctests. A matching stock failure is
visible in both reports and earns no passing test credit. The call check
traces all 119 sites in the adapter and perturbs each site's successful
K answer separately. An unchanged caller result fails the check. The
clip probe also tests shared ownership during nesting and compares
restored output and process peaks at 2,000 and 8,000 saves.

[Evidence](evidence.json) records commands, pins, counts, generated
differentials and diagnostics. The [audit response](AUDIT-RESPONSE.md)
maps the findings to tests. To rerun the independent mutation sample
for changed files with `kmutate` installed, replace the list below with
the modified units. Each command tests a temporary copy. Keep the
[compiler pin per file](oracle/mutation-counts.csv) for retained results.

```bash
mkdir -p "$CARGO_TARGET_DIR/painter-mutations"
for file in gpu_blur.lsrk clip.lsrk positions.lsrk; do
    kmutate "$file" --root . --jobs 2 --max 40 \
        --fast "python3 oracle/fast.py ${file%.lsrk}" \
        --run "python3 oracle/mutations.py ${file%.lsrk}" \
        --out "$CARGO_TARGET_DIR/painter-mutations/${file%.lsrk}.tsv"
done
```

[Mutation inputs](oracle/mutation-inputs.json) records SHA-256 digests
of each file, the focused programs, the shared K, scripts, vectors and
vendored files, and the result rows. `python3 oracle/sweep_hashes.py`
checks those inputs and reconciles every survivor with its explanation.
Only the three listed units were resampled in this round. The 28 retained
records have their own original revisions and pins. Their historical
programs can differ from today's joins. The check fingerprints both and
gives no new sweep credit for a historical result.

All 430 geometry cases run in Wasm and native code. The Wasm runner
reloads views after memory growth. Raw math uses libm 0.2.16 as the
reference, compares NaNs by class and distinguishes signed zeros.
A separate public API check compares radius and all 36 weight words
to the unmodified host Rust implementation on 200,000 inputs. The
harness disables Cargo release LTO so rustc can link the archives.
[Research notes](research.md) give the measurement limits.

The adapter has 2,545 physical Rust and Python lines. The rest of the
harness has 7,310 source lines in oracle and check.sh including the K
boundary cases, benchmark launcher and math reference. The harness,
generated bindings, shared snapshots and vector data earn no port credit.
