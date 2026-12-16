# Kept saves

| Rust API | K contract | Owner |
|---|---|---|
| Fixture (save, report, drive, hash), Clone | gsc_check borrows each indexed fixture and its expected report and hash | Game retains bytes, content, callback and typed Sim handles |
| check | gsc_check requests identities, registration, ordinary and reported loads, comparison, drive, resave and reload | K owns the cursor, identity list, operation ordering, comparison and first failure. The bridge calls typed game operations and supplies the dependency Debug and Display values. gsc_message renders diagnostics |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned compiler and toolchain environment. Set `RUST_TREE` to the Exact3 root or provide `EXACT3_BASE` for a disposable copy. The check uses locked offline Cargo, Python 3, Clang, llvm-ar or ar and Node. Cargo artifacts come from its JSON output. Set `CARGO_TARGET_DIR` to reuse builds. The first output line names the scratch directory beside it. Without a target directory the runner creates a temporary one.

- `./check.sh --k-only` joins the committed modules, checks both targets with Lean and builds native and Wasm code without a Rust tree.
- `./check.sh` runs the seeded comparisons, checks the committed Rust vectors byte for byte, tests native parity, runs Wasm under Node, rejects fixed mutations and compares stock and overlay Cargo tests. A failing suite returns a nonzero exit status. The completed run writes `evidence.json` in scratch.
- `./check.sh bench` writes `bench.csv` in scratch. It measures peak child RSS in KiB with getrusage and converts Darwin bytes to KiB.

Publishing the two result files is a separate step. The check leaves the checkout unchanged. It compares all vendored base files with the latest published snapshot. Each file in [the provider manifest](vendor/SOURCES.tsv) names the revision with the same bytes. Provider interfaces outside base and math are pinned to those revisions. See [the audit response](AUDIT-RESPONSE.md) for the updated tests. The recorded compiler was `3214567e49a7c269f30b969994aa3e2fde1541a2` with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The checker reads the pin and Rust version on each run.

## Runtime checks

In the scratch overlay each adapter entry reports a successful native K return once per test binary. The checker requires a return for every listed operation. It reruns a binary for each operation with that call forced to return early and checks that the missing return fails the same requirement. Each injected skip must also make the original test binary exit unsuccessfully. The trace uses allocation-free writes. These negative controls are separate from the stock test counts.

The seeded generator varies magic bytes, truncation points, version numbers and identity words. It includes valid saves. Each input checks the prefix result against Sim::identity_of and the public result against Rust check, including the diagnostic. The bridge borrows only the 28-byte prefix for identity reads. A fixture list that cannot fit the u32 state loan returns an error. Typed loads, callbacks and game state remain external operations. The generator prints the first difference with its input or reproducible seed and index. Floating-point results compare by bits including signed zero, with NaNs compared by class. Encoded byte strings preserve the input bits.

Excluded scaffolding comprises 190 Rust adapter lines, 493 Rust harness and benchmark lines, 94 K replay lines and 627 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Current limit

The fixture check runs on typed game operations in the supplied environment. The original suite passes with 46 successes and one ignored test. Only harness.rs and part of migrations.rs call this package. The other ten test files call core or data directly. An additional [combined run](oracle/core_cases.py) exercises the sibling providers, including schema layout checks and the data default cursor. It covers 46 of 47 original cases with a K return and a failed skip control per case. The remaining case intentionally panics in a Rust-only closure. A separate [helper replay](oracle/registration.py) compares that caught panic and the actual typed errors from the other refusal tests with the original Rust predicate. K checks the outcome tag, exact code, argument count and message contents. Belfry fails its report assertion before invoking the checker in both stock and K runs. The script preserves that exit status. See [research.md](research.md) and [evidence.json](evidence.json).

## Mutation audit

Run from this directory with the compiler and target directories set.

```bash
for file in check.lsrk oracle/registration.lsrk; do
    kmutate "$file" --root . --seed 1 --max 40 --run 'python3 -B oracle/mutate.py'
done
```

[Initial runs](oracle/kmutate.tsv) guided the added tests. The [repeat sample](oracle/kmutate-final.tsv) rejected 40 of 40 seeded changes. The separate fixed mutations are required on every full check.

[Compiler pins by file](oracle/kmutate-pins.tsv) identify the separate discovery samples. Unchanged files retain their original samples. The full check reruns every mandatory mutation on the recorded build compiler.
The [registration predicate sample](oracle/kmutate-registration.tsv) rejected 29 of 30 changes. See [the equivalent guard](mutation-survivors.tsv).
