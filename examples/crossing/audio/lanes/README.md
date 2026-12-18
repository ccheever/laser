# Demanding and retaining an implementation

These are local Darwin Arm64 experiments for
[LLP 0049.016](../../../../llp/0049.016-frozen-audio.research.md).
The two comparisons answer different questions. The first measures the
original audio workload. The second tests machine choices on an unrelated
operation with two 64-bit results.

Use the repository Lean toolchain, Rust, Python 3 with assertions, Xcode
and a matching LLVM toolchain (22.1.8 here) with clang, llvm-link, llvm-ar,
llvm-nm and llvm-objdump on PATH. Set LASER and LASER_LEAN_CHECK to absolute
paths. The outcome tests can be run with
`cargo test -p laser-cli --test outcomes linked_entries`.

## Select and check

From this directory use fresh absolute paths for the two output directories.
Build first, link, then make the same request against the finished file.

```sh
work=$(mktemp -d)
build_lanes() {
    output=$1
    shift
    "$LASER" build entry.lsrk --release --prove-asm --asm-only ops.fold \
        --require-loop-words entry.apply=ops.fold@7 \
        --require-object-leaf ops.run --codegen-group ops,entry \
        --emit-abi "$output" --static-lib "$output/lib.a" --json "$@"
}
build_lanes "$work/one"
clang -O2 -I"$work/one" check.c "$work/one/lib.a" -o "$work/app"
build_lanes "$work/two" --require-linked-entries "$work/app"
"$work/app"
```

`second.in` is an alternative asm line. Replacing the one line in a
scratch copy preserves the math and adds an instruction in the loop
on this toolchain. Remove `@7` to inspect it. A seven-word demand should
refuse that version. `shuffle.in` uses a different equation as specified
in the test. Its XOR of bias and mask can run before or after the add.

The object check concerns control flow, the selected packet and a static
cycle size. The linked check requires the exact object extent at each
named symbol, including the surrounding instructions. For a permitted
import the branch immediate is resolved to a stub for an undefined
external symbol. Actual runtime resolution, caller dataflow, reachability
on particular inputs and the choice made by a client remain separate.
The ordinary build never executes the submitted image for inspection.
A caller of the C ABI must supply aligned, live, disjoint buffers.

## Reproduce the observations

Run both from this directory with fresh work directories. Build before
timing. Run the measurements separately with the machine otherwise idle.
The report mode also accepts the recorded directories `audio` and `handoff`.

```sh
python3 -B compare.py prepare "$work/audio"
python3 -B compare.py measure "$work/audio"
python3 -B compare.py report "$work/audio"
python3 -B transfer.py prepare "$work/handoff"
python3 -B transfer.py measure "$work/handoff"
python3 -B transfer.py report "$work/handoff"
```

