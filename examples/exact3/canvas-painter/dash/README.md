# Canvas dash cutter

Experimental port of exact-canvas-painter-dash at Exact3
fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f. The only public Rust
item is DASHES. These are its operations and the private interfaces
used by the crate's tests.

| Rust | Laser K | Ownership and publication |
|---|---|---|
| DASHES, Cutter, Unit::accept | DashUnit, dash_accept | K consumes caller-paid doubles, stores clamped intervals and sums in f32 order. Return unpaired, inactive or an immutable accepted pattern. |
| Dash::new, active | dash_accept, dash_active | Pattern owns the interval arena and period until release. |
| Pattern::cut, Dash::centreline | dash_cut | Caller lends Stroke and point credit. K owns measurement, temporary runs and dots. Publish credit on both ordinary refusal and success, geometry only on success. |
| Stroke path, shift, rectangle, caps, matrix, offset | GPU verb words, DashFrame and scalar flags | Host retains the authored path. K reads each verb on a paid step. |
| Refusal::Exhausted, Transitions, Unpaired | status words | K decides the reason. A trap discards unpublished state with unknown charge. |
| Meter, CUT_LIMIT, Held, Cursor | DashMeter, DASH_LIMIT, K arenas and dash_next | One stroke owns work, visits and transition balance, one forward cursor per walk. Each arrival costs one step. |
| Measured::contours, push, corner, length | dash_measure, dash_push, dash_corner, DashMeasured | K holds ranges in stroke-local piece and chord arenas. Charge before storage. |
| Piece::at, between, Chord::parameter | dash_at, dash_between, dash_parameter | Pure K values. |
| Walk::locate, piece, segment, tidy | DashWalk, dash_locate, dash_piece, dash_segment, dash_tidy | Walk holds forward positions and shift. The cutter owns segment scratch. |
| Dash::phase, corner, cuts, contour, Cuts::keep | dash_phase, dash_seam, dash_cuts, dash_contour, dash_keep | Reset phase each subpath. Share the transition budget through the last rectangle corner. |
| Centreline runs and dots | K point and range arenas | K selects, joins, orders and tidies. The caller takes the published copy for outline expansion. |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR,
CARGO_TARGET_DIR and RUST_TREE set. The consumer is exact-canvas-painter
through its dev dependency. Rust supplies trait dispatch, representation
conversion, recording, outline expansion and rasterization.

The benchmark will time repeated cuts of a line with a fractional offset,
including result construction and disposal, with identical returned geometry
and credit checked. Alternate optimized builds in paired samples and report
process peak RSS separately. No production replacement decision follows.

Scaffolding at interface freeze has zero harness and zero adapter lines.
