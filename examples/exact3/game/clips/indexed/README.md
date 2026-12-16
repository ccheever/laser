# Indexed curves

| Rust API | K contract | Owner |
|---|---|---|
| InPlay (clip, position, weight), InPlay::paired | gci_pair checks clip ID, length and weight. InPlay preserves the 16.16 position | Caller lends checked animation data, K decides refusal |
| Work (nodes, curves, keys), Default | gci_sample counters starting at zero | Each invocation, visible in development |
| sample_nodes, sample_joints | gci_sample with direct or joint addressing | K validates before writing, resolves rest and tracks, searches, interpolates, blends and publishes poses into caller storage |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned compiler and toolchain environment. Set `RUST_TREE` to the Exact3 root or provide `EXACT3_BASE` for a disposable copy. The check uses locked offline Cargo, Python 3, Clang, llvm-ar or ar and Node. Cargo artifacts come from its JSON output. Set `CARGO_TARGET_DIR` to reuse builds. The first output line names the scratch directory beside it. Without a target directory the runner creates a temporary one.

- `./check.sh --k-only` joins the committed modules, checks both targets with Lean and builds native and Wasm code without a Rust tree.
- `./check.sh` runs the seeded comparisons, checks the committed Rust vectors byte for byte, tests native parity, runs Wasm under Node, rejects fixed mutations and compares stock and overlay Cargo tests. A failing suite returns a nonzero exit status. The completed run writes `evidence.json` in scratch.
- `./check.sh bench` writes `bench.csv` in scratch. It measures peak child RSS in KiB with getrusage and converts Darwin bytes to KiB.

Publishing the two result files is a separate step. The check leaves the checkout unchanged. It compares all vendored base files with the latest published snapshot and checks vendored math files against game/math. Each file in [the provider manifest](vendor/SOURCES.tsv) names the revision with the same bytes. Provider interfaces outside base and math are pinned to those revisions. See [the audit response](AUDIT-RESPONSE.md) for the updated tests. The recorded compiler was `3214567e49a7c269f30b969994aa3e2fde1541a2` with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The checker reads the pin and Rust version on each run.

## Runtime checks

In the scratch overlay each adapter entry reports a successful native K return once per test binary. The checker requires a return for every listed operation. It reruns a binary for each operation with that call forced to return early and checks that the missing return fails the same requirement. Each injected skip must also make the original test binary exit unsuccessfully. The trace uses allocation-free writes. These negative controls are separate from the stock test counts.

The seeded generator builds three animation bakes and compares pairing, node sampling and joint sampling with the original library. It varies interpolation, sparse tracks, clip lengths, positions, weights, output ranges and entry counts. It compares all ten pose components even after a refusal and the work counts on success. A bad range wins over a fourth clip or short metadata. Output lengths that overflow the u32 word loan return Refused::Index. Counts above three reach K as invalid counts. The generator prints the first difference with its input or reproducible seed and index. Floating-point results compare by bits including signed zero, with NaNs compared by class. Encoded byte strings preserve the input bits.

Excluded scaffolding comprises 120 Rust adapter lines, 361 Rust harness and benchmark lines, 85 K replay lines and 389 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Mutation audit

Run from this directory with the compiler and target directories set.

```bash
for file in pair.lsrk sample.lsrk; do
    kmutate "$file" --root . --seed 1 --max 40 --run 'python3 -B oracle/mutate.py'
done
```

[Initial runs](oracle/kmutate.tsv) guided the added tests. The [repeat sample](oracle/kmutate-final.tsv) rejected 59 of 61 seeded changes. [Equivalence notes](mutation-survivors.tsv) cover the remaining 2. The separate fixed mutations are required on every full check.

[Compiler pins by file](oracle/kmutate-pins.tsv) identify the separate discovery samples. Unchanged files retain their original samples. The full check reruns every mandatory mutation on the recorded build compiler.
