# TC4 item 4 — checked schedule search

## What you built

[observed] Implemented `laser tile tune FILE --param NAME=V ... --search
NAME=v1,v2,... [--epochs N] [--runs N] [--instability FRACTION] --out schedule.json`
and `laser tile run --schedule schedule.json`. The shared library is
[`src/tune.rs`](src/tune.rs); the CLI only parses/dispatches. Search covers IR
parameters, MATMUL, THREADS, GEMV rows/unroll, and attention splits. It exhausts
the declared Cartesian space, lowers/checks every candidate, validates output
before timing, takes at least three reordered epochs, ranks pooled medians,
and excludes candidates above the predeclared epoch-spread limit (15% default).
There is no heuristic optimizer or change to a numerical envelope.

[observed] New modules contain the search engine, bounded resident Metal driver,
journal/replay format, ordered references and CPU tests. The driver measures
one checked single-dispatch or checked attention split/combine plan per command
buffer. JSONL retains every candidate, diagnostics, exact source/input/reference
hashes, envelopes, all samples, load/process snapshots and epoch lock records.
Schedule publication is atomic and never replaces prior evidence. Replay
re-lowers, rechecks, verifies code/dispatch/data/envelope/driver identities and
revalidates device output. `tune::load_checked(path)` provides the checked
schedule/program pair for tc-layer; its schema is documented in
[SEMANTICS.md](SEMANTICS.md#tc4-schedule-search-and-replay).

[observed] Removed the ad-hoc `tune_gemm` and `gemv_sweep` executables and moved
their ordered GEMM oracle into the shared library, preserving its interpreter
agreement tests. The explicit GEMV source formula in
[`q4_matvec_search.tile`](examples/q4_matvec_search.tile) reproduces the previous
27 mappings without inferred tile sizes. Updated GEMM/GEMV/attention reproduction
and semantics. Existing paired vendor/native harnesses remain baseline tools.
The only new Rust dependency is the workspace's zero-external-dependency
`laser-core`, reusing its JSON and SHA-256 implementations.

[observed] Governing context: [LLP 0000](../../llp/0000-fire.explainer.md),
[LLP 0010 §5.7.4–6](../../llp/0010-faster-than-rust-cpu-and-gpu.rfc.md#574-if-the-tile-compiler-is-built)
(current, Draft; foundation empty), repository rules/scope and style.
No new lowering, checker rule, gate or process tracker was added. Shared
compiler files have only module hooks; CLI hooks are additive. Work started
2026-10-28 08:51:57 UTC with an 11:51:57 UTC deadline. No network, sub-agents,
commits, pushes, stashes, clones or unrelated process termination were used.

## What was verified and how

[observed] Re-ran all four prefill GEMM and all four decode GEMV searches:
**216 candidates, 159 admitted, 11,925 retained device samples**. An additional
24-candidate attention search brings totals to **240 candidates, 13,725 samples**.
The independent journal audit passed. All nine selected schedules replayed and
revalidated. Every timing epoch held the shared GPU lock separately; the maximum
hold was **12.341 seconds**, with before/after loads and process snapshots.
All timing evidence is **unofficial (Studio B, shared)**.

[observed] [TILE-TUNE.md](../../bench/tile/TILE-TUNE.md) gives every selection
and disagreement against TILE-GEMM/TILE-GEMV. Three of four GEMMs agree;
gate/up's earlier 64×64 choice changes timing regime and is excluded. GEMV down
agrees. Q/o and k/v differ by only 0.62% and 1.05% from their previous choices
in the same new sample pool. Gate/up's old choice is unstable; only one of its
27 candidates survives the declared stability rule. Attention selects four
splits/256 threads; the previous eight-split case remains stable but slower.

[observed] CPU regressions exercise the real lowering/checker and comparator
with a fake device: a malformed final program fails TC3 without a device call;
a disagreeing candidate is journaled and never timed; a fast but unstable
candidate cannot win; post-timing disagreement retains samples and cannot win;
replay uses identical choices/evidence and rejects source, thread and output
corruption. Other tests cover exhaustive enumeration/reordering, minimum epochs,
exact JSON integers, and the fast GEMV oracle versus interpreter including padding.
Existing GEMM oracle/order regressions still pass. Tests need no Metal device.

[observed] `cargo build --workspace --offline` and the release CLI build passed.
Final `cargo test --workspace --offline --no-fail-fast` passed: **881 passed,
zero failed, three existing ignored tests**. The tile crate has **96 passing
tests**, including nine tuner regressions; ordinary runs skip opt-in GPU bodies.
[Workspace build](../../bench/tile/results/tc-tune/workspace-build.log),
[final tests](../../bench/tile/results/tc-tune/workspace-tests-final.log), and
[release build](../../bench/tile/results/tc-tune/release-build.log) retain output.

[observed] Additional final-binary device smoke searches passed for integer
vector addition, ragged bf16 GEMM and ragged attention (L=7, splits=3), each
with three locked timing epochs and a successful replay. Integer replay still
passed after deleting the original tile file, exercising embedded-source replay.
All nine main winner replays passed again with the final binary, and an edited
thread count was refused before device execution. Evidence:
[final replays](../../bench/tile/results/tc-tune/final-replays.log),
[changed-schedule refusal](../../bench/tile/results/tc-tune/replay-rejection.log),
[smoke cases](../../bench/tile/results/tc-tune/smoke-final/).

[observed] `cargo clippy -p laser-tile --all-targets --offline` completed with
five inherited warnings in attention_host.rs, lower.rs and gemv_tests.rs; no
new-module warnings remain. It is not claimed as a strict warnings-as-errors
pass. [Clippy output](../../bench/tile/results/tc-tune/clippy-final.log) retains
them. `git diff --check` and the staged whitespace check passed. With new
files staged, `npm run check` passed in **7.37 seconds**: all budgets, 22 caps
regressions, issue formatting, and LLP references/metadata (zero errors or
unchecked references). The [gate log](../../bench/tile/results/tc-tune/npm-check.log)
retains the result. Changes are staged and uncommitted for the orchestrator;
maintained source files are below the 1,500-line cap.

## What is open

[inferred] These are device-state-dependent standalone schedule selections, not
whole-layer optima or a renewed native/MLX/MPS performance bar. In particular,
26/27 gate/up GEMV schedules and 15/24 attention schedules fail the 15% stability
rule. That guard is a declared selection policy, not a confidence interval or
a universal stability guarantee. The consumer should search under its actual
layer inputs and conditioning; this lane does not claim a causal explanation
for the observed regimes, full-model token agreement or the §5.7.5 end-to-end bar.

[observed] TC3 retains its existing exact-checking budget: 33 GEMM candidates
are rejected with `E_CHECK_LIMIT` and 24 with `E_RESOURCE`, all before timing.
No checker limit or envelope was widened to admit them. Functional lowering,
vendor numeric behavior and the existing envelopes remain trusted. The CLI
currently generates deterministic synthetic inputs; external runtime inputs
and whole-layer host-plan tuning are later consumer integration work. No
LLP-corpus maintenance handoff is needed.
