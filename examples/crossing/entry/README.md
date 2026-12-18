# A public K entry with an authored Arm64 implementation

[LLP 0049.019.001](../../../llp/0049.019.001-public-machine-entry.rfc.md)
records the claim and its limits. This is an experimental build on
Apple silicon. Use the repository Lean checker, the pinned Lean 4
toolchain, Clang, llvm-objdump and llvm-ar. From the repository root
with a fresh destination, run

```sh
cargo build --offline -p laser-cli
target/debug/laser build examples/crossing/entry/deposit.lsrk \
    --release --prove-asm --machine-entry examples/crossing/entry/different.lsrm \
    --emit-abi /tmp/entry-demo --static-lib /tmp/entry-demo/lib.a --json
```

Link a client against the generated header or Rust bindings and
library. Repeat the command with a fresh destination and
`--require-linked-entries /path/to/client`. A build without a
linked comparison reports `"linked":null`. Inspect `selection.json`,
`selection.lean`, `object.txt` and the portable witness and verdict.
The executable must contain an unstripped strong external definition
and the complete selected interval at the declared alignment.
A successful comparison of a file alone cannot tell you which
definition a running program uses.

## Writing a procedure

The K source contains one public `@export_abi` function with
`facets no_gc` and `certify no_alloc`. Use u32 locals, assignments,
zero tests, reads and writes of the guarded first word,
`^`, `&`, `|`, `+%`, `-%` and return. Take u32 arguments and
immutable or edit u32 views. No contracts, imports or alternative
assembly bodies. All portable check sites must pass.

The machine file starts with `machine arm64 NAME abi align N:`.
Use a power of two from 4 through 64 bytes and list permitted
clobbers as x-registers. Start at `entry:`. Use x0 through x15,
with wN naming the low word. The accepted operations are

| Form | Meaning |
|---|---|
| `mov xD, #k` | Unsigned 16-bit literal |
| `add xD, xA, #k` or `sub xD, xA, #k` | Unsigned 12-bit immediate |
| `add`, `eor`, `orr` or `and` with three X registers | Arithmetic or bitwise data |
| `ldr wD, [xA]` and `str wD, [xA]` | First word of an authorized view, or the final output store |
| `cbz wA, label` and `cbnz wA, label` | Test low word |
| `b label` and `ret` | Forward transfer or status return |

Use forward labels only. Every instruction must be reachable,
every path must return, and the graph must fit 256 instructions
and 1,024 path steps counting shared tails on every predecessor.
The K body is limited to 256 statements. Lean has a separate
resource limit. Unsupported input, timeout, missing evidence or
mismatched words fail the request.

Use consecutive incoming registers. A scalar consumes one, a view
consumes a pointer and a 32-bit length, and the caller passes a
final u32 output address. All must fit x0 through x7. Use valid,
initialized, naturally aligned storage. Only immutable inputs may
overlap each other. All edits and the result must be disjoint
from every other argument's storage. The raw caller supplies
these guarantees. Pointer bits cannot become data or vice versa.
Only the low word of a scalar register is significant. Write
the result once, last among memory accesses and decisions, and
return status zero in x0. The machine and portable implementations
must agree on the ordered decisions, accesses, values and result.
Different register names, branch direction and shared tails are fine.

## Reproduce

Run `examples/crossing/entry/run`. The first line names the fresh
scratch directory. The script uses `CARGO_TARGET_DIR` when set.
It builds both schedules of `deposit` and the independent `mix`,
links the Rust client, checks all three definitions again, then
reads each live entry before executing cases. The client compares
Pilot, checked K and separately compiled optimized Rust. It also
sets nonzero high halves on incoming values and lengths for the
original deposit and mix. The executable with no arguments
runs the measurements. The safe Rust computation can inline.
The matched C-ABI Rust entry lives in a separate object.

Run `cargo test --offline -p laser-cli --test outcomes public_entry`
for the refusal cases with those tools present. The linked negative
fixtures never run. [Evidence](evidence.txt) includes the two
compiler snapshots, linked identities, refusal summaries and
disassembly. The [paired rows](timings.csv) record mix, varied
lengths, round, mode, nanoseconds for two million operations, and
checksum. Modes 0 through 3 are matched Rust, original K, rewritten
K (deposit only) and inline Rust. `results.py` reports medians and
a paired bootstrap interval. No application uses these entries.

The last stage checks a separate `merge` client with eight ABI
slots. It compares same-base, partially overlapping and disjoint
immutable inputs against Pilot and safe Rust while preserving an
exclusive destination. It is excluded from the timed client.

The control executable calls matched Rust, two identical copies
of the original K definition, and a seven-word K version at one
indirect call site. `control.csv` records mixed, round, mode,
nanoseconds and checksum. Run `python3 examples/crossing/entry/widths.py DIR`
once on the fresh directory printed by `run` to substitute the
four independent assembly peers, once in each layout. This emits
`widths.csv` with reversed order, XOR width, status width, mixed,
round, Rust nanoseconds and peer nanoseconds. The alternate
assembly peers are outside the K proof.
