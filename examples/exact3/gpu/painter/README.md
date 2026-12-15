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
| PainterCommand (Save, Restore, Draw, Clip, Blurred, Fill, Stroke, GlyphRuns, BlurRect), PaintList, default, save, restore, clip, glyph_doc, blur_rect | command tags, list, append with payload indices | List owns ordered descriptors and referenced path and document storage |
| Point, Allowance, unlimited, take, Exhausted | point, remaining credit, MAX, take, failure status | Geometry caller lends credit, each producer charges before append and keeps prior charges on failure |
| Transform, identity, translate, scale, rotate, multiply, map_point, clip_to_device | transform, corresponding functions | Pure affine math, temporary polygon storage belongs to clipper |
| PathVerb (Move, Line, Quad, Cubic, QuarterArc, Close), Path, default, new, verbs, move_to, line_to, quad_to, cubic_to, close, rect, round_rect | verb stream, path builder, append_verb, rect, round_rect | Path owns finite input stream, readers borrow it |
| Contour, Path::flatten, flatten_within, user_contours_within, stroke_within | contour ranges, flatten with space and credit, stroke | Job releases pending work and publishes points only on success |
| STRIP_HEIGHT, RasterStats, RowSpan, at, SparseStripMask, coverage, rasterize | STRIP_HEIGHT, stats, span, at, mask, coverage, rasterize | Rasterizer owns active edges, events and coalesced spans |
| ClipState (Unclipped, ScissorRect, Mask), ClipStack, new, current, save, restore, clip, apply | clip tag, clip_stack, save, restore, clip, apply | Stack retains saved masks until popped, new result owns spans |
| BLUR_SAMPLES, blur_samples | BLUR_SAMPLES, blur_samples | Replay charges before rasterizing, blur owns temporary image |
| SCRATCH, COPY_BUDGET, Budget, CompositeOp::reads_destination | SCRATCH, copy limits, budget, reads_destination | Copy planner charges regions and breaks, closes groups before conflicting draws |
| EXGL_MAGIC, EXGL_MIN_VERSION, EXGL_MAX_VERSION, EXGL_FLAG_RTL, EXGL_DECO_UNDERLINE, EXGL_DECO_LINE_THROUGH | same constants | Immutable |
| ExglDoc, ExglLine, ExglRun, ExglGlyph, decode_exgl, encode_exgl_v3 | flat text, line, run, glyph ranges, decode_exgl, encode_exgl_v3 | Decoder validates before publication, document owns UTF-8 and ordered rows |
| GLYPH_ATLAS_DIM, GlyphFormat, GlyphBitmap, GlyphRasterizer::rasterize, GlyphKey, CachedGlyph, GlyphUpload | GLYPH_ATLAS_DIM, format tag, bitmap, raster request, key, location, upload | Host supplies requested bitmap, job retains shared pixels |
| GlyphAtlasCache, default, new, dim, clear, cached_count, take_uploads, insert_with | atlas, atlas_init, dim, clear, count, drain, place | Cache owns two shelf sets and pending uploads, in-flight shelves pinned until completion |
| BLUR_MAX_RADIUS, BLUR_TILE_DIM, BLUR_UNIFORM_STRIDE, gaussian_weights | same constants, gaussian_weights | Tile planner owns ordered halos and weights |
| PAINTER_WGSL, DESTINATION_WGSL, GLYPH_WGSL, BLUR_WGSL, vertex_layout | shader bytes, vertex_layout | Immutable shader assets, device consumes descriptors |
| PAINTER_MEMORY_CAP_BYTES, SUBMISSION_STAGING_BYTES, Shade::sample, Ink (Solid, Shaded, Floored) | named constants, sample request, ink tag and payload | Host samples shader, encoder requests covered pixels only |
| Replay, new, new_with_rasterizer, new_overlay | replay, prepare with rasterizer and overlay flags | Job owns remaining batches, first refusal and last submission |
| Progress (Submitted, Pending, Complete), Painter, new, with_target_format, target_format, with_destination, with_glyph_shader, with_blur_shader, with_glyph_atlas_dim, glyph_cache | progress, session, init, config and cache view | Session owns keys, handle range, two slots and cache |
| charged_bytes, peak_charged_bytes, take_other_replies, observe_replies, observe_embedded_replies, rebind_external_submission, reset_for_generation, can_encode | charged, peak, drain_other, observe with mode, rebind, reset, can_encode | Session retires by id, undoes refused creations and drops generation state on loss |
| encode_step, encode_trim_step, step, replay, replay_with_rasterizer, trim_step, trim | encode, retire, drive with poll and submit requests | One frame per step, session reserves id and resources, host owns executor and waits |

## Reproduction

Run `./check.sh` from this directory after sourcing the lane environment.
Use `./check.sh bench` for alternating optimized samples. The initial workload
is a sweep over all 26 composite operators. Compare elapsed nanoseconds and
checksums per sweep batch, with no heap allocation inside the predicate.
The harness has 123 lines and the adapter has zero. It earns no port credit.
