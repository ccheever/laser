# GPU painter

Experimental K port of exact-gpu-painter. The table specifies the target interface.
See [coverage.csv](coverage.csv) for the subset implemented and checked. Names
in the K column have the prefix `gp_`. A record uses the corresponding public
Rust field names or the same field order in a flat buffer. Tags follow Rust
declaration order unless documented. Coordinates are f32, lengths and indices
u32, byte and credit totals u64. No borrowed view survives a call.

| Rust surface including reexports | K representation or operation | Ownership and publication |
|---|---|---|
| Color, FillRule, LineCap, LineJoin, StrokeStyle and default | RGBA bytes, rule, cap, join, style and default_style | List holds values |
| CompositeOp, unbounded, reads_destination | op, unbounded, reads_destination | Pure tag predicates |
| PainterCommand (Save, Restore, Draw, Clip, Blurred, Fill, Stroke, GlyphRuns, BlurRect), PaintList, default, save, restore, clip, glyph_doc, blur_rect | command tags, list_init, append, list_next, request | List owns ordered descriptors and referenced path and document storage |
| Point, Allowance, unlimited, take, Exhausted | point, remaining credit, MAX, take, failure status | Geometry caller lends credit, each producer charges before append and keeps prior charges on failure |
| Transform, identity, translate, scale, rotate, multiply, map_point, clip_to_device | matrix modes, map and clipping helpers | Pure affine math, temporary polygon storage belongs to clipper |
| PathVerb (Move, Line, Quad, Cubic, QuarterArc, Close), Path, default, new, verbs, move_to, line_to, quad_to, cubic_to, close, rect, round_rect | verb stream, append_verb, box_path | Path owns finite input stream, readers borrow it |
| Contour, Path::flatten, flatten_within, user_contours_within, stroke_within | contour ranges, path with space and credit, stroke | Job releases pending work and publishes points only on success |
| STRIP_HEIGHT, RasterStats, RowSpan, at, SparseStripMask, coverage, rasterize | STRIP_HEIGHT, stats, span, at, mask, coverage, raster | Rasterizer owns active edges, events and coalesced spans |
| ClipState (Unclipped, ScissorRect, Mask), ClipStack, new, current, save, restore, clip, apply | clip tag, saved words, save, restore, push_clip, clip | Stack retains saved masks until popped, new result owns spans |
| BLUR_SAMPLES, blur_samples | BLUR_SAMPLES, blur_samples | Replay charges before rasterizing, blur owns temporary image |
| SCRATCH, COPY_BUDGET, Budget, CompositeOp::reads_destination | SCRATCH, copy limits, budget, reads_destination | Copy planner charges regions and breaks, closes groups before conflicting draws |
| EXGL_MAGIC, EXGL_MIN_VERSION, EXGL_MAX_VERSION, EXGL_FLAG_RTL, EXGL_DECO_UNDERLINE, EXGL_DECO_LINE_THROUGH | same constants | Immutable |
| ExglDoc, ExglLine, ExglRun, ExglGlyph, decode_exgl, encode_exgl_v3 | flat text, line, run, glyph ranges, decode_exgl, encode_exgl_v3 | Decoder validates before publication, document owns UTF-8 and ordered rows |
| GLYPH_ATLAS_DIM, GlyphFormat, GlyphBitmap, GlyphRasterizer::rasterize, GlyphKey, CachedGlyph, GlyphUpload | GLYPH_ATLAS_DIM, format tag, bitmap, raster request, key, location, upload | Host supplies requested bitmap, job retains shared pixels |
| GlyphAtlasCache, default, new, dim, clear, cached_count, take_uploads, insert_with | bank_init, find, place, bank_rebind, pad, pending_push, pending_next, uploads | Cache owns two shelf sets and pending uploads, in-flight shelves pinned until completion |
| BLUR_MAX_RADIUS, BLUR_TILE_DIM, BLUR_UNIFORM_STRIDE, gaussian_weights | same constants, gaussian_weights | Tile planner owns ordered halos and weights |
| PAINTER_WGSL, DESTINATION_WGSL, GLYPH_WGSL, BLUR_WGSL, vertex_layout | shader, vertex_layout | Immutable shader assets, device consumes descriptors |
| PAINTER_MEMORY_CAP_BYTES, SUBMISSION_STAGING_BYTES, Shade::sample, Ink (Solid, Shaded, Floored) | named constants, sample request, ink tag and payload | Host samples shader, encoder requests covered pixels only |
| Replay, new, new_with_rasterizer, new_overlay | list and job loans, admit, route, raster_key | Job owns remaining batches, first refusal and last submission |
| Progress (Submitted, Pending, Complete), Painter, new, with_target_format, target_format, with_destination, with_glyph_shader, with_blur_shader, with_glyph_atlas_dim, glyph_cache | progress code, state words, setup, dimension and bank view | Session owns keys, handle range, two slots and cache |
| charged_bytes, peak_charged_bytes, take_other_replies, observe_replies, observe_embedded_replies, rebind_external_submission, reset_for_generation, can_encode | charged, peak slot, forwarded replies, observe with mode, rebind, reset, can_encode | Session retires by id, undoes refused creations and drops generation state on loss |
| encode_step, encode_trim_step, step, replay, replay_with_rasterizer, trim_step, trim | begin, work, placed, passes, commit, trim, turn | One frame per step, session reserves id and resources, host owns executor and waits |

