# Kept saves

| Rust API | K contract | Owner |
|---|---|---|
| Fixture (save, report, drive, hash), Clone | gsc_check borrows each indexed fixture and its expected report and hash | Game retains bytes, content, callback and typed Sim handles |
| check | gsc_check requests identities, registration, ordinary and reported loads, comparison, drive, resave and reload | K owns the cursor, identity list, operation ordering, comparison and first failure. The bridge calls typed game operations and supplies the dependency Debug and Display values. gsc_message renders diagnostics |

Run `./check.sh` with LASER, LASER_LEAN_CHECK, LASER_CACHE_DIR, CARGO_TARGET_DIR and RUST_TREE set. Use `./check.sh bench` for paired optimized samples. See coverage.csv for implemented scope.

## Reproducing the results

Use the pinned compiler and toolchain environment. Set `RUST_TREE` to the Exact3 root or provide `EXACT3_BASE` for a disposable copy. The check uses locked offline Cargo, Python 3, Clang, llvm-ar or ar and Node. Cargo artifacts come from its JSON output. Set `CARGO_TARGET_DIR` to reuse builds. The first output line names the scratch directory beside it. Without a target directory the runner creates a temporary one.

- `./check.sh --k-only` joins the committed modules, checks both targets with Lean and builds native and Wasm code without a Rust tree.
- `./check.sh` runs the seeded comparisons, checks the committed Rust vectors byte for byte, tests native parity, runs Wasm under Node, checks the fixed mutation records and compares stock and overlay Cargo tests. A build error, an incomplete suite, a different failure name or a change to any pass, failure or ignore count fails the check. A matching named failure stays in the evidence and prevents rung 3. The completed run writes `evidence.json` in scratch.
- `./check.sh bench` writes `bench.csv` in scratch. It measures peak child RSS in KiB with getrusage and converts Darwin bytes to KiB.

Publishing the two result files is a separate step. The check leaves the checkout unchanged. It compares all vendored base files with the latest published snapshot. Each file in [the provider manifest](vendor/SOURCES.tsv) names the revision with the same bytes. Provider interfaces outside base and math are pinned to those revisions. See [the audit response](AUDIT-RESPONSE.md) for the updated tests. The recorded compiler was `3214567e49a7c269f30b969994aa3e2fde1541a2` with `rustc 1.100.1 (20ddd0171 2026-11-25)`. The checker reads the pin and Rust version on each run.

## Runtime checks

In the scratch overlay each adapter entry reports a successful native K return once per test binary. The checker requires a return for every listed operation. It reruns a binary for each operation with that call forced to return early and checks that the missing return fails the same requirement. Each injected skip must also make the original test binary exit unsuccessfully. The trace uses allocation-free writes. These negative controls are separate from the stock test counts.

The [answer control](oracle/answers.py) changes one successful K output at a time in a scratch build, using [typed edits](oracle/changes.json) to a returned value or edited buffer. Each challenge has to change the public result or fail a reference assertion. Substituting the original Rust result after calling K must then fail the challenge. Each entry runs in a fresh process. The Rust fallback is confined to this extra test binary.

The seeded generator varies magic bytes, truncation points, version numbers and identity words. It includes valid saves and a separate million inputs with a registration continuing (1, 1) as (3, 1). The fixed fixtures include one-word mismatches and exact matches at both ends of a list. Each input checks the prefix result against Sim::identity_of and the public result against Rust check, including the diagnostic. The bridge borrows only the 28-byte prefix for identity reads. A fixture list that cannot fit the u32 state loan returns an error. Typed loads, callbacks and game state remain external operations. The generator prints the first difference with its input or reproducible seed and index. Floating-point results compare by bits including signed zero, with NaNs compared by class. Encoded byte strings preserve the input bits.

Excluded scaffolding comprises 190 Rust adapter lines, 686 Rust harness and benchmark lines, 94 K replay lines and 886 runner lines including check.sh. Data, generated bindings and vendored providers are separate.

## Current limit

The fixture check runs on typed game operations in the supplied environment. The original suite passes with 46 successes and one ignored test. Only harness.rs and part of migrations.rs call this package. The other ten test files call core or data directly. An additional [combined run](oracle/core_cases.py) exercises the sibling providers, including schema layout checks and the data default cursor. This patched join selects the current game/data GDReader and its matching codec in place of the older delivery copies. It covers 46 of 47 original cases with a K return and a failed skip control per case. The remaining case intentionally panics in a Rust-only closure. A separate [helper replay](oracle/registration.py) compares that caught panic and the actual typed errors from the other refusal tests with the original Rust predicate. K checks the outcome tag, exact code, argument count and message contents. Belfry fails its report assertion before invoking the checker in both stock and K runs. The script records both exits and checks that the same test failed. See [research.md](research.md) and [evidence.json](evidence.json).

## Mutation audit

[Sweep inputs](oracle/sweeps.json) record the compiler-specific key, source, tests, vectors, join scripts, vendors and result hashes. Each full check verifies the inputs. A sample with a different key is historical. The [fixed cases](oracle/mutations.tsv) have a separate [receipt](oracle/fixed.json) tied to the compiler, replay and input hashes. A cache miss or `K_REFRESH_FIXED=1 ./check.sh` runs the fixed cases again, stopping at the first differing Wasm result for each fault and using three arms on survivors. The unmodified replay always runs on all four engines.

[Initial runs](oracle/kmutate.tsv) guided the added tests. The [repeat sample](oracle/kmutate-final.tsv) rejected 40 of 40 seeded changes.

[Compiler pins by file](oracle/kmutate-pins.tsv) identify the separate discovery samples. Unchanged files retain their original samples.
The [registration predicate sample](oracle/kmutate-registration.tsv) rejected 29 of 30 changes. See [the equivalent guard](mutation-survivors.tsv).
