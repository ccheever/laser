# Camera values and refusals

Run `./check.sh` to build and replay the group as part of the full renderer,
including Cargo. `./check.sh smoke` checks just the Rust oracle, Lean, all
three test arms and Wasm. `./check.sh bench` measures 200,000 projections
in alternating order. See oracle/paired.csv for the raw pairs.

* rc_camera_at mixes endpoints. rc_view_build consumes two cameras, phase,
  geometry, mode, virtual grid, integer scale, snapping and development
  fault in 39 words. Each camera has the ten pose words followed by lens
  tag, size, near and shifts. The caller provides 26 output words for
  a column-major matrix, viewport, virtual size, translation and snapping.
  On failure discard the buffer. K selects the error before publication.
* rc_view_project takes those 26 words and nine query words. A successful
  plain projection publishes three floats. A 2D pair publishes six.
  The Rust adapter carries the public value type, borrows fields, selects
  the requested member of a pair, and calls rc_mirrored for the seeded test view.
  NaN outputs compare by class. Other values compare bitwise.
* rc_fault_bit and rc_fault_active implement the declaration-order tag set.
  rc_place_id, rc_place_list, rc_place_index and rc_place_class describe
  the sole look, and rc_place_equal compares poses. The Rust component
  registry and procedural macro supply the listed type witness.
* rc_receipt_part writes one tagged value and returns the length and
  optional second split for the fallible sink. rc_refusal_name and
  rc_layout supply the spelling of a role, sample or vertex format.
  The host visits the Rust enum, owns the callback, formats panic text,
  raises errors and holds the sidecar. Vertex tags are identical to
  the input discriminants. The adapter allocates scratch for payloads
  over 119 bytes. The K core itself only uses loans and fixed arrays.

The group adds 234 Rust lines for collection, marshalling and timing,
213 K replay lines, 155 Rust adapter lines and 34 Python lines for
the test overlay. The shared group runner has 128 Python lines.
None count toward port coverage.

## Interface and ownership

The shared types in ../types.lsrk describe indices in the renderer. The
flat ABI lends the corresponding rows for one call. A rejection publishes
no view, projection or list. A trap invalidates all unpublished output.
No operation retains a caller pointer or charges a session allocator.

| Rust item | K interface | Owner |
|---|---|---|
| ORTHOGRAPHIC_DEPTH | RC_ORTHOGRAPHIC_DEPTH | View constant in world units |
| ViewMath, ViewMath::of | RcViewMath, rc_view_math_of, rc_view_build | K writes the matrix and optional pixel rows into a frame loan |
| ViewMath::phase, size | phase, width, height | Immutable view header |
| ViewMath::matrix, viewport | words 0..16 and 16..20 | Borrowed from the built view |
| ViewMath::camera_translation, snapping | words 22..25 and 25 | Pixel row, zero when absent |
| ViewMath::project | rc_view_project | K returns visibility and surface coordinates |
| ViewMath::project_2d_pair, project_2d | rc_view_project | K computes both triples and selects the requested space |
| camera_at, new, new_pixel, screen, mirrored | rc_camera_at, rc_view_build, rc_screen_matrix, rc_mirrored | View owns interpolation and mirroring, schedule owns screen coordinates |
| Place(pub Pose), Clone, PartialEq | RcPlace.pose, rc_place_equal | Pose owner supplies ten words, cloning copies the value |
| Place::ID, LIST, INDEX, CLASS | rc_place_id, rc_place_list, rc_place_index, rc_place_class | Immutable K component declaration |
| list(), Place::LISTED, Look | rc_list | K describes the list and sole look. Host supplies its Rust trait witness and static references |
| RenderFault and all variants | RcRenderFault.tag, rc_fault_bit, rc_fault_active | Renderer holds two mask words. K checks the development switch and declaration-order tags. See the variant table in ../README.md |
| refusal, Argument, Refusal | RcArgument, RcRefusal, rc_refusal, rc_receipt_part | K selects a declaration, argument order, text and wire chunks. Caller owns input strings and the fallible sink |
| refusal::raise_refusal, refusal::raised | game/data delivery boundary | Reexports. Host raises the panic and owns the immediate-abort slot |
| VertexFormats, role_name, sampled_name | rc_layout, rc_refusal_name | K supplies names. Adapter transports enum discriminants |
| Debug for public value types | Rust type facade | Host diagnostics |

The table names the target interface. See coverage.csv for the verified
subset. The catalog includes the pixel_fit fragment and every renderer
failure declared in refusal.rs.
