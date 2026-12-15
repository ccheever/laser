# Indexed curves

| Rust API | K contract | Owner |
|---|---|---|
| InPlay (clip, position, weight), InPlay::paired | gci_pair checks clip ID, length and weight. InPlay preserves the 16.16 position | Caller lends checked animation data, K decides refusal |
| Work (nodes, curves, keys), Default | gci_sample counters starting at zero | Each invocation, visible in development |
| sample_nodes, sample_joints | gci_sample with direct or joint addressing | K validates before writing, resolves rest and tracks, searches, interpolates, blends and publishes poses into caller storage |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned lane environment. RUST_TREE names the Exact3 root and defaults to the lane's rust directory. The checker uses Cargo offline with its lockfile and creates a fresh overlay beside CARGO_TARGET_DIR. It requires Python 3, Clang, llvm-ar, Node, GNU time and the pinned Rust toolchain. The K library is the concatenation in modules order. It builds independently of the Rust checkout. The checker records native and Wasm Lean site counts, regenerates oracle/vectors.txt from stock Rust, runs the three native arms, runs Wasm under Node, rejects the mutations, then runs the original Rust suites in the overlay. A failing suite returns nonzero after writing evidence.json. Run the benchmark separately.

Excluded scaffolding comprises 128 Rust adapter lines including the 11-line asset loan extension, 205 Rust harness and benchmark lines, 65 K replay lines and 172 runner lines including check.sh. Data, generated bindings and vendored providers are separate.
