# Geometry and texture transfers

rc_index_plan puts a refusal or the index stride below the maximum
index. The stride cannot narrow on a rewrite. rc_geometry_write takes
an empty old slice for in-place writes and live short indices to widen
on promotion. rc_geometry_reach consumes little-endian words. The
returned high half is the minimum. The low half is the maximum.

rc_layer_accept validates one rectangle before producer access.
rc_layers_write takes separate retained and frame buffers. Its upload
flag selects the copy direction. rc_layer_plan returns row count, pitch,
length, top, height, remaining credit, next row and completion. The
caller publishes progress after copying. rc_sampler returns the binding
and descriptor, or a refusal. The device format and sampler helpers
come unchanged from the pinned gpu/device copy.

Run ./check.sh for integration, RC_JOIN_CHECK=1 ./check.sh for the
isolated comparison, ./check.sh generated for the seeded corpus or
./check.sh bench for packing. The harness has 297 Rust vector lines,
61 Rust generator lines, 59 Rust timing lines and 143 K replay lines.
The adapter includes 94 Rust lines and 103 lines of Python setup.
Another 85 lines of Python assemble original Rust modules for the
harness. These counts exclude shared drivers and generated artifacts.
