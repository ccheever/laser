# Profile evidence and regeneration

[observed] Each workload has a Markdown summary (top 25 functions by self and
inclusive CPU in each category), a complete `functions.tsv`, a `metrics.json`,
and its `raw/ID.run.log` and `raw/ID.load.txt`. Inputs and machine provenance
are adjacent. Percentages always divide by **all sampled thread CPU within the
workload's retained window**, not only first-party CPU. CPU time is not latency.

[observed] `raw/ID.json.gz` is the original samply profile. All six files are
below 1,000,000 bytes. `raw/ID.addresses.json.gz` stores exact address-level
symbolication, including inline source locations and named import stubs.
These files make summary regeneration independent of the product build.
The larger expanded stack files remain only in the private clone's
`census-raw/` directory; none is committed. Regenerate recording commands are
in [WORKLOADS.md](../WORKLOADS.md).

## Offline analysis

[observed] From the Laser root, using Python 3 with no extra dependencies:

```sh
P=experiments/0006.043-census/snapback4/profiles
# OUTPUT is an existing directory inside the private clone, to keep generated
# multi-megabyte stack files out of the Laser worktree.
OUTPUT="$HOME/projects/laser-lanes/_src/snapback4/census-analysis"
mkdir -p "$OUTPUT"
cp "$P/raw/"* "$OUTPUT/"
python3 "$P/summarize.py" "$OUTPUT" "$OUTPUT"
python3 "$P/loops.py" "$OUTPUT" "$P/loops.json" "$OUTPUT"
```

[observed] `summarize.py` expands physical frames plus DWARF inline frames,
outermost to innermost. It weights each retained sample with its **positive
`threadCPUDelta` in microseconds**. Zero-CPU waiting samples are excluded;
wall-time `weight` values are not treated as CPU. A delta covers the preceding
sampling interval and is assigned to its current stack. Window edges can thus
have about one sampling interval of attribution uncertainty.

[observed] Function self CPU is the innermost inline frame; function inclusive
CPU counts each distinct `(category,function)` once per stack, including
recursion. Categories distinguish product `src/`, source-unlocated product
symbols, fixture/harness code, dependency/std code, allocator APIs/implementation,
system code and unresolved PCs. Std generic instantiations containing `Value`
remain dependency code when their source is std. Derived Serde implementations
located at a product type are first-party; the underlying parser and collections
remain dependencies. Allocator classification includes Mach-O malloc/free stubs.
System memcmp/memcpy time remains system time, even when called by product code.

[observed] A loop is attributed only when an expanded frame's exact source
file and line falls within its reviewed lexical span, including descendants.
`self_us` counts a first-party leaf **inside that span**; `inclusive_us` counts
all leaf categories below it; `first_party_under_us` counts first-party leaves
anywhere below it. These are different quantities. Nested loop rows overlap.
The frozen selection is `loops.json`; `loop-candidates.json` preserves discovery
spans, including candidates below the 30-loop cap. Source-unlocated frames are
reported but never guessed into a loop from their function name alone.

## Resolving new recordings

[observed] Preserve the private product clone and its debug build. Then run:

```sh
P="$HOME/projects/laser-lanes/d2-snap/experiments/0006.043-census/snapback4/profiles"
RAW="$HOME/projects/laser-lanes/_src/snapback4/census-raw"
python3 "$P/symbolicate.py" "$RAW"
python3 "$P/summarize.py" "$RAW" "$RAW"
python3 "$P/loops.py" "$RAW" "$P/loops.json" "$RAW"
```

[observed] `symbolicate.py` starts its own local `samply load` child on port
39273, loads a profile copy **without** its `.syms.json` sidecar, queries the
local `/symbolicate/v5` endpoint per address, and terminates its own child.
It uses `otool -Iv` to resolve 12-byte arm64 Mach-O import stubs. It contacts no
remote symbol service. Existing address files are reused, with import-stub
naming refreshed. Remove only a chosen private `ID.addresses.json.gz` to force
fresh DWARF resolution. The record-time `--unstable-presymbolicate` sidecars
are intentionally not used: they collapse inline locations by function symbol.

[inferred] Optimized DWARF can omit a line or assign instructions to nearby
lines. Lexical-loop shares are therefore sampled lower bounds when a source
location is absent, and not instruction-accurate accounting. A reported zero
self share means no directly attributable CPU was sampled there, not zero cost.
No confidence interval, speedup, production throughput or whole-product traffic
weight is claimed. The freeze ranks measured inclusive shares; it does not
promote dependency time or administrative loops into parallelizable work.
