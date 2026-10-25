# Lane C: scalar fragment lexer

[observed] The original lane-C record below is historical. The S2 integration
record at the end supersedes its stack-scratch and pending-IR statements.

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


## S2 integration — sc-fragint, 2026-10-24

[observed] Lane A's final schema/checker/interpreter/relation and lane B's
producer/CLI are integrated over this scalar lexer. The static checker now
removes placeholder parameter descriptors before accumulating call arguments,
retaining global constants. It still rejects actual duplicate buffer names,
mutable/shared aliases, and pool shadowing. A's original 112 cases plus five
integration regressions pass (117/117). Sources:
`validator/Validator/Showcase/FragmentV1Check.lean`, `FragmentV1Tests.lean`.

[observed] The producer always prints the final `Stmt.checkAccess` before
indexed assignment RHS preparation. Initial-schema detection/fallback is
removed. Missing semantic source files now fail extraction instead of emitting
`pending` fingerprints. All 18 functions / 19 modules elaborate against the
final `Config`, `entryStart`, `run` and `observeResult` helpers. Two clean
regenerations were byte-identical, and the checked-in snapshot matches them.
Sources: `crates/laser-native/src/fragment/control.rs`,
`crates/laser-cli/src/fragment.rs`, `fragment_verify.rs`, `fragment_runner.lean`.

[observed] `laser verify showcase/lexer/fragment --fragment` passed **28/28
projection ports** (72 lexer calls), including **40 benchmark calls / 1040
tokens**, and **32/32 goldens** through the actual IR interpreter and shared
`project`, byte for byte. Total: 60/60 test identities, 104/104 IR calls,
zero divergent, unknown, missing or refused test identities. Refusal fixtures
return normal lexical refusal observations. An additional direct comparison
matched all 104 IR observations to arm (b)'s raw spans/refusals/consumed.
Its `--spans` wrapper hides ntok on refusal; full ntok/nref/consumed agreement
is checked independently between IR and Pilot. Sources:
`/tmp/sc-fragint-verify.jsonl`, `/tmp/sc-fragint-ir-reference.log`; the runner,
input bytes, Pilot and IR observations remain in
`/var/folders/43/g10d3s6d5fqdg5_4nt4c9q7h0000gn/T/laser-fragment-30606-0/`.
The unchanged original suite separately passes 28/28 under Pilot.

[observed] The C adapter takes an explicit caller scratch pointer and byte
extent, checks 8-byte alignment and the 185,376-byte minimum, and partitions
it into two 5793-entry Level arrays. The five-argument Rust harness wrapper
supplies a per-thread static `Scratch`; `lex_with_scratch` also exposes explicit
caller ownership. `MaybeUninit` avoids clearing the region before lexing;
`lex_spans` still initializes roots and performs recovery copies in the call.
Allocation/growth counters and all descriptor-preservation checks remain
unchanged and passed every directed/golden/dev call. Concurrent threads have
separate storage; `RefCell` rejects reentry on one thread. Sources:
`bridge.c.in`, `src/lib.rs`. Package `build.rs` now runs a clean `laser fragment`
extraction of the complete closure before native compilation on every rebuild.

[inferred] Integration choices beyond the brief: retain global constants
while clearing static parameter placeholders; remove schema compatibility
switches now the final schema is available; fail closed on missing semantic
files; use per-thread static storage to keep the shared five-argument harness
and allow concurrent test callers; check scratch alignment/extent at the C
boundary; put the clean fragment check in the package build; copy only lane
C's existing 310 dev files into ignored `bench/raw/dev`, without reading the
sealed held-out split. No new dependency, blocker, tracker, or process gate.

[observed] Final verification commands (repository root unless noted;
`F=showcase/lexer/fragment`, `L=./target/debug/laser`). Cargo commands for
standalone comparison crates used `RUSTFLAGS='-C target-cpu=native'`.

