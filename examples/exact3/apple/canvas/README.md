# Canvas replay and measurement

K selects the supported opcodes, validates operands in order, checks
matrix inversion and the bitmap budget and classifies posted input.
K trims each line-break segment in byte coordinates and decides whether
to shape a discretionary hyphen. The original decoder supplies Record
views. The published Canvas arity table is checked byte for byte.

The extra Cargo run is python3 -B oracle/features.py canvas from the
Apple root. It enables drawing and native field events. The default
product has no drawing session.

The local oracle has 116 lines and the disposable adapter has 41 lines.
Shared scaffolding is counted in the crate README. Run ./check.sh for the
comparison and ./check.sh mutate for the mutation sample.

Both stock and adapted Cargo runs passed the one-shape-per-word case
and the two queued input cases. The [feature evidence](feature-evidence.json)
records the exact flags, filters and outcomes. The tests still use the
engine's queue and the real line-break provider.

## Public interface and ownership

Names below are targets. The ledger distinguishes exercised work from open
provider connections. K functions use the prefix `apple_canvas_`. The Rust
session exports use `exact_canvas_`. A borrowed range expires when its
owner changes or is freed. The host converts pointers at the call boundary.

| Rust item | K counterpart after prefix | State and lifetime |
|---|---|---|
| commands::REPLAY, validate | supported, validate | Immutable opcode set and ordered refusal over a record loan |
| commands::records | records | Structural scan owns offsets for one sealed list |
| commands::Command { op, operands }, lower | AppleDrawCommand, lower | A row owns all six bit patterns per command. Discard on failure |
| min_content::advance, width | advance, width | Measurement owns text, boundaries, style indices, parts and maximum. Platform lends one shape result at a time |
| Interim, SessionDrawing, create | AppleSession, AppleDrawing, create | CoreDrawing owns engine capabilities. Drawing holds worker, receiver, pending pair, recorder FIFO and counters. Worker releases the retained wake |
| RowInfo, take | AppleRowInfo, take | One publication transfers a scene and ordered rows to the frame |
| scene, row, row_error, free | scene, row, row_error, free | Frame owns commands and error bytes until release |
| settle | settle | Drawing keeps both acknowledgements until an exact accepted settlement |
| appearance, test_node | appearance, test_node | Engine owns theme and lookup. Session owns error |
| work, apply_drawing | work, apply_drawing | Drawing owns five counters. Snapshot owns the displayed scene |
| backing_limit | backing | Pure charge and extent decision |
| waiting_on_mount, image_sizes | waiting_on_mount, image_sizes | Engine owns mount and size state. Borrow the displayed revision and source bytes |
| shown_identity, shown_identity_same, shown_identity_release | shown_identity, shown_identity_same, shown_identity_release | Caller holds a displayed identity until one release. Engine issues the token |
| post_press, post_text, post_submit, post_native, post_text_with_capture | post | Engine owns the displayed input queue. Borrow target, identity and input during dispatch |
| run_native, field_edit_queued | run_native, field_edit_queued | Engine owns queued edits. Session records failures and settles turns |
| native_input_installers! | session installer provider | Engine owns field, submit, key, hover and gesture receivers |

## Baseline rule

Measure the optimized bitmap admission path with identical argument tuples
and checksum, alternating order after warmup. Keep raw elapsed nanoseconds
and process peak resident bytes. These samples include the native boundary
and do not establish shipping performance.
