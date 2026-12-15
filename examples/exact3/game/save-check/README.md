# Kept saves

| Rust API | K contract | Owner |
|---|---|---|
| Fixture (save, report, drive, hash), Clone | gsc_check borrows each indexed fixture and its expected report and hash | Game retains bytes, content, callback and typed Sim handles |
| check | gsc_check requests identities, registration, ordinary and reported loads, comparison, drive, resave and reload | K owns the cursor, identity list, operation ordering, comparison and first failure. The bridge calls typed game operations and supplies the dependency Debug and Display values. gsc_message renders diagnostics |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned lane environment. RUST_TREE names the Exact3 root and defaults to the lane's rust directory. The checker uses Cargo offline with its lockfile and creates a fresh overlay beside CARGO_TARGET_DIR. It requires Python 3, Clang, ar or llvm-ar, Node, GNU time for benchmarks and the pinned Rust toolchain. The K library is the concatenation in modules order. It builds independently of the Rust checkout. The checker records native and Wasm Lean site counts, requires the stock Rust capture to match oracle/vectors.txt byte for byte, runs the three native arms, runs Wasm under Node, rejects the mutations, then runs the original Rust suites in the overlay. A failing suite returns nonzero after writing evidence.json. Run the benchmark separately.

Excluded scaffolding comprises 171 Rust adapter lines, 236 Rust harness and benchmark lines, 57 K replay lines and 238 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Current limit

The fixture check runs on typed game operations in the supplied environment. The original suite passes with 46 successes and one ignored test. Only harness.rs and part of migrations.rs call this package. The other ten test files call core directly. Belfry fails its report assertion before invoking the checker in both stock and K runs. The script preserves that exit status. See [research.md](research.md) and [evidence.json](evidence.json).

## Mutation audit

The last full run used compiler `2f0700f0` and `rustc 1.100.1 (20ddd0171 2026-11-25)`. Run from this directory in the same tool environment. The mutation runner reads the copied module order and committed vectors. It needs no Rust checkout.

```bash
for file in check.lsrk; do
    kmutate "$file" --root . --seed 1 --max 40 --run 'python3 -B oracle/mutate.py'
done
```

[Initial runs](oracle/kmutate.tsv) record 40 sampled faults with 38 initial rejections. Follow-up tests cover 2 surviving changes. No equivalent changes were set aside. The bounded sample is separate from the individual mutations required by check.sh.
