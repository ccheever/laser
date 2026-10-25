# S4 experimental images

[inferred] This directory implements the bounded measurement assignment in
[SEARCH.md](../../../SEARCH.md), under
[LLP 0002.003 §11.5](../../../../llp/0002.003-validated-native-backend.rfc.md#115-for-ccheever).
Every candidate is **unverified**. No prototype produces a literal receipt.

[observed] The independent Cargo crate requires `EXPERIMENT_ASM` explicitly.
It assembles that image, uses arm (d)'s register ABI, uninitialized private
storage and common harness, and labels stderr/output as experimental. The
default arm (d) crate and Lean compiler do not import anything here. Runtime
reports bind the executable and complete loaded image with SHA-256. These
digests identify measurements; they authenticate no theorem.

[observed] All generated images, disassemblies, counters, stress files and
measurement logs live in ignored `raw/`. The only dependency is the existing
`lexer_common` path crate. The crate has its own empty `[workspace]` table.

## Reproduction

[observed] Commands below run from the repository root on macOS Arm64. Prepare
only the existing `bench/raw/dev/` split and `bench/raw/dev-accepted.cat`; the
scripts never discover held-out inputs. Do not regenerate the corpus.

```sh
mkdir -p showcase/lexer/arm-d/experiments/raw/bins
RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-b/Cargo.toml
LASER_CLI="$PWD/target/debug/laser" RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-c/Cargo.toml
# The real arm-d build runs its existing Lean receipt hook, separately from experiments.
RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-d/Cargo.toml
cp showcase/lexer/arm-b/target/release/lexer_arm_b showcase/lexer/arm-d/experiments/raw/bins/arm-b
cp showcase/lexer/arm-c/target/release/arm-c-O3 showcase/lexer/arm-d/experiments/raw/bins/arm-c
cp showcase/lexer/arm-d/target/release/arm-d showcase/lexer/arm-d/experiments/raw/bins/arm-d-proved
python3 showcase/lexer/arm-d/experiments/run.py build
python3 showcase/lexer/arm-d/experiments/run.py verify
python3 showcase/lexer/arm-d/experiments/run.py bench --rounds 9 --iters 50
python3 showcase/lexer/arm-d/experiments/analysis.py showcase/lexer/arm-d/experiments/raw/final-timing.jsonl
```

[observed] `run.py build` runs one Lean process at a time, only `lake env lean
--run` on the external fragment experiment. It never cleans or performs a full
Lake build. `verify` checks all 310 dev files, the accepted concatenation and
32 goldens for each candidate. `bench` uses the repository's rotating driver,
explicit `--unofficial`, five warmups, and the unchanged common timed boundary.

## Candidates and profiling

[observed] `image.py` decodes the pinned words with the SDK disassembler and
labels every original PC so branches and the pool can move. Function entries
are identified by the unique saved-link slot in each compiled function frame.
It checks the entire code-word count. Its modes are unmodified image, basic
block counters, home-zeroing removal, eight-byte private homes, and the last
two together. The width experiment affects private scalar homes only.

[observed] `optimize.py` adds call liveness/clobber filtering, leaf link
elision, straight-line value forwarding, dead recipe elimination, constant
operands and branch threading. `promote.py` colors private-slot live ranges
against physical-register interference, excluding indirect/address-taken
homes, and spills promoted values live across calls. `postopt.py` cleans up
the resulting register copies. These prototypes are not allocation checkers
and do not satisfy the existing nonsharing allocation certificate.

[observed] `FragmentRewrite.lean` constructs two changed fragment programs:
`fragment` substitutes 101 literal-only temporaries in `scan_line`; `ranges`
assumes the eight conversion-range Booleans in `scan_line`/`emit` are true.
Both validate and compile with the existing compiler, without a refinement
proof against the frozen IR. The latter assumption needs the explicit proof
identified in SEARCH.md before acceptance. Neither writes frozen IR files.

[observed] `splice.py` inserts the exact 84-word S1 step behind `ident_end`.
It uses a dummy record, clamps the cursor to the original limit and falls
back to the original body for non-letter/non-underscore starts. It preserves
the host's v8–v15 in the callee's private frame, leaves SP constant, and
restores x6/x30. The primitive is proved; this bridge and the resulting lexer
are unverified. It is deliberately a first splice: the ordinary `emit` still
runs, and the primitive's record is discarded.
`check_splice.py BINARY...` independently compares each linked primitive extent
with every original Lean word; this still does not prove the bridge.

[observed] For the baseline instruction count and PC profile:

```sh
python3 showcase/lexer/arm-d/experiments/image.py count
EXPERIMENT_ASM="$PWD/showcase/lexer/arm-d/experiments/raw/count.s" RUSTFLAGS='-C target-cpu=native' cargo build --release --manifest-path showcase/lexer/arm-d/experiments/Cargo.toml
showcase/lexer/arm-d/experiments/target/release/arm-d-experiment --counts showcase/lexer/bench/raw/dev-accepted.cat > showcase/lexer/arm-d/experiments/raw/block-counts.txt
showcase/lexer/arm-d/experiments/raw/bins/baseline --profile showcase/lexer/bench/raw/dev-accepted.cat > showcase/lexer/arm-d/experiments/raw/pc-samples.txt
python3 showcase/lexer/arm-d/experiments/analysis.py
python3 showcase/lexer/arm-d/experiments/analysis.py --static
(cd validator && LEAN_NUM_THREADS=1 lake env lean --run ../showcase/lexer/arm-d/experiments/Offsets.lean)
```

[observed] `analysis.py --static` disassembles the two baseline executables
and counts their lexing bodies/helpers, excluding harness/runtime code.
`Offsets.lean` independently exports the original compiler's function labels.

[observed] `profiler.c` samples its own task's main thread every nominal
100 µs using Mach thread suspend/get-state/resume, without `task_for_pid` or
root. The worker owns its context; there is no signal handler or mutable
global profiler. Profiled runs are never timing results. Sampling can bias
stalls and interacts with scheduling, so its shares are PC occupancy, not
causal cycle attribution.

[observed] `instrument.py MODE` instruments a generated scalar image after
register promotion, preserving x7/x8 and flags. Build `raw/MODE-count.s`, run
`--counts` into `raw/MODE-counts.txt`, then run `instrument.py MODE
--summarize`. It reports executed original instructions, excluding probes.
S1 splices are also supported: the counter descriptor is retained outside
x6, and the appended primitive has its own interval. Instrumented images never
enter timing.

[observed] `adversarial.py` generates 425 deterministic UTF-8 cases under
`raw/adversarial/dev/`. Compare them with `same-spans.mjs --corpus
showcase/lexer/arm-d/experiments/raw/adversarial`. These are additional public
stress cases and have no relation to the sealed corpus.

## Shape checkpoint

[observed] [SHAPE.md](SHAPE.md) records six separate IR constructions through
base, combined and postopt, with two interleaved sessions and instruction
counts. After the baseline build/copy commands above, run from the repo root:

```sh
python3 showcase/lexer/arm-d/experiments/shape.py export
python3 showcase/lexer/arm-d/experiments/shape.py build
python3 showcase/lexer/arm-d/experiments/shape.py controls
python3 showcase/lexer/arm-d/experiments/shape.py verify
python3 showcase/lexer/arm-d/experiments/shape.py bench --session 1
python3 showcase/lexer/arm-d/experiments/shape.py bench --session 2
python3 showcase/lexer/arm-d/experiments/shape.py counts
python3 showcase/lexer/arm-d/experiments/shape_summary.py
```

[observed] `ShapeRewrite.lean` exports validated IR, assembly and exact frame
metadata under `raw/`. The experimental harness's optional
`EXPERIMENT_FRAME_BYTES` follows those frames; its default remains 25,904.
`instrument.py` now retains its counter pointer on an instrument-only stack
cell, so it also supports the S1 splice. Counter images preserve original
registers/flags, pass equality separately and are never timing inputs.
