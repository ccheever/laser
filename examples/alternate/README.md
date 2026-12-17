# Try the independent language experiment

[LLP 0049](../../llp/0049-clean-slate.research.md) gives the question,
evidence and limits. [Tide](tide/README.md) is the frozen submission.
It builds and checks native programs without Laser. The surrounding
files are the evaluation, including two new authors' attempts on frozen
tools. No compiler is installed and no application selects Tide.

Start in the repository root on Darwin Arm64 with the Apple command line
tools and Python 3.9 or later. To see the same source with two schedules,
compare the two listings of the reverse pass.

```sh
cd examples/alternate/tide
python3 -B test.py
python3 -B tide.py inspect suite.tide --only carry
python3 -B tide.py inspect alternate.tide --only carry
```

The [requested instructions](tide/carry.lock) are part of the second
program. The source names a block. A proposed replacement must preserve
the register and memory effects of the original at its boundary.
The [decoder lock](carried.lock) shows the cost of pinning a value across
iterations. The [x9 attempt](refused/x9.lock) failed.

## Replay against K

Use the reference code at `2173f85ce4707816e141062bb21251d0900de184`
with this experiment added. The recorded machine was an Apple M5 Ultra,
macOS 27.2.1, Python 3.9.6, Homebrew LLVM 22.1.8, Rust 1.97.0 for
Laser, Rust 1.99.1 for the harness and Lean 4.36.0. Use the same
compiler tools for the pinned K symbol. A changed Clang schedule can
legitimately fail its exact word check.

From the repository root, with those toolchains available, run

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
(cd lean/LaserCheck && lake build)
cargo build --release --bin laser
python3 -B examples/alternate/experiment.py
python3 -B examples/alternate/experiment.py --costs --pairs 15 > /tmp/tide-pairs-$$.csv
```

Set `LASER` to the absolute binary path if using another target directory.
The driver works in temporary directories. It checks the three task
hashes and the SHA-256 of `source.py`, `machine.py`, `tide.py`
concatenated in that order. The submission digest is
`5eb7cca68d48d2eaa1cc21641ab70b9835fa79371dda1e64d66a6697dd7b2830`.
The driver expects refusals in [refused/](refused/). Those files
are evidence. The example programs use live buffers provided by the
caller and require its exclusivity guarantees.

* [trial.rs](trial.rs) checks native results and edits before timing.
  It uses the public K `run` and its helper from
  [carry.lsrk](../ibex3/bytecode/carry.lsrk) up to `const NONE`.
  One variant uses `--portable-blocks`. Another uses `--prove-asm`
  on the SIMD step and decoder XOR. A third uses [compact K](compact.lsrk).
  The actual composition and solver trials are separate from timing.
* [graph.rs](graph.rs) reuses [176 established graph cases](../ibex3/bytecode/pass_trials.py)
  and checks the pass limit against a third implementation.
  The K solver uses its ordinary portable path. The three Tide solver
  attempts do not compile. No surrogate solver is substituted.
* `--costs` builds the same three tasks before adding the K-only caller.
  It rebuilds without changing source, then changes the window mismatch
  result from zero to three. It never runs the changed result.
  K requires a new ABI directory each time. Output sizes include
  K's C, headers, bindings, archives and evidence or Tide's stamped
  object. The driver measures each command with Darwin `time -l`.
* [times.csv](times.csv) contains the original measurements. Each
  variant, order and process identifies a paired sample. The `repeat`
  arm calls the identical Rust function again. Each arm occupies
  each slot once after a warm round. `total_ns / calls` includes the
  indirect call, input checks, adapters, return handling and output stores.
  K uses status plus an out pointer. Tide returns the result in a
  register. Rust takes native slices. Equal foreign ABI overhead is
  not assumed. Use the following command to summarize without rebuilding.

```sh
python3 -B examples/alternate/experiment.py --summary examples/alternate/times.csv
```
