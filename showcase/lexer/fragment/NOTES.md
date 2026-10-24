# Lane C: scalar fragment lexer

[observed] This package implements the complete frozen span/refusal lexer
through ordinary Laser, Pilot and the existing native C emitter. It adds no
compiler/backend code and leaves arm (c) and shared projection unchanged.
Sources: `lexer.lsr`, `scan.lsr`, `number.lsr`, `build.rs`, `bridge.c.in`,
`src/`. The implementation started from arm (c)'s algorithms, replacing
buffer record writes with scalar field stores and adding ranked loop clauses.

[inferred] The governing brief is the orchestrator's lane-C assignment and
[FRAGMENT.md](../../FRAGMENT.md), not additional human ratification.
The scope is [LLP 0002.003 §3.2–3.3](../../../llp/0002.003-validated-native-backend.rfc.md#32-the-fragment-a-designed-systems-sub-dialect).
`ALLOWLIST-AUDIT.md` records all 18 closure functions and 19 bounded `while`
loops; no off-allowlist construct was needed. This is a manual audit, not
fragment-checker certification or a proof.

## Representation and decisions

[observed] The Laser entry has seven parameters as specified. `b.len()` is
exactly `n+64`; the additional bytes are readable LF lookahead, never spans.
The adapter exposes the five-argument contract and supplies two 5793-entry
stack arrays inside the timed call (185,376 bytes before other locals).
Compile-time assertions check 16-byte/alignment-4 tokens, 12-byte/alignment-4
refusals, their field offsets, and 16-byte/alignment-8 scratch with offsets
0/8. The adapter verifies allocation/growth counters and all four borrowed
buffer descriptors remain unchanged on every call. Sources: `bridge.c.in`,
`lexer.lsr::lex_spans`. All recorded calls returned without an assertion abort.

[inferred] Choices beyond the brief's detailed algorithm: use `i64` for signed
number counters; make precondition bounds explicit assertions; retain the
ordinary emitter's runtime loop checks; build only the requested O3 arm;
put five extra directed tests beside the 28 named ports (33 total); use
canaries around exact borrowed output capacities in Rust directed/identity
tests; independently reconstruct T with decimal multiplication in Rust;
also compare all 32 goldens' raw observations against ladder Rust. None
changes the input contract, refusal rules or emitted span semantics.

[observed] `PORTS.md` maps every original identity one-to-one. The mixed
wrapper assertions use shared `project`; the artificial original JSON token
had an arbitrary six-byte span. Its legal quoted source occupies ten bytes,
so the projection test preserves its value/line/start while deriving end
column 13 instead of the synthetic 9. This adaptation is explicit in
`PORTS.md`; it is not a lexer behavior change. Fake I/O becomes the same
`x\n` bytes directly, and the benchmark keeps 40 calls/1040 tokens without
tracing. Sources: `tests.lsr`, `src/tests.rs::projection_ports_host_expectations`.

## Verification commands and results

[observed] Commands below ran from the repository root. `F` below abbreviates
`showcase/lexer/fragment`; Driver/comparison Cargo commands used
`RUSTFLAGS='-C target-cpu=native'`. The actual expanded emitter/clang/archive
commands are in `build-commands.txt`. Apple clang 21.0.0, rustc 1.99.1 and
Node v26.11.1 were observed. Base revision:
`d31602342bc85a53a10e6b342600778712ae4591`.

| Command | Final observed result |
|---|---|
| `cargo build -p laser-cli` | passed |
| `./target/debug/laser check F` | zero errors/warnings |
| `./target/debug/laser test F` | 33 passed, zero failed/errors: 28 ports + five directed |
| `./target/debug/laser test F --target native --emitter c` | 33 passed, zero failed/errors |
| `cargo build --manifest-path F/Cargo.toml --release --bins` | passed; `fragment-c` linked |
| `cargo test --manifest-path F/Cargo.toml --release --lib -- --nocapture` | five passed, one corpus test ignored by default; shared `check_goldens` 32/32 byte-identical, all 32 also raw-identical to ladder Rust; 70 number literals through both direct number helper and full lexer, 70 adversarial cases, 11 recovery/kind/consumed cases, host projection assertions; canaries intact |
| `node showcase/lexer/bench/corpus.mjs` | generated pinned 620-file split under ignored `bench/raw/`; evaluation used only 310 dev files, never held-out |
| `cargo build --manifest-path showcase/lexer/arm-b/Cargo.toml --release --bin lexer_arm_b` | passed |
| `cargo build --manifest-path showcase/lexer/arm-c/Cargo.toml --release --bins` | passed, both unchanged comparison builds |
| `node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-b/target/release/lexer_arm_b F/target/release/fragment-c` | 310 files, zero differing files, zero execution failures; counts, all observable records and consumed included |
| `cargo test --manifest-path F/Cargo.toml --release --lib dev_identity_all_files -- --ignored --nocapture` | 310/310 also identical to ladder Rust: 309 accepted, one refused, zero mismatches |
| `./target/debug/laser test ladder/02-lexer/laser` | unchanged original suite: 28/28 Pilot |
| `./target/debug/laser test ladder/02-lexer/laser --target native --emitter c` | expected refusal: zero executed; `E_UNSUPPORTED` for host capabilities in native tests, `caps.fake`, `trace.value` |
| `./target/debug/laser fmt F/*.lsr --check` | passed, zero changes |
| `cargo fmt --manifest-path F/Cargo.toml -- --check` | passed |
| `npm run check` | passed; 22/22 caps regression tests, issue formatting, reference/metadata validation; new files remain unstaged under lane rules |

[observed] Bring-up checks initially found unsupported `bytes.repeat` and
string `+` in setup, and native indexing of a temporary view in a directed
guard test. Setup now uses `string.repeat/concat`; the guard test passes a
direct borrowed byte view to a helper. Initial directed expectations counted
a legal attribute replacement as a third refusal and miscounted byte/column
offsets. Arm (b)'s actual `--spans` output and explicit source-byte counts
established the corrected assertions; comments record why. No golden was
changed. Final runs above all passed. Captures are `/tmp/sc-fraglex-*.jsonl`;
reproducible tests are the checked-in package and Rust suite.

[observed] Directed coverage includes all ten integer widths, signed shifts,
wrapping/conversion/count boundaries, skipped invalid loads/unwraps, T−1/T/T+1,
800-digit significant tails, three >65K-digit exponent-cap counterexamples,
zero and negative huge exponents, no-exponent overflow acceptance, templates
nested 16,384 levels, escaped line endpoints, scratch after refusal, Unicode
right trim, all token kinds/refusal ids, attribute replacement/restoration,
LF/CRLF/final unterminated lines, and twentieth-refusal consumed endpoints.
Sources: `directed.lsr`, `src/tests.rs`. The optional lane facade/IR comparison
belongs to other lanes and was not run here.

## Unofficial benchmark

[observed] The final run used the shared harness and rotating/interleaved
driver, nine rounds, 101 samples per round, five warmups, Studio B shared load:

```sh
node showcase/lexer/bench/run.mjs \
  showcase/lexer/arm-c/target/release/arm-c-O3 \
  showcase/lexer/fragment/target/release/fragment-c \
  --input showcase/lexer/bench/raw/dev-accepted.cat \
  --rounds 9 --iters 101 --warmup 5 \
  --out showcase/lexer/fragment/raw/bench.jsonl
mv showcase/lexer/fragment/raw/bench.jsonl showcase/lexer/bench/raw/fragment-c-bench.jsonl
```

[observed] Both arms consumed all 1,451,061 bytes and returned 259,741 tokens,
zero refusals. Eighteen invocations succeeded, zero failures. Medians below
are medians of per-round medians. Raw rows, timestamps and loads remain under
ignored `../bench/raw/fragment-c-bench.jsonl`; `/tmp/sc-fraglex-bench-final.log` captures stdout.

| Arm | ns | MB/s | time / arm (c) |
|---|---:|---:|---:|
| arm (c), C O3 | 2,922,041 | 496.59 | 1.000 |
| fragment-c, C O3 | 3,267,000 | 444.16 | 1.118054 |

[observed] The earlier five-round/51-sample preliminary run gave 2,965,416 ns
versus 3,246,584 ns, ratio 1.094816. The final adapter also checks descriptor
preservation. Both use `clang -std=c11 -O3 -ffp-contract=off -mcpu=native -g
-w -fno-strict-aliasing -DLSR_COUNT_ALLOC`; Rust uses release/native CPU.
The emitter additionally builds its usual unused sanity executable before
the separately compiled O3 object is linked. Source: `build.rs`, commands log.

[inferred] This ordinary C-emitter baseline misses S3's no-slower bar by
about 11.8% on the unofficial run. No check was removed to improve the
measurement; deciding which checks can be eliminated requires the later
proof/lowering work. This measurement attributes no cycle shares and does
not substitute for quiet Studio A evidence.

## Scope remaining and timestamps

[observed] Lane C's scalar package, all 28 projection ports, five directed
Laser tests, Rust driver/directed tests, manual audit and requested runtime
comparisons are complete. Every created source is below 1500 lines. Only
`showcase/lexer/fragment/` has new nonignored files; no tracked file changed,
no stage/commit/push was performed, and no sealed S5 corpus was read.

[inferred] Remaining program work is the automated fragment checker, deep
Lean/IR execution and snapshot freeze, lane fallback equivalence and S3's
backend/proofs/performance work; this lane claims none of them. The source
scratch-to-stack adapter is the explicit FRAGMENT.md gap. The orchestrator
must stage new files and rerun `npm run check`, and accept/record the 28-port
clarification before claiming S2. The additional five tests should be
reported separately from the 28-port count when integrating lane D.

[observed] UTC readings below were collected with `date -u` after the named
verification; these checks supersede the initial 28-test passes. The five authored test
IDs were subsequently restored to their original annotations; checks passed at
`2026-10-24T22:52:59Z`, Pilot 33/33 at `22:53:01Z`, native C 33/33 at
`22:53:02Z`, and Rust golden/directed tests at `22:53:03Z` after that
metadata-only change. The timed core hashes did not change. The final
raw-golden comparison was additionally rerun at `2026-10-24T22:50:47Z`.

| Milestone | UTC |
|---|---|
| Start | 2026-10-24T22:39:28Z |
| Package checks, 33-test package | 2026-10-24T22:46:01Z |
| Pilot tests 33/33 | 2026-10-24T22:46:03Z |
| Native C tests 33/33 | 2026-10-24T22:46:04Z |
| 32 goldens | 2026-10-24T22:46:55Z |
| Dev corpus identical | 2026-10-24T22:48:44Z |
| Final bench | 2026-10-24T22:48:51Z |
| End | 2026-10-24T22:54:46Z |

[observed] Checked Laser source revision:
`sha256:a5848b34b9f4624d8b22809a394c1b299321b99febd7c81757c8fa969541087a`.
Core source SHA-256:

| File | SHA-256 |
|---|---|
| lexer.lsr | `8ddb6d84400de83ddd7b38fffa14108927f65d654f64d66b1b8004776a157178` |
| scan.lsr | `5d04197a682364f0ba92b02ef5d036b5d973e3d3f5947977f369de1d19400abb` |
| number.lsr | `736a87c87caaadc1bbbbb63f8758348441d524073e1b68af8042e35330f67a81` |