| Command | Result |
|---|---|
| `cargo build -p laser-cli` | passed |
| `(cd validator && lake build Validator.Showcase.FragmentV1Tests)` | 117/117; original 112 retained |
| `L fragment F --entry lex_spans --contract lexer-v1 -o /tmp/sc-fragint-ir-first` and `-o /tmp/sc-fragint-ir-second`; `diff -qr` | both passed; 19 modules byte-identical, no pending markers |
| `L fragment F --entry lex_spans --contract lexer-v1 --check F/ir` | passed, zero differences |
| `L verify F --fragment` | 28/28 ports + 32/32 goldens; 104 calls; zero divergent/unknown |
| `python3 /tmp/sc-fragint-compare-ir.py` | 104/104 raw IR calls match arm (b); benchmark 40/1040 |
| `L check F` | zero errors/warnings |
| `L test F` | 33/33 Pilot (28 ports + five directed) |
| `L test F --target native --emitter c` | 33/33 |
| `L test ladder/02-lexer/laser` | unchanged original 28/28 Pilot |
| `cargo test --manifest-path F/Cargo.toml --release --lib -- --nocapture` | five passed, one dev-corpus test ignored; projected goldens 32/32, raw goldens 32/32 vs ladder Rust, 70 threshold literals, 70 adversarial, 11 recovery cases |
| `cargo build --manifest-path F/Cargo.toml --release --bins` | passed; clean fragment extraction included |
| `cargo build --manifest-path showcase/lexer/arm-b/Cargo.toml --release --bin lexer_arm_b` | passed |
| `node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-b/target/release/lexer_arm_b F/target/release/fragment-c` | 310 files, zero differing files/execution failures |
| `cargo test --manifest-path F/Cargo.toml --release --lib dev_identity_all_files -- --ignored --nocapture` | 310/310 vs ladder Rust; 309 accepted, one refused, zero mismatches |
| `cargo build --workspace` | passed |
| `cargo test --workspace` | 761 passed, zero failed, one ignored across 20 result summaries |
| `(cd validator && lake build)` | passed, 289 jobs; S1 and S2 modules included |
| `(cd validator && lake env lean Validator/Showcase/FragmentV1Lemmas.lean)` | all 11 printed lemma axiom sets within standard three; ten use only propext/Quot.sound, immutable_trans has none |
| `L fmt F/*.lsr --check`; `cargo fmt --manifest-path F/Cargo.toml -- --check`; targeted `rustfmt --edition 2024 --check` | passed |

| `npm run check` | passed; caps regressions 22/22, issues and 750 LLP references valid |
| `git diff --check` | passed |

[observed] Bring-up failures were confined to new test/harness code: a Lean
list lookup required Inhabited Function (removed), the new void caller was
expected to return rather than complete normally (corrected), and a strengthened
static-alias case had invalid multiline structure syntax (corrected). The first
whole `lake build` found that syntax error; the final whole build passes.
The optional raw-comparison script initially omitted the harness's `ref` prefix
and assumed the benchmark's input indices; it now uses the actual output format
and identifies the forty equal inputs. No source behavior or golden was changed
to satisfy these checks. All final commands above passed. No new timings were
claimed; the earlier lane-C performance table remains historical.

[observed] Snapshot provenance in `ir/Program.lean`:

| Item | SHA-256 |
|---|---|
| sourceRevision | `dd0c69d98d7548c05091d4d86e41f65caf8ddb939479c9924f4c183dd8bdd236` |
| semanticsHash | `a40bacb4d2eeb07efbffd7d5f8457b5f4ec0936471cbd0fb5470fc82a0d772e8` |
| relationHash | `2d4bc206f6aa1d7ab33a7d355bda165bcf49a3f51c96ea119ab406a2399be90d` |
| Program.lean bytes | `03bab12bce2b6f79c176a2921ebbc8904ba3137135d09cf8170145c5845c50df` |
| sorted per-module SHA-256 manifest | `fb02c3b1294f0b47e0185333341e937f67a5f2405f60900d2abf3eb9369950fb` |

[observed] The manifest is `/tmp/sc-fragint-ir-sha256.txt`; its rows use
`<hex>  <basename>\n`, sorted by basename. CLI package revision for the gate
is `sha256:4465b554f66c914a613f936f53a53160313c396db599e97cf7279a09a92471d2`;
the root's sourceRevision additionally includes canonical module path labels.