## Ownership in this build

The table describes the desired ownership. [Coverage](coverage.csv)
records the achieved subset. The five native libraries share only scalar
and slice arguments. The join order and exported ABI are in
[check.py](oracle/check.py) and the modules it calls.

* K owns path and raster work arenas, mask operations, clip snapshots,
  filters, tile and copy plans, and the EXGL codec. Output loans are
  published by count. A failed geometry job can spend credit. Callers
  discard unpublished buffers.
* K owns shelf placement and eviction, raster request indices, glyph
  positions, palette conversion, frame resource descriptors and pass
  order. The device implements the requests. Base 001 supplies UTF-8
  checking. The copied device schema supplies the descriptor tags.
* K controls list admission, batch selection, staging limits, uniform
  pairs, uploads, draw merging, flight slots, retries, resets and trim.
  The host lends slabs, forwards status codes, polls and submits to the
  device and supplies shader or raster results by key.
* The four partial rows retain Rust state. Public commands and Arc objects
  live alongside the packed list. Rust assembles replay batches, holds
  the backing loans and command buffers, dispatches requests, mirrors
  session fields and keeps error strings and unrelated replies. The
  adapter replaces the body of encode but still owns the frame and step
  vectors. This is a partial integration trial.

## Reproduction

Run these commands from the crate in this lane.

```bash
source /home/ccheever/k-port/lanes/gpu-painter/lane-env.sh
./check.sh bench
./check.sh
```

The benchmark alternates two optimized Rust controls and K on the same
composite operator sweep and records separate process peaks. The check
uses the pinned toolchain and offline Cargo. It builds and verifies the
libraries, harvests vectors from the pin, runs all three test arms and
negative controls, and exercises the portable subset under Node. It
creates a disposable copy under lane scratch, installs the adapter, runs
the painter and exact-canvas-painter suites and compares encoded frames.
See [evidence.json](evidence.json) for commands, results and pins.

On this Linux host the command writes evidence then exits 1 because six
unmodified tests cannot open a graphics adapter. Stock Rust fails the
same six. The Metal examples and platform-only tests require macOS.
Arena-based geometry cannot target the current freestanding Wasm runtime.
See [research.md](research.md) for what each comparison establishes.

Scaffolding totals by physical line count are 3,666 lines of Rust,
Python, K and JavaScript in the top level of oracle, 2,127 Rust and
Python lines under oracle/adapter and 10 lines in check.sh. All are
excluded from port credit, as are generated bindings and vector data.
