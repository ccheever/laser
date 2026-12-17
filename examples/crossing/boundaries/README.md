# What survives moving a K helper?

[LLP 0049.010](../../../llp/0049.010-facts-across-calls.research.md)
tests three independent promises in one operation. The example uses
[Ibex3's four-word implementation](../../ibex3/bytecode/words.lsrk).
The combined transaction is synthetic. A separate driver compares
the extracted population count with the original Rust method on
the live sets of two real applications. The [next experiment](joint/README.md)
keeps these source boundaries and checks whether the call can disappear. The [batch study](batch/README.md)
checks the cost of extracting a public helper inside a loop and
shows how to require its selected instructions in the caller.
The [carried state study](lanes/README.md) keeps byte sums
in two vector registers between iterations and checks the
linked schedule and arithmetic bound separately.

## Run

From the Laser repository on Darwin Arm64 with Clang and LLVM 22,
the repository's Lean toolchain and Rust 1.99.1 installed, use
fresh output paths. The replay stages the imported `words.lsrk`
beside [request.lsrk](request.lsrk) and [parts.lsrk](parts.lsrk).

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$PATH"
(cd lean/LaserCheck && lake build)
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo build --release --offline --bin laser
export LASER="${CARGO_TARGET_DIR:-$PWD/target}/release/laser"
work=$(mktemp -d)
cd examples/crossing/boundaries
python3 -B replay.py "$work/trial"
python3 -B cost.py "$work/builds" > "$work/cost.csv"
```

With the pinned Ibex3 tree at `3b2d0647` and its release build
dependencies installed, add the application comparison. It uses
the [same driver](../../ibex3/bytecode/scan.py) to locate Cargo's
release libraries. It recompiles the two TSX apps. The analyzer
source must match the recorded version.

```sh
(unset CARGO_TARGET_DIR && python3 -B apps.py "$work/trial" "$IBEX3")
```

To inspect the root directly after staging, build into a fresh directory.

```sh
"$LASER" build "$work/trial/root/request.lsrk" --release \
  --prove-asm --asm-for cardinality --emit-abi "$work/check" \
  --static-lib "$work/check/lib.a" --json
llvm-objdump -d "$work/trial/run"
```

Read `operation` in `selection.json` to follow `cardinality` into
`words.length` and then `words.count`. The independent declaration
`joined` stays portable. For a declaration pin use `--asm-only
words.count` instead of `--asm-for cardinality`. The route can
survive a private rename. It cannot follow a sum, branch, dropped
result or loop. It selects a declaration within the graph, including
other callers of that declaration.

Compare `request.portable.json` with `request.return-1.json`.
The former is the ordinary verdict, the latter checks the return
claim on an isolated copy with fresh call sites. `width` proves
`result==cut` through `parts.pick`. The ordinary split guards in
`request.c` remain. The graph reports both residuals and the extra
proof. This path is experimental and specific to checked Arm64
import graphs. An all-portable graph uses `--portable-blocks`.

## Transaction

Reject a cut past the end, fewer than four input words, or a key
above 255 in the prefix. Return zero with the entire input buffer
unchanged on rejection. Otherwise add the delta to each element
of the suffix modulo 2^32. Return the sum of the updated buffer
plus the population count of the first four words modulo 2^64.
The key validation still applies when `advance` edits its sibling.
Changing the edit to `keys` must fail compilation.

[The driver](run.rs) uses an independent 128-bit sum and counts
individual bits. The 10,000 cases per arm cover zero, middle and
end cuts, short inputs, invalid keys, extreme deltas, shifted buffers
and guard words. The measured calls include the generated Rust
bindings for K. The repeated suffix edits carry forward. The driver
checks equal answer digests and equal final buffers outside timing.
Warmups use roughly 200,000 elements, timing loops four million
per arm. Cuts are halfway through each buffer for timing. Invalid
keys are at the first or last position in the prefix.

| Arm | Change from the requested K build |
|---|---|
| root | Demand the public operation |
| exact | Pin the same private function explicitly |
| relocated | Move the provider and rename the private function |
| bare | Remove only the return guarantee from `width` |
| shadow | Revalidate after the suffix edit |
| combined | Accumulate the sum while validating, commit only on success |
| portable | Use the ordinary checked K implementation |
| rust | Safe `split_at_mut`, private validated wrapper and three non-inlined helpers |
| fused | Rust one-pass sum and validation with normal inlining |

The one-pass K control keeps the private helper declarations so
its public disjointness checks remain. Both one-pass controls can
do wasted work on invalid inputs. The Rust matched control uses
the same algorithmic stages, with Rust's own ABI. Its non-inlined
helpers do not reproduce C wrapper costs. The tuned Rust control
can optimize across all the stages.

## Application comparison

[The Rust driver](apps.rs) collects `live_in` and `live_after`
from every function. It checks each set, every prefix population
from 0 through 256, short input refusal, and complete traversal
sums. `shipping` uses the original `RegSet::len` with normal
inlining. `root`, `moved` and `provider` call the generated K
bindings per set through `RegSet::words`. `separate` uses an
opaque Rust function taking a slice. `set_neon` works directly
on each set with paired vector counts. `packed`, `rust_packed` and
`rust_neon` start with identical arrays already laid out four
words per set. `fill` includes extracting those arrays into a
reused buffer before calling K. Allocation and liveness analysis
are outside the timer. No private layout is reinterpreted.

## Measurements

The two harnesses use Rust 1.99.1 with optimization level 3,
native CPU, fat LTO and abort on panic. The K objects are
separately compiled at `-O3`. The order rotates and reverses over
54 fresh processes for the transaction and 60 for the applications.
Each process pairs all arms. Ratios are medians over pairs with
95% percentile intervals from 10,000 bootstrap samples of processes.
Timing and placement vary between links. Sampled intervals omit
that source of uncertainty. Reproduce the tables from [times.csv](times.csv)
and [apps.csv](apps.csv) with `python3 -B replay.py times.csv`
and `python3 -B apps.py apps.csv` with `LASER` set as above.
[Build costs](cost.csv) are four alternating pairs per width
in fresh directories, including Lean, compilation, binding checks
and packing. Count only supplemental witness and verdict bytes
in `side_bytes`. The extra JSON metadata is separate.

[Results for return claims](../../../llp/0049.010.000-contract-replay.rfc.md#assessment),
[split loans](../../../llp/0049.010.001-sibling-facts.rfc.md#assessment)
and [implementation choice](../../../llp/0049.010.002-operation-selection.rfc.md#assessment)
include the limitations. Rust remains in production.
