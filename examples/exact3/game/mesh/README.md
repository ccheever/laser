# Mesh producer

| Rust API | K contract | Owner |
|---|---|---|
| ModelId, Vertex (position, colour), Part (indices, pose, tint), Model (vertices, indices, parts) | gmsh_reserve and gmsh_append take packed xyz and RGBA, index runs, ten pose words and tint | Producer owns accepted geometry and per-part boxes |
| Mesh (model, tint), PartTint (model, part, tint), list | gmsh_sync receives typed change rows | Core retains the look types and registration macro. K interns and compacts owner bytes |
| MeshFault (EveryPart, MaterialEach, LastPartWrap, TintBeforeRelease, ModelLimitIgnored, TintWithoutPreflight), Meshes::inject | gmsh_inject and bits 0 through 5 | One producer |
| Meshes::default, new, linear, model | gmsh_init, gmsh_linear, gmsh_model, gmsh_limit, gmsh_append | K owns validation, offsets and admission including E1200 |
| Producer::register | gmsh_register, gmsh_pack, gmsh_shader | K supplies the ordered registration commands and WGSL. The renderer holds handles |
| Producer::sync | gmsh_tokens, gmsh_sync, gmsh_collect, gmsh_change, gmsh_record, gmsh_bound, gmsh_material | K owns preflight, tint claims, release order, material cache and record requests |
| Producer::draw, report | gmsh_draw, gmsh_report | K computes batches and placement, renderer publishes |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned compiler and toolchain environment. Set `RUST_TREE` to the Exact3 root or provide `EXACT3_BASE` for a disposable copy. The check uses locked offline Cargo, Python 3, Clang, llvm-ar or ar and Node. Cargo artifacts come from its JSON output. Set `CARGO_TARGET_DIR` to reuse builds. The first output line names the scratch directory beside it. Without a target directory the runner creates a temporary one.

- `./check.sh --k-only` joins the committed modules, checks both targets with Lean and builds native and Wasm code without a Rust tree. The join resolves the schedule projection import against the earlier RcExtent and RcPassTarget definitions.
- `./check.sh` runs the seeded comparisons, checks the committed Rust vectors byte for byte, tests native parity, runs Wasm under Node, checks the fixed mutation records and compares stock and overlay Cargo tests. A build error, an incomplete suite, a different failure name or a change to any pass, failure or ignore count fails the check. A matching named failure stays in the evidence and prevents rung 3. The completed run writes `evidence.json` in scratch.
- `./check.sh bench` writes `bench.csv` in scratch. It measures peak child RSS in KiB with getrusage and converts Darwin bytes to KiB.

Publishing the two result files is a separate step. The check leaves the checkout unchanged. It compares all vendored base files with the latest published snapshot and checks vendored math files against game/math. Each file in [the provider manifest](vendor/SOURCES.tsv) names the revision with the same bytes. Provider interfaces outside base and math are pinned to those revisions. See [the audit response](AUDIT-RESPONSE.md) for the updated tests. The recorded compiler was `3214567e49a7c269f30b969994aa3e2fde1541a2` with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The checker reads the pin and Rust version on each run.

## Runtime checks

In the scratch overlay each adapter entry reports a successful native K return once per test binary. The checker requires a return for every listed operation. It reruns a binary for each operation with that call forced to return early and checks that the missing return fails the same requirement. Each injected skip must also make the original test binary exit unsuccessfully. The trace uses allocation-free writes. These negative controls are separate from the stock test counts.

The [answer control](oracle/answers.py) changes one successful K output at a time in a scratch build, using [typed edits](oracle/changes.json) to a returned value or edited buffer. Each challenge has to change the public result or fail a reference assertion. Substituting the original Rust result after calling K must then fail the challenge. Each entry runs in a fresh process. The Rust fallback is confined to this extra test binary.

A seeded model generator compares assigned IDs and panic text, including overlapping faults and 256 versus 257 parts. It also compares full render frames with Rust and exercises ownership transfers and releases up to 2,048 owners. K checks the model limit, registration, vertex indices, part count and part ranges in order. Vertex extents count records. Output windows keep byte offsets local during registration, even above 4 GiB. Model, index and part tables still require u32 word counts. A supplemental integration case exercises the linear constructor. The generator prints the first difference with its input or reproducible seed and index. Floating-point results compare by bits including signed zero, with NaNs compared by class. Encoded byte strings preserve the input bits.

Excluded scaffolding comprises 455 Rust adapter lines, 644 Rust harness and benchmark lines, 578 K replay lines and 655 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Producer protocol

Each producer owns disjoint initialized loans. Start with a seven-word zeroed header. Use the sizes from gmsh_reserve to extend model rows, vertex rows, indices and part rows before gmsh_append. Size word 1 is the new model’s vertex count. Lend only those rows to gmsh_append. At registration, gmsh_pack writes the renderer bytes in successive windows. Never publish on refusal. A register call writes a 12-word descriptor for the typed renderer. The entry points and vertex formats are fixed renderer bindings. The original component macro in the adapter binds the two Rust look types. Its expansion belongs to core. Rust also translates K failures to the original panic and refusal types.

The owner pool holds length-prefixed identity bytes. Entity fields and instance scope fields use big endian inside a key for numeric ordering. Each transaction appends the changed owner names, interns them, submits the change rows to gmsh_sync, compacts the live prefix and applies logged writes in order. A preflight refusal leaves claims and payloads unchanged. Call gmsh_bound only after receiving the requested handle. The renderer owns those opaque handles. A trap invalidates the unpublished operation. Do not retain slices across calls that can resize storage.

See [research.md](research.md) for differential scope and [evidence.json](evidence.json) for the original mesh and Easel suites.

## Mutation audit

[Sweep inputs](oracle/sweeps.json) record the compiler-specific key, source, tests, vectors, join scripts, vendors and result hashes. Each full check verifies the inputs. A sample with a different key is historical. The [fixed cases](oracle/mutations.tsv) have a separate [receipt](oracle/fixed.json) tied to the compiler, replay and input hashes. A cache miss or `K_REFRESH_FIXED=1 ./check.sh` runs the fixed cases again, stopping at the first differing Wasm result for each fault and using three arms on survivors. The unmodified replay always runs on all four engines.

[Initial runs](oracle/kmutate.tsv) guided the added tests. The [repeat sample](oracle/kmutate-final.tsv) rejected 157 of 164 seeded changes. One mutation timed out. [Equivalence notes](mutation-survivors.tsv) cover the six survivors. The owner and sync repeat runs used --timeout 90. Nine changes from the earlier [owner and sync](oracle/kmutate-tint.tsv) and [additional sync](oracle/kmutate-sync.tsv) samples now fail the mandatory replay.

[Compiler pins by file](oracle/kmutate-pins.tsv) identify the separate discovery samples. Unchanged files retain their original samples.
