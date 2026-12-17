# Two authors and a frozen Ibex3 solver

[Fourth trial](../../../llp/0048.002-frozen-machine-author.research.md#fourth-trial)
on Darwin Arm64. The compiler and proof checker are from
`072c73d12f0c5d217d222d929e7946b2656e83a0`. The example adds
a private benchmark to that tree. There is no production selection.

## Reproduce

Use a checkout containing these examples, a local Ibex3 `3b2d0647`
source tree, Rust 1.100.1 for Laser, Rust 1.99.1 for Ibex3, LLVM 22
and the repository's pinned Lean toolchain. Build the local Lean
checker first. Set `IBEX3` to the absolute source path. Run from
the Laser root. The test rebuilds Ibex3 offline and uses scratch
copies of the analyzer. Its new inputs are in this directory.

```sh
work=$(mktemp -d)
export RUSTUP_TOOLCHAIN=1.100.1
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo build --release --offline --bin laser
for entry in adjacent adjacent_skip
do
    LASER_ENTRY_FIELDS="$entry" LASER_IBEX3="$IBEX3" LASER_PAIRS="$work/$entry.csv" \
        cargo test --offline -p laser-cli --bin laser measured_construction -- --ignored --nocapture
    python3 -B examples/ibex3/bytecode/adjacent.py --csv "$work/$entry.csv"
done
```

For the measurements we placed the frozen release binary in a fresh
archive's `target/release` and supplied only the experimental example
changes. SHA-256 of that binary was
`6854d97453a0a1254458686eaa548b2657b7082755dabc3883273bd28f3fbd7e`.
Host was an Apple M5 Ultra with Homebrew Clang 22.1.8. The Rust
driver uses edition 2024, `-O`, abort on panic, one codegen unit and
fat LTO. C uses `-O3` and the [private site flags](construction.py).
No native CPU override. Both K listings have the same four-word
portable body. The second uses the existing family name `compact`
but retains all four words. The earlier packed trial remains separate.

## Read the comparisons

Each row holds 12 pairs of nanoseconds per application traversal.
The right member is always the candidate. `adjacent` compares the
independent [dense listing](adjacent.lsrm) to the earlier 143-word
[wide solver](solver_indexed.lsrm) after [writer specialization](caller_bench.rs).
`adjacent_skip` compares the subsequent [skip listing](adjacent_skip.lsrm)
to the independent dense listing. The second experiment was informed
by the [safe Rust entry](adjacent_rust.rs). It is exploratory.
`old` always means the other member of that particular K pair.

| Suffix | Left member |
| --- | --- |
| old | Earlier wide K for dense, dense K for skip |
| rust | Dense safe Rust, same checked writer and cap |
| tuned | Independent safe Rust, same checked writer and cap |
| uncapped | Same independent Rust body with the full limit |
| noise | Another call to the candidate |
| specialized | Rust with width and traversal facts computed during construction |
| original | Unmodified private `compute_liveness` through the [isolated hook](walk.py) |

The prepared `rows` call includes resetting two allocated columns
and computing any cap. `live` includes the graph builder, PC map,
column allocation and conversion to both native RegSet vectors.
Neither includes bytecode compilation or the rest of analysis.
Original Rust uses the release optimization settings from Ibex3.
We retain symbols for inspection and link the call into the same
measurement process. Production has no such exposed function. The
original and specialized controls need only return the final result.

Each application traverses all its functions. Batch size is 12 for
prepared calls and two for full calls. [pairs.rs](pairs.rs) balances
which implementation goes first. Use each process's median of
right/left ratios, then the median across 15 processes. Resample
whole process medians 10,000 times with seed 101. Report the 250th
and 9,750th ordered estimates, separately for each layout and app.
These are descriptive intervals. Samples share a host. Reordering
changed hot addresses but preserved the low 12 bits of `expert` in
the first comparison. Two placements cannot resolve every
alignment effect.

## What was checked

[The harness](adjacent_pairs.rs) preserves zero and partial limits,
handler register numbers outside the bit set, self-edges and dirty
refusal. For 749 cases the writer rejects 33 invalid shapes or graphs,
four more have wrong side lengths and 712 reach the machine entry.
Capped and unrestricted Rust also replay accepted inputs. Both K
entries and their rescans are checked against an uncapped Rust solver
on 279 Mini and 196 Dashboard prefixes. At the full boundary compare
both outputs and map with the original implementation. The observer
checks the routes, cap and positive charge against the actual body.
It is off for timing. Each process checks the linked leaf words.
The separate borrow probes include rejection of a moved owner,
a conflicting edit, private field access and a forged view.

The skip listing has a deliberate asymmetry. It carries the change
in `after` in v24. After pass one, unchanged `after` implies unchanged
`incoming` because `uses` is fixed. Only a row with one immediately
following successor and no handler can skip. The skip leaves v24 zero
and v0/v1 potentially stale. The next row either skips too or reloads
all successors before either store. Rust additionally suppresses
stores for unchanged recomputed rows and handles pass one separately.
Those differences limit attribution to any particular instruction.

The following command regenerates the failed late load. With the
fourth author's input it produced byte-identical Lean certificate
text to the failed attempt. A reordering failure is a limitation to
study. A future checker can legitimately accept that program.

```sh
python3 -B examples/ibex3/bytecode/adjacent.py --late-load >"$work/late.lsrm"
```

The direct leaf BLAKE3 values cover the instruction words in
address order. The driver checks the generated images, tests the CLI
caller and verifies the linked words again in the measuring process.

| Listing | Words | Direct leaf BLAKE3 |
| --- | ---: | --- |
| Original wide | 143 | `64b2d015c9276a48587a04cf72501766231163aca9d0daf041fda0c58027cf36` |
| Dense | 141 | `9b2fc313353d94a33b7e2926ff6c7ea8944cb70e3dd14ecdc3a16e9b3cde0524` |
| Skip | 150 | `6bb9aad9a98c25f053888c0f00ddf3b7475873f207b0fc3dde7b3edc78f14ed7` |

## Memory

The `.memory` files count Rust allocation requests and incremental
peak requested bytes. They exclude already prepared storage, stack,
allocator overhead and OS residency. The prepared solver requested
no new Rust allocations. Mini's graph and edges used 62,264 bytes
of 62,720 capacity. Dashboard used 51,104 of 51,408. Definition and
use capacities plus two scratch payloads were 487,424 and 401,024
bytes respectively, excluding maps and vector headers. Across one
full traversal the common writer requested 982 and 765 allocations
with 98,400 peak bytes. Original Rust requested 1,175 and 904 with
120,560 peak bytes. These figures use a separate counting build.

The equal counts for `live_specialized` and the writer are consistent
with the code. The [left arm](adjacent_pairs.rs) calls
`integrated::<false, false>`. [Its constructor and consumer](alternatives.rs)
build the full graph and map and allocate the same two four-word
scratch columns. The constructor also collects facts used to select
a narrow calculation or an earlier exit. The narrow calculation
retains the wide storage. Both arms use `convert::<false>` on exit.
The specialization changes work without requiring less capacity.

## Run identities

The candidate and the left-hand old K entry for each file are listed
below. The first runs used the original negative cases. The repeats
include the additional malformed column and refusal tests in this
checkout. Keep the four samples separate. SHA-256 identifies the
exact CSV, memory log and recorded inputs (normal, reverse, memory).
Addresses are hexadecimal linked addresses in normal and reverse order.
Input hashes use the existing [writer recorder](authored.py). They
include the generated units and flags. They do not cover the host
environment or certify the semantics of the leaf.

### Dense versus original wide

[Timing pairs](adjacent.csv) and [allocation counts](adjacent.memory)

```text
csv 8c2dfe97c491f69b2347b7052fcede2fe1106f572d3de935c051dca090cc2be5
memory de5306223c0afc9333b500ae7620766af01c6076c8713bd0572b42dbd2135b58
normal 4a5bd0eefe731eee603890fbe6a5717ac36546bcb8a7b9770ac973edf5d2064c
reverse 58422144fabb3ee153927516b7ea5aa24490c71d685d86fc7c5f2b8dfe0c314b
memory d268e07ec1b7e7587a98029592eb935a51626608e3a1b0c876dc88140dd0a8fa
right 0000000100066678 0000000100000f08
old 0000000100068078 000000010000093c
tuned 000000010002055c 000000010001355c
matched 000000010002d1fc 000000010000667c
```

### Dense versus original wide repeat

[Timing pairs](adjacent_repeat.csv) and [allocation counts](adjacent_repeat.memory)

```text
csv 77be2dc26a59e39837ed4db8e86cf3a121dbb2aa370b9241f9b59bc4c9e5e9b5
memory de5306223c0afc9333b500ae7620766af01c6076c8713bd0572b42dbd2135b58
normal 2ccdd29b863d0583fc1fdfba9171f8f93d2abcdd91900c0cf24698d494dc0cde
reverse ab4b82dead4d1b2c90e80c0ca4697c0f12b2dea3d8f23ae909eec2d3a2df790d
memory 81fc61c2deb737a9727d8520316a1a0d8fbe40ff22fc48993bd53482d8c4d672
right 0000000100067778 0000000100000f28
old 0000000100069178 000000010000095c
tuned 0000000100022174 0000000100012a34
matched 0000000100021c88 0000000100013088
```

### Skip versus dense

[Timing pairs](adjacent_skip.csv) and [allocation counts](adjacent_skip.memory)

```text
csv 314c456c908a933a81beaaec9f93c694b23d3ee161b56717fadfaa51f276607b
memory de5306223c0afc9333b500ae7620766af01c6076c8713bd0572b42dbd2135b58
normal 733981932565c0bcdee6b2a51ed2536d19a65614d515826a0e03f3607b75b9b3
reverse e148b49c6c6b4f2fe0280f7e554b166de4f295a20c25b6836ea4c591160f1018
memory 5ca8d4e1ff2cc3d48e9f626696280355b5096bfe3df4304cfc08b5207844bd53
right 0000000100066678 0000000100000f00
old 0000000100068090 000000010000093c
tuned 000000010002055c 000000010001355c
matched 000000010002d1fc 000000010000667c
```

### Skip versus dense repeat

[Timing pairs](adjacent_skip_repeat.csv) and [allocation counts](adjacent_skip_repeat.memory)

```text
csv 61f1e87880efb462397831e39275995439ce3cb7d8433d50aa70d9aef740cdfb
memory de5306223c0afc9333b500ae7620766af01c6076c8713bd0572b42dbd2135b58
normal 94c9b0def0d96f6928418ab040d034cea740f78004581049e43db3465c57a16d
reverse f8580aa73b6807e55216ed47074ab3bb0b002fd035be3191943ac2f67187059d
memory f2b3a38740c6fe8912248cb8927b3f0f77662bbd32dd3690c032924a11078881
right 0000000100067778 0000000100000f20
old 0000000100069190 000000010000095c
tuned 0000000100022174 0000000100012a74
matched 0000000100021c88 00000001000130c8
```

### Dense versus original wide with two traversals per batch

Sensitivity run after the final review. Use the same `adjacent`
command with a scratch copy of [pairs.rs](pairs.rs) in which the
literal 12 on the `rows_` branch becomes 2. There are still 12
pairs per process. The full liveness batch was already two.
Use the independent dense and original wide identities above.

[Timing pairs](adjacent_batch2.csv) and [allocation counts](adjacent_batch2.memory)

```text
csv 58e2761de0420ce1a0494174c31aceb6755e0e8ac7a3041c115951bb4531353c
memory de5306223c0afc9333b500ae7620766af01c6076c8713bd0572b42dbd2135b58
normal 30f4b3c4de2d9eb471761f48443d92485335fea663dd3bb455c78ecddcb8fdf8
reverse 41b5d98a0a458258eb9e4d134f4946e45619010a342033a46887c8cec593815d
memory a9d0e84ed8571fbf0964a9ca9ad6faa725c672405391bb76482a19d27bddec2a
right 0000000100067738 0000000100000f28
old 0000000100069138 000000010000095c
tuned 0000000100022174 00000001000129b4
matched 0000000100021c88 0000000100013008
```