[inferred] **Remaining for freeze (lane E / orchestrator):** review the exact
regenerated 19-module scalar snapshot and record the accepted revision and
semantic/relation hashes; supply self-contained lane fallbacks and exact-term
kernel-checked bridge lemmas plus producer bridge data, or retain the explicit
`lanes unpinned` status. No bridge has been supplied, so no lane folding is
claimed. Record the port/entry clarifications in LLP 0002.003 before declaring
the stage frozen. S3 frameBytes remains an uninstantiated zero parameter;
there is no lowering, allocation, word/image, safety/termination proof or
performance claim in this integration. No S3 work was started. No commit,
staging, stash, checkout/reset, push, subagent, or remote command was used.

[observed] Milestone readings from `date -u`:

| Milestone | UTC |
|---|---|
| Start | 2026-10-24T23:53:09Z |
| Checker fix (117/117) | 2026-10-24T23:54:34Z |
| Regenerated snapshot (two identical generations/check) | 2026-10-24T23:54:34Z |
| Verify 28/28 | 2026-10-24T23:56:02Z |
| Goldens 32/32 | 2026-10-24T23:56:02Z |
| Adapter scratch (directed/dev checks complete) | 2026-10-24T23:56:50Z |
| End | 2026-10-24T23:59:58Z |

## S2 blind-review fix round 1 — sc-fragint, 2026-10-25 UTC

[observed] Both full reviews at `/private/tmp/claude-501/-Users-ccheever-projects-laser/6123a716-5582-4129-aec0-b3a9a29d1b20/scratchpad/reviews/s2-1.{sol,fable}.md`
were read. This round retains the integration's repeated-buffer checker fix
and addresses the twelve requested relation, semantics, producer and test items.
No S1, `validator/Validator/Lower/`, or UTF-8 proof file changed. No staging,
commit, stash, checkout/reset, push, subagent, clone, ssh or remote command was
used. New files remain untracked for the orchestrator to stage.

[observed] `FragmentV1Relation.lean` now separates `ProgramContract` from
`InputContract`; `Refines` requires the former positively as a conjunct. The
CLI generates `ir/ZContract.lean`, proving
`LaserFragment.program_contract : ProgramContract LaserFragment.program`
with `decide +kernel`. The first ordinary `decide` attempt ran 283.21 seconds,
then got stuck on the tactic-built Except equality instance. Direct constructor
cases remove that obstruction; kernel-only evaluation completed in 181.78s.
The final snapshot's independently imported theorem reports only `propext`
and `Quot.sound`. These shared-Studio-B proof times are not performance claims.

[observed] `MachineEntry` fixes memory on every entry region and initial
initialization to `entryInitialized`. Entry x0–x6 hold source, n, tokens,
capacity, refusals, scratch and private frames; return x0–x2 hold the three
counts. Adapters must prove entry coverage. Shared `observeChecked` reads
actual machine/IR memory and rejects count violations or any uninitialized
selected prefix byte. No adapter-defined observer or free entry predicate
remains. Sources: `FragmentV1Relation.lean`, `FRAGMENT-V1-INTERFACE.md`.

[observed] Break checks exit invariants; rank safety, nonnegativity and strict
decrease run only after admitted conditions. The source evidence is
`crates/laser-pilot/src/eval/expr.rs:422–433` (entry, condition, P63),
`:435–448` (normal/continue/break exits), `:869–900` (range element clauses
and exits), and `eval/specification.rs:8–35` (invariants/measures).
`LoopAnn` gains rank checks, additional ranks and iteration-only invariants;
explicit invariant statements retain range-body exit checks before increment.
Sources: `FragmentV1{,Exec,Check,Lemmas,Tests}.lean`.

[observed] The producer now sees implicit shorthand record reads before
argument hoisting, masks size complement, sign-extends the 54-bit i53 result
and preserves its range guard, preserves written range clauses beside generated
ones, and prints safe range increments. Large statement trees split into
ordered modules without altering record-field whitespace. The snapshot has
18 functions / 22 modules, largest 449 lines. Sources: native `fragment/*`.
The ordinary checker had forced all `!` operands to bool; sema now accepts
bool/integer operands, and native `lower.rs` emits checked integer XOR with
the appropriate mask so the C comparison path runs the same directed source.
Pilot's signed complement is `!0:i53 = -1`; the unsigned size result is
9007199254740991 (`eval/expr.rs:319–329`).

