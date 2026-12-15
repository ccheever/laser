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

Use the pinned compiler and toolchain environment. Set `RUST_TREE` to the Exact3 root or provide `EXACT3_BASE` for a disposable copy. The check uses locked offline Cargo, Python 3, Clang, llvm-ar or ar and Node. Cargo artifacts come from its JSON output. Set `CARGO_TARGET_DIR` to reuse builds. The first output line names the scratch directory beside it. Without a target directory the runner creates a temporary one.

- `./check.sh --k-only` joins the committed modules, checks both targets with Lean and builds native and Wasm code without a Rust tree. The join resolves the schedule projection import against the earlier RcExtent and RcPassTarget definitions.
- `./check.sh` runs the seeded comparisons, checks the committed Rust vectors byte for byte, tests native parity, runs Wasm under Node, rejects fixed mutations and compares stock and overlay Cargo tests. A failing suite returns a nonzero exit status. The completed run writes `evidence.json` in scratch.
- `./check.sh bench` writes `bench.csv` in scratch. It measures peak child RSS in KiB with getrusage and converts Darwin bytes to KiB.

Publishing the two result files is a separate step. The check leaves the checkout unchanged. The recorded compiler was `2f0700f0c59dbe568fb89bcc0548a577065dcede` with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The checker reads the pin and Rust version on each run.

## Runtime checks

In the scratch overlay each adapter entry reports a successful native K return once per test binary. The checker requires a return for every listed operation. It reruns a binary for each operation with that call forced to return early and checks that the missing return fails the same requirement. The trace uses allocation-free writes. These negative controls are separate from the stock test counts.

A seeded model generator compares assigned IDs and panic text, including overlapping faults and 256 versus 257 parts. The K replay separately checks E1200 before registration, registration before a bad index, a bad index before bad part ranges, and exact slab maxima before overflow. It simulates large counts in a seven-word header. Mesh admission returns code 5 if an extent cannot fit its u32 storage loan. The adapter reports that ABI limit before resizing. A supplemental integration test invokes the linear constructor. The generator prints the first difference with its input or reproducible seed and index. Floating-point results compare by bits including signed zero, with NaNs compared by class. Encoded byte strings preserve the input bits.

Excluded scaffolding comprises 435 Rust adapter lines, 357 Rust harness and benchmark lines, 435 K replay lines and 383 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Producer protocol

Each producer owns disjoint initialized loans. Start with a seven-word zeroed header. Use the sizes from gmsh_reserve to extend model rows, geometry bytes, indices and part rows before gmsh_append. Never publish on refusal. A register call writes a 12-word descriptor for the typed renderer. The entry points and vertex formats are fixed renderer bindings. The original component macro in the adapter binds the two Rust look types. Its expansion belongs to core. Rust also translates K failures to the original panic and refusal types.

The owner pool holds length-prefixed identity bytes. Entity fields and instance scope fields use big endian inside a key for numeric ordering. Each transaction appends the changed owner names, interns them, submits the change rows to gmsh_sync, compacts the live prefix and applies logged writes in order. A preflight refusal leaves claims and payloads unchanged. Call gmsh_bound only after receiving the requested handle. The renderer owns those opaque handles. A trap invalidates the unpublished operation. Do not retain slices across calls that can resize storage.

See [research.md](research.md) for differential scope and [evidence.json](evidence.json) for the original mesh and Easel suites.

## Mutation audit

Run from this directory with the compiler and target directories set.

```bash
for file in model.lsrk owners.lsrk report.lsrk shader.lsrk sync.lsrk; do
    kmutate "$file" --root . --seed 1 --max 40 --run 'python3 -B oracle/mutate.py'
done
```

[Initial runs](oracle/kmutate.tsv) guided the added tests. The [repeat sample](oracle/kmutate-final.tsv) rejected 163 of 164 seeded changes. [Equivalence notes](mutation-survivors.tsv) cover the remaining 1. The separate fixed mutations are required on every full check.