[Audio](../../../../llp/0049.016.001-linked-leaves.rfc.md#revision)
uses the original oracle and crossed timer, retaining clear and full
rotations. Forward and Plain use the same simple K loop. Only Forward
uses `--group-no-builtins`. Willow uses the tiled source. Local and Stores
both use Rust's assembly clear, with different peek functions. Tiles uses
safe Rust tile fills inside the common ABI. Repeat dispatches to Forward.
See [the original setup](../README.md) for the other Rust controls.
Ratios are Forward divided by each other arm.

[Handoff](../../../../llp/0049.016.002-machine-handoff.rfc.md)
uses base, an operand swap, the destructive second schedule and a fresh
edit. Safe uses Rust iterators inside the ABI, SIMD uses explicit vector
intrinsics. Hand is a separately authored assembly control. Fused and
Twice are assembly counterexamples to one static instruction budget.
Repeat calls Base. Ratios are each arm divided by Base. The external
inspection is specific to the known examples, single conditional back
edges and reviewed pointer strides. The redirected table is separately
linked and inspected only. No production choice depends on these scripts.

## Repetition and unrolling

The first timing run overlapped a workspace test run. `repeat`
uses the same eight binaries after the workspace run. Compare
its executable hashes to `handoff`. It repeats the same randomized
schedule, seeds and inputs. It cannot provide independent samples.

For the post-trial K experiment, use `transfer.py --quad` in all
three commands and a new directory. The saved report can be replayed
with `python3 -B transfer.py --quad report double`. The additional
[implementation](quad.in) uses two differently bound instantiations
of the same computation. Both are manually written. The selected
blocks are checked one at a time in the same program, with archive
identity checked on both builds. The old call shape, buffer contract
and result are unchanged. The implementation uses scalar portable K
for two remaining words. The timer uses multiples of four. The
correctness pass also covers lengths that take the remainder.

Tests vary the input and output addresses within 64-byte lines. Each
placement uses sixteen trials, eight distinct alignment pairs,
a rotated arm order and two opposite passes. The two small sizes
process 16,777,216 words per batch, the largest 4,194,304.
The hand assembly requests 32-byte alignment. It stays last and
has two distinct positions within the cache line. The others
have four. Fused and Twice occupy one assembly subsection and keep
their order inside it. Transfer and timing results are specific to
the recorded programs and platform.

The names in the logs identify baseline entries, independent
edits and comparator code. `safe` refers to a safe Rust iterator
body inside the required unsafe FFI wrapper. The Rust and assembly
controls do not have K's packet proof. All versions have the same
runtime preconditions. None of these measurements establishes
foreign caller behavior or production readiness.

## Review follow-up

Use `--audit` instead of `--quad` for the final comparison. This
keeps Quad, replaces both Rust bodies with [lane and grouped-load
controls](audit.rs), and varies the two buffer offsets independently.
It includes the next even length above each exact multiple. Each
pair of offsets in the first four word positions runs once per size
and placement. For every call batch the checker reconstructs input
words from the initialization formula. It checks both end guards,
unchanged source, and the output against the original values.
The untimed pass adds lengths 0 through 18 at all offset pairs,
plus mismatched even lengths in both directions. Bias and mask
vary between jobs. A second symbol in the same assembly file stays
adjacent to the first. The original dispatch tuple is required for
all normal links. The separately linked redirect must fail that
tuple comparison with exactly the expected slot difference.

All ratios use the arithmetic mean of two opposite passes per
arm, then the median of the four placement medians. The first
95% interval resamples placements and trials within placements.
The joint interval resamples the same trial indices together across
the four fixed placements. Each uses 4,000 seeded draws. The
intervals describe these samples, with no correction for the
number of comparisons. The duplicate measures temporal variation
at one address. The larger inputs reuse the same storage and do
not measure streaming beyond cache. Additional clients must
test their own working sets and deployment layout.

The exact independent instructions given to the two authors are in
[the maintenance request](edit142.txt) and
[the numerical brief](asm142.txt). The archive and image checks
are separate from that authoring exercise.

## One helper, several register assignments

[Bound](bound.in) spells [Quad](quad.in) with one arithmetic body.
[Eight](eight.in) goes further. It names three other destinations
for the main loop and one for the cleanup. Each assignment checks
again against the same authored K body. Both examples keep `v1`
and `v2` for the common constants. A binding maps whole registers
simultaneously. For example `bind swap(v0=v1,v1=v0)` exchanges both
D lanes. The original must be an unattributed private Arm64 inline
block without word pins. The banks are `v0` through `v7`, `v16` through `v31`
and `x0` through `x15`. Every occupied register keeps its own slot unless
explicitly rebound. A move onto an unmoved slot is rejected.

To build Bound, copy `entry.lsrk` and `bound.in` into a fresh directory,
naming the latter `ops.lsrk`. Run the following inside it.

```sh
"$LASER" build entry.lsrk --release --prove-asm \
    --asm-only ops.fold,ops.next_pair --codegen-group ops,entry \
    --require-loop-words entry.apply=ops.fold+ops.next_pair@14 \
    --emit-abi native --static-lib native/lib.a --json
```

Link the archive with [the existing checker](check.c), then repeat
the build with fresh output names and `--require-linked-entries IMAGE`
to compare the complete entry. A plus list requires all the patterns
in that order on a straight path through one loop. Listing a provider
twice requires exactly two occurrences. Every occurrence in the whole
symbol counts, including cleanup, compiler-generated matches and
matches within another pattern. Overlaps fail. This checks observable
words. It cannot prove a particular K call emitted them or that a
client reaches this loop.

Run the existing experiment with `--eight` at each step to substitute
Eight for the Quad slot, retaining the same controls and trial order.
`quad` in the [new report](eight/results.txt) always means Eight.

```sh
python3 -B transfer.py --eight prepare "$work/eight"
python3 -B transfer.py --eight measure "$work/eight"
python3 -B transfer.py --eight report "$work/eight"
python3 -B transfer.py --eight report eight
```

The last command replays the checked-in measurements. New manifests
bind the mode, provider list and input hashes. Earlier snapshots are
recognized only in their original directories. [Loop positions](eight/placement.txt)
list the main back-edge target first, then the cleanup for Eight.
The [assessment](../../../../llp/0049.016.003-register-instances.rfc.md#assessment)
separates reuse from loop width and timing.

## Choosing a call boundary

[Sixteen](sixteen.in) uses the same four registers twice. Without an
explicit request Clang kept a call from [apply](entry.lsrk) to `run`.
To insist on the packets in the public entry, use Sixteen as `ops.lsrk`
and keep `entry.lsrk` unchanged. Use a fresh output directory.

```sh
packets=ops.fold+ops.next_pair+ops.third+ops.fourth
"$LASER" build entry.lsrk --release --prove-asm \
    --asm-only ops.fold,ops.next_pair,ops.third,ops.fourth,ops.tail_pair \
    --codegen-group ops,entry --inline-edge entry.apply=ops.run \
    --require-loop-words "entry.apply=$packets+$packets@56" \
    --emit-abi native --static-lib native/lib.a --json
```

`--inline-edge` requests all direct status calls for an ordinary pair.
With `--value-calls` mark both source names explicitly, for example
`--inline-edge value:pixels.different=value:tile.scan`. Demand the
corresponding `pixels.value_different` entry. [Bitmap example](../../bitmap/wide/README.md#choosing-a-call-and-demanding-its-inner-loop).
List
multiple pairs with commas. Supply an explicit public entry check for
each public caller, even one in the middle of a chain. Use a leaf check
for no calls, a loop demand for specific words, or a linked call check
to keep a named import. See the [limits and examples](../../../../llp/0049.016.005-inline-edges.rfc.md#revision).
Check the linked image as above. The JSON `inline_edges` counts are
before optimization.

To exercise a caller that does work on both sides of the call, run
`python3 -B edges.py frame "$work/frame"`. [Unpack](frame.in) reads
the bias and mask from the first two words and hands the remaining
slice to Sixteen. [The test](frame.c) checks the payload, consumed
length, guard words and input for every combination of 0–258 input
words and 0–257 output words. The [recording](frame.txt) includes
the refusal without the directive and the linked instructions with it.

For the full experiment include `llvm-size` on PATH. These commands
use fresh output directories under an existing `$work`.

```sh
python3 -B edges.py prepare "$work/edges"
python3 -B edges.py measure "$work/edges"
python3 -B edges.py report "$work/edges"
python3 -B edges.py --staged prepare "$work/staged"
python3 -B edges.py --staged measure "$work/staged"
python3 -B edges.py --staged report "$work/staged"
```

To replay the recorded measurements without the toolchain, run
`python3 -B edges.py report edges` and `python3 -B edges.py --staged report staged`.
The reports use different numerators. Compare rows **within** a run.
The first uses `edge_apply`. The second adds [8/4/2 cleanup](staged.in)
and uses `tail_apply`. `repeat` always calls `edge_apply` again. Each
run saves the driver hash, input hashes, route order, linked symbol
spans, executable hashes and raw timings. `verify` runs during
preparation and can be repeated against a local build. It checks
both exported symbols before dead stripping and the demanded
entries across all eight layouts. The [assessment](../../../../llp/0049.016.005-inline-edges.rfc.md#assessment)
explains the size and timing tradeoffs.

## Holding eight results at once

[The live source](bank/live.in) binds the same checked operation
to eight physical destinations and writes the results together.
The constants occupy two more registers. [The trial](bank.py)
varies the destination list, store position and use of slice
windows. [The probe](probe/results.csv) uses hand assembly only.
Keep the two comparisons separate. To repeat locally with the setup
above, run each timing command separately with an idle machine.

```sh
python3 -B bank.py probe prepare "$work/probe"
python3 -B bank.py probe measure "$work/probe"
python3 -B bank.py probe report "$work/probe"
python3 -B bank.py trial prepare "$work/bank"
python3 -B bank.py trial measure "$work/bank"
python3 -B bank.py trial report "$work/bank"
```

Use `python3 -B bank.py probe report probe` and
`python3 -B bank.py trial report bank` to replay the archived data.
`a_over_b` divides time for the first named arm by the second.
`repeat` calls the exact same symbol as `reuse` or `live`.
The [matched Rust control](bank.rs) uses the same 8/4/2-word
cleanup options as K. All paths require disjoint buffers. Check
[the linked instructions](bank/first0.txt), [symbol spans](bank/linked.csv)
and [loop counts](bank/placement.txt) alongside [the results](bank/results.csv).
The driver varies both pointers over four offsets apiece just
before a 16 KiB boundary and, for the trial, again near array starts.

Three extra inspections were outside the timed set.

* For [six destinations](bank/six.txt), generate `program("late")`.
  Use `tail_pair` for `vb` and `next_tail` for `wb`. Follow `checked`
  with the default `laser_` prefix and `--require-object-leaf entry.apply`.
  The cleanup reuses the same words. Link with `check.c`.
* For [the framed client](bank/framed.txt), use `program("live")`,
  `frame.in` as the entry, `frame_` as prefix and `entry.unpack` for
  both requests. Link with `frame.c`. In each case check the completed
  executable with `--require-linked-entries` and run it.
* To repeat [the other Clang build](bank/apple.txt), set `here=$PWD`
  here, then run the following in the local `$work/bank/live/native`.

```sh
/usr/bin/clang -I. -O2 -Dlaser_apply=live_apply -c "$here/check.c" -o "$work/check.o"
/usr/bin/clang -std=c11 -O3 -fno-strict-aliasing -ffp-contract=off -fno-fast-math \
    -flto -Werror=unknown-attributes ops.c entry.c "$work/check.o" -o "$work/second"
"$work/second"
llvm-objdump -d --disassemble-symbols=_live_apply "$work/second"
```

See [the assessment](../../../../llp/0049.016.006-vector-bank.rfc.md#assessment)
for what the checks and measurements establish.
