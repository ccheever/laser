[observed] Arm (c) implements the span/refusal contract through the existing Laser C emitter. Its source is adapted from `ladder/02-lexer/laser/lexer.lsr`, with recovery and attribute-state behavior taken from `ladder/02-lexer/rust/src/lib.rs` to match `../CONTRACT.md`. No compiler or emitter files changed. Sources: `laser/`, `bridge.c.in`, `build.rs`, and the validation results below.

[observed] The public driver entries are `lexer_arm_c::lex_o0` and `lex_o3`; the binaries are `arm-c-O0` and `arm-c-O3`. Each binary calls the shared `lexer_common::harness_main`. Each Rust entry forwards through one FFI call. Tokens and refusals are written directly into the caller's records, without an adaptation copy. The three returned counts are mapped by value in the C bridge. Source: `src/`, `bridge.c.in`.

**Contract representation and S0 evidence**

[observed] Both builds pass compile-time C assertions for the token's 16-byte size, 4-byte alignment and four field offsets, and the refusal's 12-byte size, 4-byte alignment and three offsets. All output fields are `u32`; `col_kind` has the contracted bit packing. No record-layout deviation was necessary. Sources: `laser/lexer.lsr`, `bridge.c.in`; successful clang compilation in `build-commands.txt`.

[observed] The lexing entry's Laser effect row is `! {trap}`, with no `alloc` effect. The entry and its reachable scanner functions contain no string construction, owned text, list growth or floating-point conversion. The bridge checks `lsr_alloc_count` and `lsr_grow_calls` around every call, including warmups and measured calls, and aborts on any change. Every gate and benchmark completed without that abort. Sources: `laser/`, `bridge.c.in`, commands below. [inferred] The instrumentation adds a small constant cost inside the timed call; no uninstrumented timing is reported.

[observed] The current native path needs the following representation bridges or extra work. Sources are the named code files and `crates/laser-native/src/{emit_c.rs,c_types.rs,runtime.h}`. Each likely cost is an inference rather than a measured cycle share.

| Difference from a self-contained Laser implementation of the contract | Form used here | Likely cost / fragment requirement |
|---|---|---|
| [observed] Laser has no raw-pointer C export for this entry; the emitter declares reachable functions `static`. | [observed] `bridge.c.in` includes the emitted `main.c`, renames its unused main, constructs a byte-view descriptor and three-word borrowed list descriptors, and calls `f_lex_spans`. The dummy Laser main retains the entry in reachability; it is never run by the driver. | [inferred] Constant descriptor/dispatch cost. The fragment needs an explicit external ABI and mutable borrowed buffer views. This is build glue, not a second lexer. |
| [observed] The native subset cannot declare the needed local fixed scratch arrays. | [observed] The bridge declares two uninitialized stack arrays of 5,794 `Level` records, lends them as `inout List<Level>`, and Laser initializes/reads only the used prefix. The bridge performs no scanning. | [inferred] 185,408 bytes of stack reservation on this emitter/ABI, plus stack probing. The fragment should express fixed local storage and an initialized prefix. No heap or input preprocessing is substituted for this work. |
| [observed] Recovery needs a saved indentation stack. | [observed] Laser copies the active prefix before each nonblank/noncomment line and restores it after a refusal. All copies are inside `lex_spans`. | [inferred] O(active indentation depth) record traffic per relevant line. This follows the fresh reference's recovery algorithm; it is not work moved outside timing. |
| [observed] Access and arithmetic remain checked at runtime. | [observed] `size` counters, `u32.try_from(...).unwrap()`, indexed buffers and integer operators lower through bounds, conversion and overflow helpers, including wide intermediate arithmetic. | [inferred] Major O0 cost: calls, temporary Options, zeroing/drops, branches and stack traffic. The fragment needs proved bounds/ranges that justify direct loads, stores and arithmetic. |
| [observed] The byte view exposes length `n`, not the readable padding. | [observed] Scalar scanning checks line/input limits; padding is supplied by the shared harness but unused. Unicode right trimming is performed inside lexing. | [inferred] Bounds checks, branches and an initial physical-line scan before token scanning. The fragment needs padded loads and predictable scalar/vector primitives. |
| [observed] An owned literal would complicate allocation-free access to the decimal threshold. | [observed] `number.lsr::threshold_digit` represents its 309 decimal digits as a Laser match, zero-extending beyond them. The comparison algorithm is ported directly from `common::number_overflows`; bounded `i53` counters replace its `i128` counters. | [inferred] A large O0 branch ladder for threshold digits. The fragment should have immutable static byte tables. Counts and capped exponent arithmetic fit `i53` under `n <= 16_777_214`. This path was not executed on the measured dev.cat, according to `profile-counts.json`. |

[inferred] The scratch capacity follows from the contract's input bound: D active non-root indentation levels require at least `1 + ... + D` leading spaces on distinct lines. For D=5,792 this is 16,776,528 bytes; D=5,793 requires 16,782,321, above the 16,777,214 limit. The two arrays have one spare slot beyond root plus the largest D. This is a capacity argument, not a Lean proof.

