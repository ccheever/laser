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
