# Stable nonzero compaction

[Experiment and limits](../../../llp/0049.007-independent-cursors.research.md#trial).
On Darwin Arm64 use the repository Lean toolchain, LLVM 22 bin
directory on PATH and Rust 1.99.1. The timing comparison also
requires CSSC. From the repository root, with a fresh build
directory or the matching CARGO_TARGET_DIR, run

```sh
(cd lean/LaserCheck && lake build laser-lean-check LaserCheck.BlockTransfer)
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo build -p laser-cli
export LASER="${CARGO_TARGET_DIR:-$PWD/target}/debug/laser"
cargo test -p laser-cli --test outcomes linked_values::compact:: -- --ignored
cd examples/crossing/compact
python3 -B compare.py 30 --inspect > /tmp/compact.csv 2> /tmp/compact-assembly.txt
python3 -B compare.py --report /tmp/compact.csv
```

The report gives link order, length, survivor rate in eighths,
competitor, median ns per call, paired median time ratio of
direct K to that competitor, and lower and upper interval.
The archived CSV contains integer nanoseconds per batch sum.
The duplicate arm calls the same entry at a different rank.
The output from `--inspect` includes all linked instructions,
including Rust's cold path. Only the three K entries are
compared word for word against the requested instructions.

The independent K author supplied the two K spellings and
all listings. The published assembly came from the separate
assembly author. To reproduce the original refusal of both
spellings use the compiler at `bd95539bf` with
`query region ne.lsrk compact.lsrm --value-input` and
`query region compact.lsrk compact.lsrm --value-input`.
The normal K checker already accepted both.

| Negative listing or option | Expected reason |
|---|---|
| `conflict.lsrm` | word and address both in x2 |
| `memory_proc.lsrm` | store in a register-only procedure |
| `w.lsrm` | W decrement outside the vocabulary |
| `pointer_diff.lsrm` | register subtraction where an immediate is required |
| `--place-arm64=compact --listing` | unsupported initialization |
| `copied.lsrm`, `one_copy.lsrm` | exact image credit check refuses base reuse |

Use `query region compact.lsrk LISTING` for the first four.
Use `test-region compact.lsrk LISTING --replay oracle.cases --caller run_compact --exact-body --json`
for the last two. Generate `oracle.cases` by compiling and running
`oracle.rs` without the `bench` configuration. A diagnostic is
expected. An experimental theorem cannot override this refusal.