[inferred] (orchestrator) Choices beyond the brief: require entry coverage
in addition to pinning; reserve x6 for the already-declared private frame
region; make ProgramContract a Refines conjunct; represent supplementary
rank/iteration checks explicitly; use a hidden range cursor so source index
clauses retain Pilot timing; use separate dependency-ordered statement modules;
extract scalar directed assertions as their own test root, with only empty
borrowed input prepared by the host; run threshold strings through the full
lexer. The scalar root stays outside the frozen lexer closure. The opt-in
producer test requires Lean, so ordinary Rust tests leave it ignored and this
round runs it explicitly. No dependency or process gate was added.

[observed] Verification commands from repository root (`L=./target/debug/laser`,
`F=showcase/lexer/fragment`); standalone Cargo commands use
`RUSTFLAGS='-C target-cpu=native'`:

| Command | Result |
|---|---|
| `cargo build -p laser-cli` | passed |
| `cargo test -p laser-native fragment -- --nocapture` | 15 passed, one opt-in Lean test ignored |
| `cargo test -p laser-native kernel_checks_extracted_review_regressions_and_large_modules -- --ignored --nocapture` | passed in 11.60s: thirteen extracted examples kernel-checked; a 600-assignment module-splitting stress case elaborated/executed |
| `cargo test -p laser-cli fragment -- --nocapture` | eight passed, including six compare/same_observation tests |
| `(cd validator && lake build Validator.Showcase.FragmentV1Tests)` | 143/143, including 26 additional regressions also proved by kernel decide |
| `python3 /private/tmp/sc-fragint-contract-check.py` | initial ordinary decide failed after 283.21s at a nonreducing equality instance; corrected |
| `python3 /private/tmp/sc-fragint-compile.py /private/tmp/sc-fragint-fix-ir2` | all 22 modules passed; positive contract kernel evaluation 181.78s |
| `L fragment F --entry lex_spans --contract lexer-v1 -o /private/tmp/sc-fragint-fix-final-ir` | 18 functions / 22 modules |
| same extraction to `/private/tmp/sc-fragint-fix-repeat-ir`; `diff -qr` | byte-identical |
| `L fragment F --entry lex_spans --contract lexer-v1 --check F/ir` | passed, no differences |
| `L check F` | zero errors/warnings |
| `L test F` | 33/33 Pilot |
| `L test F --target native --emitter c` | 33/33 |
| `L test ladder/02-lexer/laser` | unchanged original 28/28 |
| `cargo test --manifest-path F/Cargo.toml --release --lib -- --nocapture` | five passed, one dev test ignored; projected/raw goldens 32/32 each; threshold/adversarial/recovery cases passed |
| `cargo build --manifest-path F/Cargo.toml --release --bins` | passed, clean fragment extraction included |
| `cargo build --manifest-path showcase/lexer/arm-b/Cargo.toml --release --bin lexer_arm_b` | passed |
| `node showcase/lexer/bench/same-spans.mjs showcase/lexer/arm-b/target/release/lexer_arm_b F/target/release/fragment-c` | 310 files, zero differences, zero execution failures |
| `cargo test --manifest-path F/Cargo.toml --release --lib dev_identity_all_files -- --ignored --nocapture` | 310/310 vs ladder Rust, 309 accepted, one refused |
| `cargo test --workspace` | 768 passed, zero failed, two ignored across 20 result summaries; the new ignored producer test was run separately above |
| `(cd validator && lake build)` | passed, 289 jobs |
| `(cd validator && lake env lean Validator/Showcase/FragmentV1Lemmas.lean)` | all 11 printed axiom sets within the standard three |
| imported `ZContract` and `FragmentV1Tests`, `#print axioms` | program_contract and review_regressions use only propext/Quot.sound |
| `L fmt F/*.lsr --check`; `cargo fmt --manifest-path F/Cargo.toml -- --check`; targeted `rustfmt --edition 2024 --check` | passed |
| `npm run check` | passed, caps 22/22; reference/metadata and issue validation passed; sees tracked files only |
| `git diff --check` | passed |

