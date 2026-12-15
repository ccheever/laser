# Engine group integration

The frozen types.lsrk has 68 declarations. Both native consumers can
import every one. Use the published layouts directly. For a test with
sibling imports, copy the declarations unchanged to scratch beside the
consumers. The compiler rejects whole record parameters and results
between files. Use the fields or a slot handle for native imports.

Each group's check.sh runs from its directory with RUST_TREE, LASER,
LASER_LEAN_CHECK, CARGO_TARGET_DIR and LASER_CACHE_DIR. Keep the test
harness and generated drivers out of the production join. List production
K paths in join.list if they need an order, dependencies or subdirectories.
Use one path per line, relative to the group, prerequisites first. Keep
one copy of the root types.lsrk in the join. The lead supplies those
types and the paint sources. Top-level K files excluding tests are the
default when no list is present. Use group-specific ce_ names.

Put shared type requests in a section named “For the lead” in your
NOTES.md. Decisions and exact integration failures go below by group.

## engine

The lead owns the engine group. Its first slice covers lifecycle admission,
ordering and retirement. Input and publication keep ownership of their
event payloads and revision tables. The adapter can provide these loans
while independent work proceeds.