[observed] Templates use an explicit stack in unused caller token records, following arm (a)'s approach rather than the ladder Laser arm's recursion. Only records after the successful output prefix are scratch. Tests include 16,384 nested templates. Source: `laser/scan.lsr`, `src/tests.rs`. [inferred] A template beginning at p needs at most `n-p` frames; the already emitted prefix uses at most `2*p` records, leaving enough of `2*n+1` even for an unterminated template. Suppressing token output after the first refusal preserves that space. This introduces no stronger caller capacity requirement.

[observed] Every refusal, decimal-overflow decision, recovery step, twentieth-refusal stop, line trim, indentation operation and scratch write remains inside the exposed timed call. Projection uses only the shared `project`. Refused output returns `ntok=0`, matching arm (a); unobservable token-buffer scratch/prefix contents are not projected. Sources: `laser/lexer.lsr`, `src/lib.rs`, common harness.

**Build and verification**

[observed] Run these commands from the repository root. The standalone crate has an empty `[workspace]` and no external crates. `build.rs` uses `target/debug/laser`, or the path in `LASER_CLI`; it does not recursively build the CLI. The CLI first emits and sanity-compiles its usual unused O2 executable. The linked benchmark objects are separately compiled by clang at O0 and O3. Their compiler flags are identical except optimization; their generated bridge files differ only in exported symbol names. Exact expanded commands, including absolute paths, are preserved in [`build-commands.txt`](build-commands.txt).

```sh
export RUSTFLAGS="-C target-cpu=native"
cargo build -p laser-cli
./target/debug/laser test showcase/lexer/arm-c/laser
./target/debug/laser test showcase/lexer/arm-c/laser --target native --emitter c
cargo build --manifest-path showcase/lexer/arm-c/Cargo.toml --release --bins
cargo test --manifest-path showcase/lexer/arm-c/Cargo.toml --release --lib -- --nocapture
ARM_A_BIN=/absolute/path/to/lexer_arm_a cargo test --manifest-path showcase/lexer/arm-c/Cargo.toml --release --lib dev_identity_all_files -- --ignored --nocapture
./target/debug/laser fmt showcase/lexer/arm-c/laser/*.lsr --check
cargo fmt --manifest-path showcase/lexer/arm-c/Cargo.toml -- --check
npm run check
```

[observed] Final results: CLI build passed; Laser Pilot 6/6; Laser native C 6/6; driver release build passed; Rust library tests 3 passed / 1 corpus test ignored by default. These tests run `check_goldens` through `project` for **32/32 on each build**, compare 67 directed threshold literals per build with both the shared integer helper and Rust f64 overflow behavior, and check 69 adversarial cases per build against the ladder Rust arm. Source: `src/tests.rs`, `/tmp/armc-laser-tests-final.jsonl`, `/tmp/armc-native-tests-final.jsonl`, captured command results.

[observed] The explicit corpus test passed on **310 dev files: 309 accepted, one refused, zero mismatches**, both optimization levels, against both reconstructed ladder Rust spans/refusals and arm (a)'s actual `--spans` output. It checks consumed endpoints separately and collects mismatches across files/builds before failing. No held-out corpus file was read. Source: `src/tests.rs::dev_identity_all_files`, `/tmp/armc-dev-identity-arm-a.log` and its later rerun.

[observed] The arm (a) used here was copied read-only from `/Users/ccheever/projects/laser-lanes/sc-contract/showcase/lexer/arm-a/src` into ignored `target/reference-arm-a`, with a standalone manifest pointing at this worktree's common crate; `cargo build --manifest-path showcase/lexer/arm-c/target/reference-arm-a/Cargo.toml --release` passed. Its original source SHA-256 is `92ba3c0ed90862acfc99a92bbc54088480724abe7a9cd1148ee6d1174a676a70`. Source: that copy and build output. The integrated arm (a) binary can instead be supplied through `ARM_A_BIN`.

[observed] The lane base's common crate lacked the supplied harness API. Validation borrowed `lib.rs`, `harness.rs`, `project.rs`, and `goldens.rs` from sc-contract at approximately 18:09 UTC. Those are validation dependencies, not arm (c) implementation changes; the orchestrator should integrate sc-contract's shared API. No alternative harness or projection was implemented here. The temporary four-file common snapshot was removed after validation, leaving only arm-c changes; building from this lane base therefore requires integrating sc-contract first.

[observed] Initial development checks found illegal statement separators, narrowing conversions needing `try_from`, a missing public trap effect, use of `string.len()` instead of a view length, and reads after an `inout` argument reservation. The final source fixes these; moving the mutable State argument last in `emit` avoids those reservation conflicts. An initial relative `ARM_A_BIN` failed because Cargo tests run from the package directory; the absolute-path rerun passed. An initial Rust driver build failed before the shared API snapshot was available. Preliminary `--bench ... --iters 31 --warmup 5` runs gave medians 65,939,875 ns (O0), 2,981,791 ns (O3), and 5,730,625 ns (a); the table below uses the final interleaved protocol. An earlier five-round 51-iteration batch, before the generated bridge exports were moved from per-build defines into their source text to make all other clang flags identical, gave median-of-medians 62,960,958 ns (O0), 2,727,958 ns (O3), and 5,302,709 ns (a); these preliminary results are not included in the final JSONL. Sources: tool outputs during this lane and final tests above.

