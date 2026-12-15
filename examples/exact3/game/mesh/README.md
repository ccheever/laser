# Mesh producer

| Rust API | K contract | Owner |
|---|---|---|
| ModelId, Vertex (position, colour), Part (indices, pose, tint), Model (vertices, indices, parts) | gmsh_reserve and gmsh_append take packed xyz and RGBA, index runs, ten pose words and tint | Producer owns accepted geometry and per-part boxes |
| Mesh (model, tint), PartTint (model, part, tint), list | gmsh_sync receives typed change rows | Core retains the look types and registration macro. K interns and compacts owner bytes |
| MeshFault (EveryPart, MaterialEach, LastPartWrap, TintBeforeRelease, ModelLimitIgnored, TintWithoutPreflight), Meshes::inject | gmsh_inject and bits 0 through 5 | One producer |
| Meshes::default, new, linear, model | gmsh_init, gmsh_linear, gmsh_model, gmsh_limit, gmsh_append | K owns validation, offsets and admission including E1200 |
| Producer::register | gmsh_register, gmsh_shader | K supplies the ordered registration commands and WGSL. The renderer holds handles |
| Producer::sync | gmsh_tokens, gmsh_sync, gmsh_collect, gmsh_change, gmsh_record, gmsh_bound, gmsh_material | K owns preflight, tint claims, release order, material cache and record requests |
| Producer::draw, report | gmsh_draw, gmsh_report | K computes batches and placement, renderer publishes |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned lane environment. RUST_TREE names the Exact3 root and defaults to the lane's rust directory. The checker uses Cargo offline with its lockfile and creates a fresh overlay beside CARGO_TARGET_DIR. It requires Python 3, Clang, ar or llvm-ar, Node, GNU time for benchmarks and the pinned Rust toolchain. The K library joins the files in modules order. oracle/join.py resolves the schedule projection import against the earlier RcExtent and RcPassTarget definitions. It builds independently of the Rust checkout. The checker records native and Wasm Lean site counts, requires the stock Rust capture to match oracle/vectors.txt byte for byte, runs the three native arms, runs Wasm under Node, rejects the mutations, then runs the original Rust suites in the overlay. A failing suite returns nonzero after writing evidence.json. Run the benchmark separately.

Excluded scaffolding comprises 418 Rust adapter lines, 252 Rust harness and benchmark lines, 410 K replay lines and 236 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Producer protocol

Each producer owns disjoint initialized loans. Start with a seven-word zeroed header. Use the sizes from gmsh_reserve to extend model rows, geometry bytes, indices and part rows before gmsh_append. Never publish on refusal. A register call writes a 12-word descriptor for the typed renderer. The entry points and vertex formats are fixed renderer bindings. The original component macro in the adapter binds the two Rust look types. Its expansion belongs to core. Rust also translates K failures to the original panic and refusal types.

The owner pool holds length-prefixed identity bytes. Entity fields and instance scope fields use big endian inside a key for numeric ordering. Each transaction appends the changed owner names, interns them, submits the change rows to gmsh_sync, compacts the live prefix and applies logged writes in order. A preflight refusal leaves claims and payloads unchanged. Call gmsh_bound only after receiving the requested handle. The renderer owns those opaque handles. A trap invalidates the unpublished operation. Do not retain slices across calls that can resize storage.

See [research.md](research.md) for differential scope and [evidence.json](evidence.json) for the original mesh and Easel suites.

## Mutation audit

The last full run used compiler `2f0700f0` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. Run from this directory in the same tool environment. The mutation runner reads the copied module order and committed vectors. It needs no Rust checkout.

```bash
for file in shader.lsrk model.lsrk owners.lsrk sync.lsrk report.lsrk; do
    kmutate "$file" --root . --seed 1 --max 40 --run 'python3 -B oracle/mutate.py'
done
```

[Initial runs](oracle/kmutate.tsv) record 164 sampled faults with 144 initial rejections. Follow-up tests cover 19 surviving changes. The remaining 1 equivalent changes are explained in [mutation-survivors.tsv](mutation-survivors.tsv). The bounded sample is separate from the individual mutations required by check.sh.
