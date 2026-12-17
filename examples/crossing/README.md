# Do the register choices survive a new problem?

Read the [six-way comparison](../../llp/0049.000-five-starts.research.md#six-languages-on-new-programs)
and the [K regression](../../llp/0047.010.003-register-placements.rfc.md#two-live-values).
These are disposable language experiments on Darwin Arm64. No application
uses them. Each directory contains the attempts of a fresh author given
the same [two-state loop](brief.md). The [paired task](paired.md) followed
both the independent placement work and the changes to loan handling.

| Directory | First version | Additional work |
|---|---|---|
| [tide](tide/author.md) | [Tide](../alternate/tide) | [Separate transfer](tide/user.md) |
| [tide2](tide2/author.md) | [Tide II](../starts/tide2) | Direct machine code |
| [values](values/author.md) | [Relation](../starts/values) | Values first |
| [assembly](assembly/author.md) | [Loom](../starts/assembly) | Typed assembly first |
| [spec](spec/author.md) | [Rill](../starts/spec) | [Several live pins](spec/second.md), [fresh author](spec/fresh/learner.md) |
| [open](open/author.md) | [Sprig](../starts/open) | [Pins around calls](open/second.md), [fresh author](open/fresh/learner.md) |

## Replay

Use the [same toolchains](../starts/README.md#reproduce). The independent
five-start runs used `2173f85ce`. The additional K control here used
`11c6b057f`. The region tests with `--k` need the later correction in
this change. The solver source and first five submissions stay frozen.
Prepare the 749-case `$work/all.cases` file with the [Ibex3 replay
instructions](../ibex3/bytecode/commit.md#reproduce) at Ibex3 `3b2d0647`.
Start at the Laser root. Absolute paths are important.

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
(cd lean/LaserCheck && lake build)
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo build --release --offline --bin laser
export LASER="$PWD/target/release/laser"
cat "$work/all.cases" examples/ibex3/bytecode/commit.cases > "$work/all765"
cd examples/crossing
python3 -B replay.py --k --second --cases "$work/all765"
python3 -B combined.py
python3 -B shared.py > "$work/shared.csv"
```

Without Ibex3, omit `--cases`. The Rust generator supplies 3,288
cases independently. Each available loop must pass the linked checker
and return both the expected status and every expected word, with
nonzero guard words on both sides. The driver rejects missing entries.
A rejected placement can mean an unsupported spelling, an unsupported
register bank or a collision. See each author report for the distinction.

`--second` applies each `second.patch` to a disposable **original**
compiler, adds its focused tests, and repeats the trials. `combined.py`
applies the same placement changes on top of the [loan and checker
revisions](../starts/revision). It exercises six linked versions of
the paired task, checks call destinations by address and inspects the
two exchanged Sprig assignments, then exercises the partition controls
and the public suite. The source and machine correspondence tests use
isolated copies. Read the checker verdicts in stderr. An accepted
injected error is a **finding**. No altered binary is executed.
Matching rebuilds alone do not prove the algorithm.

The later [split experiment](splits/README.md) runs the original K
caller against a linked private helper and a Rust oracle. The current
`--k` replay expects that caller to pass and an overlap to fail.
For the earlier ownership refusal use the script and K at `b3e25c692`.

## Time the solver

```sh
python3 -B replay.py --cases "$work/all765" --pairs 13 > "$work/base.csv"
python3 -B replay.py --cases "$work/all765" --tuned --pairs 17 > "$work/tuned.csv"
python3 -B replay.py --cases "$work/all765" --tuned --matched --pairs 17 > "$work/matched.csv"
for result in times tuned matched
do
    python3 -B replay.py --summary "$result.csv"
done
python3 -B ../starts/replay.py --summary shared.csv
```

The inputs have SHA-256
`8ce67c68995fef8ed8f627935c2efc3e3661b8bc353e8536740a946c3b841439`.
The [batch driver](driver.c) checks all 765 status and buffer results
before timing, including the untouched portions of six columns.
For each function in Mini (lines 47–325) and Dashboard (326–521), it
selects the complete call with a limit strictly above a positive answer.
Both output columns start at zero. Each measurement repeats all 66 or
47 calls 12 times per rotation, including reset, validation and ABI
overhead. Five measured rotations follow a warm-up. The output check
after each rotation is outside the clock. A process contributes one
paired total in nanoseconds per application. Entrant order varies by
process and the five call positions rotate within it. The link order
reverses the four library inputs. K and repeat call the same function.

The [first run](times.csv) uses the submitted public entries.
[Sprig tuning](tuned.csv) replaces only the solver with
[adjacent.src](open/adjacent.src) in a copy. The [matched run](matched.csv)
also applies [the Rust patch](matched.patch) to the independent NEON
control. Solver summary columns after the application name give
entrant/K, entrant/Rust, entrant/assembly, repeat/K and K/Rust.
Intervals are percentile bounds from 4,000 resamples of process
ratios using their median. [Shared results](shared.csv) follow the
[other driver's units and columns](../starts/README.md#measurements).
Tide runs its locked reverse pass there. It has no solver.
These hot calls exclude graph construction and consumption. The large
case arrays belong to the evaluator. The implementations use borrowed
buffers. The existing [cost samples](../starts/costs.txt) refer to
their original programs. No claim about total application storage or
time follows from this run.
