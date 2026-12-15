# Canvas painter

The target is exact-canvas-painter at fa6a2bcc. This interface describes
the port plan. See coverage.csv and evidence.json for implemented boundaries.

| Rust public surface | K entry or representation | Owner |
|---|---|---|
| canvas_list | cp_new followed by cp_translate with no unit | one fresh generation, caller keeps accepted commands |
| Context, Context::new, size, with_dashes | cp_new, header width, height and unit flag | K generation holds state and roots, caller supplies storage and unit |
| Context::add_image | cp_add_image | K source index owns charges and image handles until generation drop |
| Context::translate | cp_translate | K callback owns tentative state, commands, point and blur allowances, commits all lists together |
| RECORDING_POINTS | cp_POINTS | K generation and callback |
| CanvasError::{Malformed, Unsupported, Exhausted, Over}, Display, Error | status and detail words, cp_error | K chooses reason and payload, binding renders Rust values |
| IMAGE_BYTES | cp_IMAGE_BYTES | K generation |
| Image { width, height, pixels } | width, height and RGBA8 loan | host supplies decoded pixels, K accepts or rejects, draws retain accepted handles |
| dashes, dashes::Stroke { path, shift, rectangle, caps, matrix, offset } | cp_cut request with mapped verbs and metadata | K retains the path until the supplied unit completes |
| dashes::Centreline { runs, dots }, Default, again | contour ranges and dots, cp_again | K pays before a second expansion, drops cut after outlines |
| dashes::Refusal::{Transitions, Exhausted}, From<Exhausted> | cut response tags | unit reports failure, K maps to callback refusal |
| dashes::Unpaired | accept response tag | supplied unit |
| dashes::Pattern, Pattern::cut | cp_cut and completion | external trait object behind an opaque handle, K requests one cut |
| dashes::Unit, Unit::accept | cp_accept and completion | caller supplies optional unit, K charges and selects patterns |

The generation owns both paths, cached outlines, saves, clips, paints,
gradient definitions and image bindings. A refused callback drops its
unpublished draws and restores roots. A trap discards the job with unknown
charge. All indices use u32, byte totals use u64. Floats use the pinned
portable rounding contract. The GPU painter consumes accepted commands.

Run ./check.sh in the lane environment. The planned benchmark for
./check.sh bench compares optimized solid source-over batches over the
same byte grid, alternating order and checking the returned ink. Record
raw nanoseconds and memory per batch. No shipping decision follows.

Scaffolding at the interface checkpoint totals zero harness and adapter lines.
