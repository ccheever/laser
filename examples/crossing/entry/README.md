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

Try [the extracted version](deposit-inline.lsrm) in the same command
with a fresh destination. The caller passes `empty` as a label to
`read`. Empty input jumps directly to the existing failure path.
Only fallthrough executes the load. The
[linked test](tests.rs) checks the same words against a client
built from the original flat version and rejects a reversed guard.

Link a client against the generated header or Rust bindings and
library. Repeat the command with a fresh destination and
`--require-linked-entries /path/to/client`. A build without a
linked comparison reports `"linked":null`. Inspect `selection.json`,
`selection.lean`, `object.txt` and the portable witness and verdict.
The executable must contain an unstripped strong external definition
and the complete selected interval at the declared alignment.
A successful comparison of a file alone cannot tell you which
definition a running program uses.

The [caller experiment](flow/README.md) joins independently selected
entries across branches and distinct edit buffers. It checks a model
of the caller and tests the linked executable separately.

For [calls within a selected loop](visit/README.md), declare the physical
word convention of each private procedure with `proc`. This path checks
the public body and its local callees in one selected interval. Two
views remain live across each call. For a loop with two conditional
updates from one predicate and pointer movement on the load or
store, see [Mark](effects/README.md).

## Writing a procedure

For a full counted range see [selected loops](loops/README.md).
[Consecutive passes](loops/README.md#hand-the-same-view-to-another-loop)
can reuse the edited view and return a two-word record.
That path adds an explicit `iterate` header, scaled indexed
word accesses, split sums and unsigned guards for grouped visits.
[Counted selects](loops/README.md#schedule-loads-before-pure-choices)
can also carry a conditional value through later arithmetic and
ordered stores. [Counted vector loops](loops/README.md#carry-vector-registers-through-the-loop)
can carry four-word registers, use paired loads and stores, and
prove register relationships on every return to a loop header.
[Independent edits](loops/README.md#read-ahead-in-one-edit-pass) allow
a specific change in access order with explicit agreement by the
author and the export build. The following acyclic rules apply without
`iterate`.

The K source contains one public `@export_abi` function with
`facets no_gc` and `certify no_alloc`. Use u32 locals, assignments,
zero tests, reads and writes of the guarded first word,
`^`, `&`, `|`, `+%`, `-%` and return. Take u32 arguments and
immutable or edit u32 views. No contracts, imports or alternative
assembly bodies. All portable check sites must pass.

The machine file starts with `machine arm64 NAME abi align N:`.
Use a power of two from 4 through 64 bytes and list permitted
clobbers as x-registers with `nzcv` for comparisons. Start at `entry:`. Use x0 through x15,
with wN naming the low word. The accepted operations are

| Form | Meaning |
|---|---|
| `mov xD, #k` or `mov wD, #k` | Unsigned 16-bit literal |
| `mov xD, xA` or `mov wD, wA` | Data copy |
| `add` or `sub` with two X or two W registers and `#k` | Unsigned 12-bit immediate |
| `add`, `sub`, `eor`, `orr` or `and` with three X or three W registers | Arithmetic or bitwise data |
| `ldr wD, [xA]` and `str wD, [xA]` | First word of an authorized view, or the final output store |
| `cmp wA,wB` or `cmp wA,#k` | Save equality of low words, with an unshifted unsigned 12-bit immediate for `#k` |
| `csel wD,wA,wB,eq` or `ne` | Select the first source if the saved condition holds, otherwise the second |
| `cbz wA, label` and `cbnz wA, label` | Test low word |
| `b label` and `ret` | Direct transfer or status return |

Use one width per computation. Each W write clears the upper
half of the corresponding X register and needs its clobber.
Mix widths between instructions. Loads, stores and tests use W
data and X addresses. A copy of an address is prohibited.

For a conditional select, include `nzcv` in the entry clobbers.
Use w0 through w15 or, for either select source, `wzr`. Initialize
both sources. A compare captures the values at that instruction.
[Two opposite selects](loops/match_key.lsrm) still use the same
comparison even after one of its registers is overwritten. The
first select explores both continuations. Later selects on the
same flags reuse that outcome. A new compare replaces it.

Use `sets nzcv` inside a [helper](loops/choose.lsrm) to make its
comparison available after every exit. Use `clobber nzcv` to keep
the decision [local](loops/weight.lsrm). Either declaration requires
a fresh comparison before the helper can select. Flags start
unavailable at entry and at the counted loop label. Preserve the
source decision, read and write order. Even a discarded extra
load can change the trace. Complete all decisions before storing
the final result.

Place labels in either direction. A branch to an earlier block
is legal when the graph stays acyclic, including a branch from
an inline helper. [Shared](shared.lsrm) puts the empty destination
case after the return. [Earlier](earlier.lsrm) sends two guards to
an earlier handler. Named results still follow declaration order.
Every instruction must be reachable, every path must return,
and a graph without counted loops must fit 256 instructions.
[Counted entries](loops/README.md#count-between-headers) allow
256 instructions per checked fragment. Both paths retain the limit
of 1,024 visits counting shared tails on every predecessor.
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
The [public proof](../../../llp/0049.017.010.003-shared-operations.rfc.md#operand-order-in-public-entries)
permits exchanging the two inputs of wrapping addition, AND, OR
and XOR, including nested operations. It preserves grouping,
subtraction order and the identity of each read. Demanding a
specific linked encoding still fixes the order of the registers.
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

Run `cargo test --offline -p laser-cli --test outcomes public_entry -- --nocapture`
on Apple silicon. Check that all tests ran without a `SKIPPED`
notice. Missing tools will skip these cases. The linked negative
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

## Width comparison

[LLP 0049.019.002](../../../llp/0049.019.002-word-widths.rfc.md)
adds two separate replays. Run `examples/crossing/entry/run words`
to select the seven-word deposit and the fourteen-word mix with
the earlier source read. This checks the instructions of the
matched Rust definitions too, then reverses object order.
It intentionally requires the Rust 1.97.0 Arm64 listings recorded
for this host. A different optimizer can produce different words.

Run `examples/crossing/entry/run order` to compare the
[continuation layouts](../../../llp/0049.017.010.002-return-continuations.rfc.md#physical-order-of-continuations).
Run from the root on Darwin Arm64 with Rust 1.97.0. The driver
checks the live Rust words against [hoist](hoist.lsrm) at `-O`
and [forward](forward.lsrm) at `-C opt-level=s`. A Rust version
choosing different instructions may trip those assertions.
Run `examples/crossing/entry/run order first` to move the source
load before the destination guard in Rust and swap the ADD inputs
in both matching K bodies. Both runs also demand the exact Rust
symbols from both executables against the same portable K source.
`normal.csv` and `reverse.csv` in the printed directory record
task, pair, layout, elapsed nanoseconds and checksum. Each ratio
is shared time divided by the indicated arm. To repeat the early
load trial, exchange `eor` with the next `ldr` in [shared](shared.lsrm)
in a scratch checkout and rerun. To test the earlier handler with
two overlapping immutable inputs, pass
`examples/crossing/entry/earlier.lsrm` to the transfer driver.

Run `examples/crossing/entry/transfer` for the independently
authored `combine` using W and X register chains. It requires the
same fresh-directory and tool setup. Both the Rust binding and an
assembly caller that sets the high halves of the argument registers
exercise the chosen implementation. The older `merge` experiment
remains in the original run.

Use the directory printed by `run words` as `DIR` below. `common`
repeats both clients in reverse order and builds two clients
that call the Rust and K entries through the same indirect call
site for each operation. It replaces `repeat.csv` and `common.csv`
in the run directories. Use a fresh file for the combined rows.

```sh
examples/crossing/entry/common DIR
python3 examples/crossing/entry/pairs.py DIR/new.csv DIR
python3 examples/crossing/entry/pairs.py examples/crossing/entry/paired.csv
```

The final command reports the recorded pairs. Order 0 places
the Rust object first and 1 places it last. Varied 0 uses full
inputs and 1 includes empty views. Each row gives a round of two
million calls per implementation. Alternate and inline times are
available only when that client measures those controls. The
script reports medians of K time divided by matched Rust time
and 95% paired bootstrap intervals within each run and layout.

## Following a K call through a record result

[This small example](pair.lsrk) sends `b` first to `choose` and names
`back` first in its return expression. For `client(3,10)` the argument
words at the call must be `[10,3]` and the result in field order must
be `[7,3]`. Inspect the portable program from the checkout root with

```sh
target/debug/laser query entry examples/crossing/entry/pair.lsrk \
    --compose client --providers choose --proof-input
```

The inspector checks a standalone K file and emits a Lean fragment.
It checks that the fragment elaborates with
[the word model](../../../crates/laser-cli/src/prove_asm/entry/portable.lean)
and [the call model](../../../crates/laser-cli/src/prove_asm/entry/compose.lean).
Concatenate those files in that order with a newline between them,
then append the fragment. [The test](tests.rs) evaluates both field
orders with Lean. `Laser.Portable.Composed.root.invoke` takes an
initial memory, statement budgets, prior events and the ABI words.
It yields the new state and result fields on success. A stuck
computation or an exhausted budget yields `none`.

Choose 1 to 64 reachable, distinct `@export_abi` leaves with scalar
results as providers, separated by commas. Only their calls produce
events and spend a budget. A private arithmetic helper can be extracted
without changing either. Callers accept words and whole `u32` slices,
and return words or flat copy records of up to 32 word fields. The
supported callers use bindings, direct acyclic calls, branches and
returns. The provider model can handle loops. Imports, recursive
calls and contracts are outside this query.

The two headers identify the source bytes and combined Lean models.
The fragment supplies input to a proof. To check a specific claim,
also check the expected arguments, events, layout and results.
For a complete example see [Trail](../trail/README.md#checking-the-k-caller).
This inspection does not select a machine implementation.

### Inspecting a machine caller and its helpers

From this directory, use a current Laser build with LLVM on the path.
The small example returns a record. The caller saves one field,
reorders its arguments and tail-calls the provider to fill the other.

```sh
laser query entry pair.lsrk --compose client --providers choose \
    --body client.lsrm --body choose.lsrm --json
```

Supply one body per reachable public `@export_abi` function, including
the root. The private source helpers need no separate body. The
inspector accepts at most 64 bodies. A nonlocal `bl name` calls a
procedure and resumes at the next word. A nonlocal `b name` transfers
control without a local continuation. Local labels take precedence.
In the listing, `calls` gives the zero-based word index, target symbol
and link bit. An unresolved branch has displacement zero. Never run
the placeholder words.

Add `--symbol-prefix elm_` to change the default `laser_` prefix and
`--require-linked-entries IMAGE` to check one Darwin Arm64 executable.
The inspector resolves each target from its symbol, checks aligned,
disjoint ranges and compares the words at those addresses. A source
digest, a digest of the quoted graph and, after linking, an image
digest identify what was compared.

The supported callers have direct control flow, including local back
edges, and an acyclic graph of procedure calls. Each caller declares
the scratch registers written locally or by callees. The inspection
checks reachability, fallthrough and those declarations. It cannot
establish that a loop ends, a frame is restored, the intended branch
was taken or the fields contain the right values. Both `proved` and
`selectable` stay false. The [Trail replay](../trail/README.md#following-the-outer-call)
checks a concrete program separately in Lean.
