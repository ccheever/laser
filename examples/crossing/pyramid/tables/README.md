# Register lookup follow-up

The [decision and results](../../../../llp/0049.015.000-byte-tables.rfc.md#assessment)
cover one private row and its controls. The compiler author did
this exercise after the [independent trial](../brief.md). The old
author's code, compiler identity, samples and verdict stand.

## What each arm measures

All seven implementations and the duplicate use the same Rust
reader. All retain four rounded levels in the same layout.
The first five pass pointers to two complete input rows, an
exclusive output, the number of output pixels and its quotient
by four in x0 through x4. Counts use the low 32 bits. A common
[C traversal](../traverse.c) validates the shape and sizes.
The external code trusts disjointness, alignment and complete
initialization. Only the private test links run the K admission
and replay checks. Their adapters are outside the timed images.

| Arm | Source and work inside a row |
|---|---|
| four | [Original](../fern/row.lsrm) LD2 and serial widening |
| split | [Independent top and bottom sums](split.lsrm), same tail |
| lookup | [K register tables](lookup.lsrm), pairwise widening and rounded narrowing, same tail |
| rsplit | [LD2 Rust intrinsics](other.rs) and Rust tail |
| paired | [Rust row](../controls.rs) using the tuned Rust packet and tail |
| tuned | [Integrated Rust](../rust/pyramid.rs), no imposed row calls |
| expert | [libyuv assembly with its own traversal and C tail](../driver.c) |
| repeat | Identical lookup function and reader |

[Order.lean](Order.lean) consumes the actual quoted words and
[shared facts](../../../../lean/LaserCheck/LaserCheck/TableFacts.lean).
For arbitrary memory with two valid eight-word reads, it checks
the straight-line segments at words 5–16, 17–18 and 19–22, numbered
from zero. It derives v16, loads four registers and proves the
byte order for all four. The segments use sequential instructions
only. This argument does not cover reachability, later iterations,
arithmetic, writes, the tail or client ownership.

## Recompute the evidence

From this directory with assertions enabled, run

```sh
python3 -B run.py | cmp - ratios.txt
python3 -B -c 'import run; run.m.report(run.HERE/"concurrent/samples.csv",run.PAIRS)' | cmp - concurrent/ratios.txt
python3 -B -c 'import run,sensitivity; sensitivity.block("tables",["lookup"],["four","split","paired","tuned","expert","repeat"])' | cmp - joint.txt
```

The [first samples](concurrent/samples.csv) overlapped the
workspace suite. The [repeat](samples.csv) ran after it finished.
All eight executables had identical bytes between runs. Use
[positions](positions.csv), [linked extents](linked.csv) and
[repeat identities](objects.json) for the latter. The `Order.lean`
identity covers the entire generated Lean unit in the build
directory, including the question, facts and proof. The
[first identities](concurrent/objects.json) name the earlier
compiler, before the proof model gained shifted ADD and high INS.
The [original analysis](../README.md#recompute) applies with
eight arms, 32 processes per link and four offsets. Ratios below
one favor the numerator. [Joint intervals](joint.txt) hold
placements fixed and resample trial numbers jointly.

## Repeat the builds

Use the [primary build instructions](../README.md#replicate) on
Darwin Arm64 through the first `measure.py` command. That supplies
the pinned libyuv objects and generated ABI header. Run the old
`diagnose.py` only with that frozen compiler. Its digests cover
the older embedded Lean model. In a fresh shell at the repository
root set `primary` to the absolute primary directory and use the
same paths for LLVM, clang, Rust and Lean. The directory must
have no `tables` child. Build this revision of the compiler.

```sh
set -eu
export CARGO_TARGET_DIR="$(mktemp -d)"
export LASER_CACHE_DIR="$(mktemp -d)"
cargo build --offline --release -p laser-cli
(cd lean/LaserCheck && lake build && lake build LaserCheck.TableFacts LaserCheck.RegionBlockTests LaserCheck.EditClient)
export LASER="$CARGO_TARGET_DIR/release/laser"
export LASER_LEAN_CHECK="$PWD/lean/LaserCheck/.lake/build/bin/laser-lean-check"
cargo test --offline -p laser-pilot --lib byte_table_encoding_space -- --ignored
cargo test --offline -p laser-cli --bin laser byte_table_hardware
python3 -Bu examples/crossing/pyramid/tables/run.py "$primary"
```

The script requires reviewed question digests before running the
private rows. It checks the full linked bytes and extents, recovers
the four direct calls per shared traversal and checks every link
against the oracle before sampling. These call checks depend on
this Clang unrolling all four levels. A different compiler or
layout can require a fresh review. Rebuilding Laser can change its
embedded revision without changing the question.
