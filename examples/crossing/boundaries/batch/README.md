# What does a helper cost in a checked loop?

The K in [read.lsrk](read.lsrk) walks one borrowed slice of
Ibex3 register sets. Each iteration calls a public helper, which
calls an imported helper, which calls a private block. Compare
`body`, `extracted` and `local` in [words.lsrk](words.lsrk).
All four consumers require a whole number of four-word rows.
An unrelated validator in the provider makes the difference
between the two calling conventions observable.

## Try one extraction

Use the [parent setup](../README.md#run) on Arm64 Darwin. From
this directory run the following in a shell with `LASER` and
`LASER_LEAN_CHECK` set to absolute paths. Use a matching Clang,
llvm-link, llvm-objdump and llvm-ar.

```sh
work=$(mktemp -d)
"$LASER" build read.lsrk --release --prove-asm --asm-for score \
  --codegen-group words,read \
  --value-result read.batch,read.score,words.length --value-calls \
  --require-loop-words read.value_batch=words.count@11 \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a" --json
cat "$work/out/read.value_batch.leaf.txt"
```

`--asm-for score` follows direct returns to select `words.count`.
The name after `=` in the loop demand is the selected K block.
The name before it is the actual caller to inspect, including
the `value_` part for a generated result entry. A program that
calls `batch` still gets the original checked pointer interface.
Call `value_batch` in the generated Rust wrapper to try the new one.
The three source functions retain their ordinary names.

`--value-calls` routes calls between the listed functions only
inside the secondary definitions. Every listed function must
participate. Look at `native.value_sites` in `selection.json`.
A function ID and a result local identify a site within the
build's IR. They can change when the source changes. Try
removing `words.length` from the list and using a fresh output
directory. The remaining call passes a result address across
the innermost boundary. On this host the build refuses the
budget. Remove `@11` to inspect the longer cycle.

The budget counts distinct instructions in the strongly
connected component of one reachable, contiguous, unbranched
copy of the selected words. The sequence must have a structural
path back to its start and a path to a return. The object check
allows a branch around it and unused results. It cannot establish
data flow, dynamic cost or anything about a later link. The
driver also checks the actual executable. A different host
compiler may unroll, split or duplicate the body and legitimately
fail this deliberately narrow demand.

## Reproduce the study

Set `IBEX3` to the pinned Ibex3 tree at `3b2d0647`. The study
checks the analyzer and emitter source digests. Use the cached
offline dependencies and toolchain described in the parent.
The path supplied to the script must be new. The Rust scratch
build is separate from the original checkout.

```sh
unset CARGO_TARGET_DIR
python3 -Bu study.py "$work/study" > "$work/observations.txt" 2>&1
python3 -B summary.py "$work/study/samples.csv"
python3 -B summary.py
```

[The builder](study.py) checks the same Lean input bytes on
the four-word paths, the archive listings against the linked
words, the complete direct body against each extraction and
the surviving call in the separate build. [The linker driver](relink.py)
changes the order of the K archives with one fixed Rust LTO
result. Only K placement varies. Keep the generated listings
and reports in the work directory. [The independent limits](limits.lean)
run against the emitted decoder. [The replay measurements](replay.csv)
use `/usr/bin/time -l lean FILE` from `lean/LaserCheck` on
`words.selection.lean`. `old` uses the compiler at `042983885`
with `--asm-for score`, `fast` selects the same block today,
`single` selects just `words.wide` and `wide` selects both.
Raw RSS is for Lean including its runtime and imports.

[The driver](driver.rs) runs 2,358 windows per set of boundary
tests, including zero, random, all-one, incomplete and odd-row
inputs, both 8-byte alignments and both sides of the delayed
flush points. It checks all 256 individual bits too. The original
analyzer, unchanged recompile and transparent layout must produce
identical words for every live set. All four emitters must produce
identical C. A separate allocator run records live heap growth,
allocation calls and the number of real emitter queries.

| Arm | What is timed |
|---|---|
| `body`, `private`, `local`, `fast` | Direct, private, public local and imported calls |
| `repeat`, `slow`, `lone` | Duplicate routed build, ordinary internal calls, separate modules |
| `wide` | Two rows per reduction, one-row tail |
| `each`, `fill` | One call per set, reusable packing plus batch |
| `ship`, `control`, `layout` | Cargo Ibex3, unchanged recompile, explicit transparent layout |
| `external` | [Rust object](external.rs) with the same checked wrapper, status and pair return |
| `neon`, `delay`, `dual` | Inlined one-row NEON, delayed reduction after up to 15 rows, two such accumulators |

The `pool` comparison assumes an existing contiguous array,
except `fill` which pays for copying into a preallocated buffer.
`vectors` uses each original vector separately. `fresh` runs
header validation, analysis and consumption per function. The
primary comparison is `fresh fast/delay`. These three cases sum
cardinalities. Only `emit` runs the real short-circuit emptiness
queries. There `fast` calls `value_cleared` through the normal
portable `joined` body. The selected population counter is not
the emitter's algorithm.

[The first run](samples.csv) and [the replication](repeat.csv)
each contain 36 processes per link. To inspect the second run use
`python3 -B summary.py repeat.csv`. The replication includes the
stricter failure checks in the current driver. [Heap observations](memory.csv)
are from its separate instrumented build. [Linked locations](locations.csv)
record addresses, full symbol lengths, stack register mentions
and SHA-256 over the instruction words concatenated in listing
order, each represented by four bytes most significant first.
Each process warms all arms, rotates and reverses their order
and times both apps. Calls per observation are 100 pooled, 80
fragmented, two fresh and one emission. [The summary](summary.py)
computes within-process time ratios, then medians per link
and across links, with 4,000 two-stage bootstrap resamples.
Read the link range alongside each 95% interval. The fixed host
code, one CPU and four placements limit the inference. See
[LLP 0049.011](../../../../llp/0049.011-nearly-free-extraction.research.md#results)
for the decisions.