[observed] Both formatting checks passed. The final repository gate passed in 3.79 seconds: caps budgets within limits, 22/22 caps regressions, issue format passed, reference validation 127 LLP documents / 498 references / zero errors. New arm-c files are untracked under the lane rule; the orchestrator must rerun caps after staging them. Source: `npm run check` output. The gate after writing these notes passed in 3.84 seconds; after removing the temporary shared snapshot, it passed again in 3.74 seconds (127 LLP documents, 493 references in 2,418 files, zero errors).

**Measurements**

[observed] The lane's unofficial Studio B run timed `dev.cat`, whose one
refused file makes the result the refusal list, so it measured mostly the
refusal path (O0/O3 about 22.5x there). It is superseded by the recorded
Studio A runs on `dev-accepted.cat` in LLP 0002.003 §11.

**Where O0 loses**

[observed] `sample 15251 5 1 -file showcase/lexer/arm-c/profile-O0.txt` failed with exit 255: macOS could not examine the launched benchmark process and suggested sudo. No sampled profile was produced, and no elevated retry was attempted. The benchmark PID was recorded at launch and exited normally. Source: sample tool output.

[observed] A separate clang source-coverage build executed one complete dev.cat call. [`profile-counts.json`](profile-counts.json) preserves its expanded compile/run/profdata/llvm-cov commands and function counts. These are **call counts, not CPU-time shares**. Input allocation and file reading in that diagnostic main happen before its single lexer call; this diagnostic executable supplies no throughput number.

[observed] Counts include 4,563,662 `lsr_index` calls, 3,815,133 checked size additions, 724,396 checked size subtractions, 4,539,529 size-range fits (nested within arithmetic), 568,695 `u32.try_from` checks, 1,706,085 no-op drops of the emitted `Option<u32>` type, 867,793 `letter`, 639,606 `word`, and 260,383 `emit` calls. No number-overflow helper call occurred on this file. Source: `profile-counts.json`, emitted `main.c` type definitions.

[observed] [`disassembly-counts.json`](disassembly-counts.json) preserves llvm-objdump commands and static instruction counts. For `f_emit`, O0 has 227 instructions, including 147 loads/stores and 22 call sites; O3 has 47 instructions, 12 loads/stores and seven call sites (including trap paths). `f_ident_end` remains a separate O0 function and is inlined away in O3. Sources: both object disassemblies under ignored `target/` and the JSON summary.

[inferred] The top causes of the non-optimizing deficit are (1) per-byte bounds checks and checked arithmetic left as calls, (2) checked narrowing represented as temporary Options with repeated zeroing, match dispatch and empty drops, and (3) helper call boundaries and stack spills that O3 inlines/eliminates. Serial indentation backups and repeated line scanning add real work, but the evidence does not establish their cycle shares. The 309-way threshold match is a separate likely exponent-heavy deficit, absent from this measurement. These are concrete requirements for §3.2's fragment design; no cycle attribution or proof of this ranking is claimed.

**Wall-clock milestones (UTC, `date -u`)**

| Milestone | Timestamp |
|---|---|
| [observed] Start | 2026-10-24T18:04:45Z |
| [observed] Adapted Laser source, Pilot 6/6 | 2026-10-24T18:08:30Z |
| [observed] C emitted and linked, both builds | 2026-10-24T18:09:55Z |
| [observed] Goldens 32/32, both builds | 2026-10-24T18:11:03Z |
| [observed] Dev identity against ladder Rust | 2026-10-24T18:11:09Z |
| [observed] Final source gates, including arm (a) identity | 2026-10-24T18:14:12Z |
| [observed] Final O0/O3/arm (a) measurements inspected | 2026-10-24T18:16:46Z |
| [observed] End | 2026-10-24T18:22:51Z |

[inferred] Remaining integration work is to take the shared harness/arm (a) from sc-contract, stage the new arm-c files and rerun the tracked-file gate. Quiet-machine measurements and a permitted sampling profiler remain outside this lane's delivered evidence. There is no compiler patch, held-out result or formal verification claim.

[observed] The review-fix build adds `-mcpu=native` to both measured C
objects: `clang -std=c11 -O0|-O3 -ffp-contract=off -mcpu=native -g -w
-fno-strict-aliasing -DLSR_COUNT_ALLOC -c`. The Rust drivers and their common
path dependency use `RUSTFLAGS="-C target-cpu=native"`, with Cargo release's
`-C opt-level=3` and this crate's `-C debuginfo=1`. Source: `build.rs` and the build commands above. Earlier
timing/profile tables in this file predate these flags and batched timing;
they are historical evidence, not measurements of the revised harness.

[observed] `disassembly-counts.json` and the coverage counts come from a
build before `-mcpu=native` was added (review: Grok, 2026-10-24); call
counts and the qualitative `-O0`/`-O3` gap are unaffected, instruction
counts may differ slightly in the final build.
