# Five starts beside Laser K

Read the [comparison and decision](../../llp/0049.000-five-starts.research.md).
The [brief](brief.md) and [five starting points](directions.md) precede
implementation. The comparison uses these independent prototypes.

| Start | Original guide | Four public programs | Second attempt |
|---|---|---|---|
| Direct machine code | [Tide II](tide2/README.md) | [source](tide2/public.src) | [truth tables](revision/tide2/revision.md) |
| Values first | [Relation](values/README.md) | [source](values/public.src) | [one operation per helper](revision/values/revision.md) |
| Typed assembly first | [Loom](assembly/README.md) | [source](assembly/public.src) | [logical instructions in order](revision/assembly/revision.md) |
| Executable specification | [Rill](spec/README.md) | [source](spec/public.src) | [primitive checks and editable views](revision/spec/revision.md) |
| Unconstrained | [Sprig](open/README.md) | [source](open/public.src) | [labels on logical instructions](revision/open/revision.md) |

Each original directory contains the designer's code, examples, tests,
claims and critique of K. References to brief.md mean the shared file
above. The designer's measurements use separate local controls.
For cross-language conclusions use the common measurements below.

Fresh authors added extra.src, refused-split.src, split.src and user.md
after the first freeze. Revision directories contain a zero-context
patch against the original, additional source, and the designer's
prediction and findings. After the second freeze another fresh author
added partition.src, overlap.src and partition-user.md. Author notes
describe compilation only. The common evaluator checks execution.
Every valid host cut is a u32. The prototypes require the host to
widen it to u64, then mask on entry. The K bridge narrows it again.

## Reproduce

The measured host was an Apple M5 Ultra running macOS 27.2.1 with
Python 3.9.6, Homebrew LLVM and LLD 22, Xcode command line tools,
Rust 1.99.1 and the repository's Lean toolchain. Use the K source
revision in the research note. From the repository root run

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
(cd lean/LaserCheck && lake build)
cargo build --release --bin laser
cd examples/starts
python3 -B inventory.py | diff - inventory.csv
python3 -B replay.py --faults
python3 -B replay.py --revised --faults
python3 -B k_emission.py
```

The current replay includes [K partition](partition.lsrk) in the
positive control and rejects a one-word overlap. The frozen
[K comparison](../../llp/0049.000-five-starts.research.md#decision)
predates [disjoint loans](../../llp/0049.001-split-loans.rfc.md).
For the original refusal and control archive use the replay scripts
at `b3e25c692` with the original compiler.

Set LASER to an absolute executable path to use a separate K build.
Pass one or more directory names, such as `--revised spec tide2`,
to restrict a replay. The driver uses disposable copies, compiles
fresh objects and checks linked programs before testing them.
The intentionally incorrect translations, changed words, and modified
calls are inspected only. The overlap programs pass a single valid
edit to a checked entry and exercise explicit runtime guards.
The K emission control builds a private copy of the pinned sources
from git and disassembles its static libraries. It never links them
to a driver or runs them. The regular build stays untouched.

For an interactive second-round copy, run the following from this
directory, substituting a design name for spec if desired.

```sh
trial=$(mktemp -d)
python3 -B -c 'import sys,replay; replay.overlay(replay.HERE/"spec", replay.Path(sys.argv[1]))' "$trial"
(cd "$trial/spec" && python3 -B test.py)
```

## Measurements

[Raw first run](times.csv) and [raw revision](revised.csv) store elapsed
nanoseconds and call counts per process and arm. The independent
[oracle](cases.py) and [C driver](driver.c) check returns and every
buffer, including guards, with the same inputs for the [controls](controls/notes.md).
The solver uses a 256-bit Python integer for each row. It reads current
successors, snapshots both old columns for convergence and checks all
geometry before writing.

```sh
python3 -B replay.py --summary times.csv
python3 -B replay.py --summary revised.csv
python3 -B replay.py --pairs 15 > "$trial/first.csv"
python3 -B replay.py --revised --pairs 15 > "$trial/second.csv"
```

Summary columns are design, link order, workload, median ns/call,
then four paired ratios with bootstrap 95% intervals. The ratios
are entrant/K, entrant/Rust, entrant/assembly and repeat/K.
The last compares the same K pointer at two call positions.
The [full table](measurements.md) includes both orders. The
[inventory](inventory.csv) hashes the compiler and checker modules
in filename order followed by public.src and bad.src, with each
filename and content NUL-terminated. Tool lines count physical
lines of these Python modules, including comments. The count
excludes tests, benchmarks and external tools. Surface tokens
include punctuation, assembly and declarations, excluding full-line
comments. Neither count prices delegated work or proof strength.
