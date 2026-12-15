# Mesh producer

| Rust API | K contract | Owner |
|---|---|---|
| ModelId, Vertex (position, colour), Part (indices, pose, tint), Model (vertices, indices, parts) | gmsh_model accepts u32 IDs, packed xyz and RGBA, index runs, ten pose words and tint | Producer owns accepted geometry and per-part boxes |
| Mesh (model, tint), PartTint (model, part, tint), list | gmsh_sync receives typed change rows | Core retains the look types and registration macro. K interns and compacts owner bytes |
| MeshFault (EveryPart, MaterialEach, LastPartWrap, TintBeforeRelease, ModelLimitIgnored, TintWithoutPreflight), Meshes::inject | gmsh_inject and bits 0 through 5 | One producer |
| Meshes::default, new, linear, model | gmsh_init, gmsh_linear, gmsh_model, gmsh_limit | K owns validation, offsets and admission including E1200 |
| Producer::register | gmsh_register | K describes geometry and pipelines, renderer holds handles and shader |
| Producer::sync | gmsh_sync | K owns preflight, tint claims, release order, material cache and record requests |
| Producer::draw, report | gmsh_draw, gmsh_report | K computes batches and placement, renderer publishes |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.