[observed] Bring-up failures were corrected before the final commands: one
initial script used the wrong working directory; an equality Decidable
instance built through simp did not reduce; new LoopAnn positional constructors
needed all seven fields; a new static-check arm needed do; a multiline Lean
record field needed its expression kept together; two fixture frames did not
initialize their invariant local / used the wrong entry buffer permission;
source integer complement exposed the existing bool-only checker; module
chunk names initially sorted after their importer. Small Rust builds also
caught two remaining calls to the removed free sequence printer. The initial
whole-kernel counterexample proof correctly rejected the erroneous fixtures;
the corrected 26-case theorem and every final check passed. A read-only process
listing diagnostic was unavailable in the sandbox; no process was killed.

[observed] Final gate: `L verify F --fragment` passed **65/65 identities**,
zero divergent/unknown: 28 ports, five directed, 32 goldens; **119 checked
runs** (118 lexer observations plus one scalar-assertion root). Directed
identities made 2 Unicode/recovery, 2 attribute, 3 template, 7 threshold calls
and one scalar run. `python3 /private/tmp/sc-fragint-fix-compare-ir.py` matched
all **118/118 raw lexer observations** against arm (b), benchmark 40 calls /
1040 tokens. The reference wrapper hides ntok on refusal; the gate checks
all three counts against Pilot independently. Logs:
`/private/tmp/sc-fragint-fix-verify.jsonl`, `sc-fragint-fix-ir-reference.log`;
the gate's exact modules, inputs, Pilot/IR JSONL and checked ZContract.olean
are under `/var/folders/43/g10d3s6d5fqdg5_4nt4c9q7h0000gn/T/laser-fragment-66674-0/`.
The final contract kernel phase took about 182 seconds; the complete gate,
including directed execution, ran asynchronously.

[observed] Final snapshot hashes (`ir/Program.lean`, and the sorted
`<hex>  <basename>\n` manifest `/private/tmp/sc-fragint-fix-ir-sha256.txt`):

| Item | SHA-256 |
|---|---|
| sourceRevision | `b2d5c6a2800a98e5f37c52017abcf59124b2ccf6327225edcc30e9d2a6244b40` |
| semanticsHash | `8185a9d881ca27a138f1dafffba8d9cf01d7d9df4cd2a056dbad32fa686d0cf0` |
| relationHash | `05b85157170539fa1ed8640f60bc726eb4fd0e8ca1054e915cb327117595c79d` |
| Program.lean bytes | `e6810cb7bafab17e49e86ac4de48926be770e328e26d3479e9ca60271d929263` |
| per-module manifest | `68368be484088e6fae48073ad16873fa3dfa5505ec0a37ccdb7bbae643ad963f` |

[observed] Changed files: S2 schema/checker/execution/relation/lemmas/tests and
interface; native fragment control/expression/numeric/printer/walker/tests;
sema unary checking and ordinary native lower.rs; CLI generation/runner/verify;
directed source; FRAGMENT.md; this record; regenerated IR. Added CLI files:
`fragment_contract.lean`, `fragment_directed.rs`, `fragment_compare_tests.rs`.
The snapshot replaces F0016/F0017 with P0000/Z split modules and adds
ZContract.lean; other generated function IDs update because the checked source
now contains the extracted directed helper. No source core algorithm changed.

[observed] All twelve requested fixes and final gates are complete. No S3
proof or freeze acceptance is claimed. Existing remaining program work is
review/acceptance of the new exact snapshot, the pending third review, lane
bridges (still explicitly unpinned), and S3's frame footprint/backend/word
proofs. No new unresolved implementation problem was found in this round.

[observed] Milestone readings from `date -u` (relation/semantics completion
acknowledged together after the positive contract proof):

| Milestone | UTC |
|---|---|
| Start | 2026-10-25T00:26:05Z |
| Relation items | 2026-10-25T00:36:45Z |
| Semantics items | 2026-10-25T00:36:45Z |
| Producer items | 2026-10-25T00:37:57Z |
| Tests | 2026-10-25T00:37:57Z |
| Additional three edge regressions | 2026-10-25T00:40:08Z |
| Gate | 2026-10-25T00:43:43Z |
| End | 2026-10-25T00:44:35Z |

[observed] The final post-documentation `npm run check` passed in 3.97s
(caps regression 22/22; 828 LLP references, zero errors/unchecked); final
`git diff --check` passed. Protected S1/Lower/UTF-8 paths are unchanged.
