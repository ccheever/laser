# How much does a public operation cost?

The [K source](../request.lsrk) exposes `cardinality` through two
modules. The computation lives in [Ibex3's four-word counter](../../../ibex3/bytecode/words.lsrk).
This trial keeps the guard, portable body, source modules and
ordinary exports. It changes the compilation boundary, the way
the host receives a result and finally the registers named in K.
See [LLP 0049.010](../../../../llp/0049.010-facts-across-calls.research.md#what-did-the-new-controls-buy).

## Use the controls

In a fresh checkout on Arm64 Darwin, install the dependencies
in the [parent example](../README.md#run) and set `LASER`,
`LASER_LEAN_CHECK` and `IBEX3` as described there. Use matching
Clang, llvm-link, llvm-ar and llvm-objdump. From this directory
the following builds the original operation and its secondary
entry. There is no requirement to change its K source.

```sh
work=$(mktemp -d)
cp ../request.lsrk ../parts.lsrk ../../../ibex3/bytecode/words.lsrk "$work/"
"$LASER" build "$work/request.lsrk" --release --prove-asm \
  --asm-for cardinality --codegen-group request,parts,words \
  --value-result request.cardinality,words.length \
  --require-object-leaf request.cardinality,request.value_cardinality,request.process \
  --emit-abi "$work/out" --static-lib "$work/out/lib.a" --json
```

The generated Rust function `value_cardinality` returns the usual
checked `Result`. The C entry returns a two-field struct. The
original `cardinality` and its output pointer remain available.
The operation choice still follows the K calls. Grouping permits
LLVM to optimize through them. The leaf demand checks an object
independently. Read `selection.json`, its `native.object_leaves`
and the accompanying listings. An offset of zero is valid.
`null` means no selected sequence was required there. The build
assumes a closed static link with these definitions. The object
check does not follow register values or verify that link.

## Reproduce the experiment

```sh
unset CARGO_TARGET_DIR
python3 -B study.py "$work/run" "$IBEX3"
python3 -B observe.py "$work/run"
python3 -B summary.py "$work/run"
python3 -B cost.py "$work/run" > "$work/cost.csv"
```

Use `python3 -B summary.py` alone to analyze the recorded
[application](apps.csv) and [transaction](times.csv) runs.
[Cost data](cost.csv) uses a fixed prefix, a single entry client,
and two build orders. RSS is the maximum resident size in bytes
reported by Darwin `time -l` for each build command. It is not
a sum over processes. Text counts the linked `__text` section.
The extra output fields list archive members pulled in by the
linker before stripping. Builds start in new directories with
dependencies already built.

The recorded run used an Apple M5 Ultra, macOS 27.2.1, Clang and
LLVM 22.1.8, Rust 1.99.1 with LLVM 23.1.1, and the Ibex3 source
pinned by [apps.py](../apps.py). K uses Clang's ordinary host
target at `-O3`. Rust uses the native CPU, optimization level 3,
fat LTO and one codegen unit in the host. The two compilers do
not share an LLVM version. [Opaque Rust](opaque.rs) is a
separate native object with the same C interfaces, compiled
for the native CPU without host LTO. It uses the K provider's
generated Rust wrappers with symbols renamed. It checks input
length and relies on a valid slice and disjoint output like
`words.length`. The public K pointer wrapper adds an explicit
overlap test. The pair has no caller-supplied output.

## Two live-set scans

[The driver](../apps.rs) obtains 7,616 live sets from mini-react-runtime
and 6,266 from sloppy-react-dashboard through the Ibex3 analyzer.
Each arm sums their population counts. It checks every set and
all prefix lengths 0 through 256 individually, checks short
inputs separately and compares timed digests. Timing includes
obtaining words from each set except where explicitly prepacked.
It excludes compiling, analyzing and collecting the sets. These
are application-derived operations, not end-to-end app timings.

Each table cell gives a paired time ratio and 95% bootstrap
interval. Smaller favors the first arm. Within each of four
archive orders, use the median of within-process ratios, then
the median over links. Resample links and paired processes
within links 4,000 times. The driver rotates and reverses the
measurement order over 56 processes per link, 28 arms. Four
orders only sample a little of the possible layout variation.
The intervals are descriptive, with no multiple-testing adjustment.

| Experiment | Mini | Dashboard |
|---|---|---|
| Repeat separate build A/A | 0.997 [0.982, 1.011] | 1.001 [0.982, 1.016] |
| Grouped / separate pointer | 0.624 [0.610, 0.639] | 0.632 [0.573, 0.644] |
| Grouped / separate second LLVM pass | 0.624 [0.613, 0.638] | 0.632 [0.617, 0.638] |
| Grouped / renamed grouped provider | 1.000 [0.997, 1.013] | 1.001 [0.996, 1.010] |
| Grouped / partial pointer | 0.999 [0.997, 1.001] | 1.000 [0.999, 1.001] |
| Separate pair / separate pointer | 0.707 [0.653, 0.756] | 0.705 [0.675, 0.715] |
| Grouped pair / grouped pointer | 0.662 [0.617, 0.714] | 0.668 [0.604, 0.735] |
| Provider pair / pointer, separate | 0.842 [0.757, 0.917] | 0.853 [0.790, 0.905] |
| Provider pair / pointer, grouped | 0.873 [0.793, 0.916] | 0.838 [0.775, 0.910] |
| Grouped pair / grouped provider pair | 1.000 [1.000, 1.003] | 1.000 [0.999, 1.001] |

`root` and `repeat` are separate builds. `round` recompiles the
generated C to bitcode and back independently for each module
and links a separate experimental archive. Its compiler report
applies to the original archive only. `partial` joins request
and provider, `all` also includes parts. `moved` and `shift` use
a relocated, renamed provider without and with grouping. For the
forwarder, `solo` and `value` are the separate and grouped pairs.
The direct provider controls are `provider` and `provider_all`
for the pointers, `provider_solo` and `provider_value` for pairs.

The `root` pointer entry occupies 144 bytes, includes a 48-byte
stack frame and calls `length`. The grouped entry occupies 112
bytes and retains the overlap test. The separate pair occupies
56 bytes with a 32-byte frame and calls `length`. The grouped
pair occupies 60 bytes without a frame. Both grouped forms
contain the selected six words. Code size alone ranks the two
pair entries in the wrong order.

## Change registers in K with the compiler frozen

[The study](study.py) changes the existing block declaration
and its assembly operands together. The portable function is
unchanged. Each variant must pass its own model, leaf and word
checks. These are the exact inputs and outputs to try.

| Arm | Input and load base | Output and final destination |
|---|---|---|
| `value` | x9 | x10, w10 |
| `pin` | x9 | x1, w1 |
| `baseptr` | x0 | x10, w10 |
| `direct` | x0 | x1, w1 |

| Paired comparison | Mini | Dashboard |
|---|---|---|
| `pin/value` | 0.965 [0.927, 0.986] | 0.956 [0.929, 0.972] |
| `baseptr/value` | 0.946 [0.903, 0.971] | 0.940 [0.910, 0.967] |
| `direct/value` | 0.921 [0.906, 0.962] | 0.921 [0.904, 0.943] |
| `direct/root` | 0.368 [0.354, 0.393] | 0.369 [0.357, 0.384] |
| `direct/hand` | 0.996 [0.980, 1.006] | 0.999 [0.991, 1.002] |
| `direct/extern_pair` | 0.945 [0.918, 0.990] | 0.934 [0.921, 0.975] |
| `direct/shipping` | 1.004 [0.933, 1.089] | 0.973 [0.922, 1.049] |
| `direct/set_neon` | 1.998 [1.859, 2.202] | 1.895 [1.789, 2.169] |
| `packed/shipping` | 0.521 [0.514, 0.530] | 0.527 [0.521, 0.538] |
| `packed/rust_neon` | 1.036 [1.025, 1.044] | 1.044 [1.031, 1.050] |
| `fill/shipping` | 1.222 [1.180, 1.254] | 1.241 [1.194, 1.268] |

`hand` uses Rust assembly with the same six instructions as
`direct`. [The linked comparison](observe.py) found the same 14
instruction words in both full functions in all four executables.
The first two words test the length. The next six perform the
operation, followed by a zero status and return. The remaining
four handle failure. The eight instructions surrounding each
call in the timing loops matched as well, including copying 32
bytes to the stack, testing the status and consuming the result.
The call itself has a different displacement. This check is
specific to this toolchain and layout. Different code can be
correct and fail this comparison.

`extern_pair` and `extern_pointer` use Rust SIMD intrinsics
behind the same external interface. `rust_pair`, `rust_pointer`
and `separate` are same-crate non-inlined Rust controls, where
the optimizer can still see definitions. `shipping` uses the
unchanged `RegSet::len` method, `set_neon` permits Rust to
inline a paired vector count over each set. `packed` uses one
K call on already contiguous words, `rust_packed` counts the
same words with ordinary Rust and `rust_neon` uses paired
vectors. `fill` charges K for filling reusable scratch, 243,712
and 200,512 bytes respectively. No per-set arm needs this extra
array. The harness reserves it once outside timing.

An earlier 24-arm run suggested a 5–7% gap to `extern_pair`
before adjusting registers. In this 28-arm run `value/extern_pair`
was 1.015 [0.999, 1.043] and 1.034 [1.000, 1.083].
Adding more arms changes layout and scheduling. Compare within
a run. Byte identity is stronger evidence about this one entry
than a narrow timing interval. Neither establishes parity for
the surrounding subsystem.

## Transactions with validation and editing

The [transaction](../run.rs) uses the same public K functions
in a synthetic workload. Each arm passes 10,000 cases checked
against an independent bit-by-bit oracle. Four links each run
48 processes with 12 arms, varying offsets. Timed values and
complete mutated buffers must agree. The register trials above
apply only to the live-set scans. `process` still uses the
original pointer-output operations. `plain` requests grouped
portable K. `combined` writes the OR and sum together before
any edit. In Rust, `rust` has three non-inlined helpers,
`unfused` allows inlining with separate passes and `fused`
uses the combined algorithm.

| Input | Grouped / separate K | Grouped / unfused Rust | Combined / grouped K | Combined / fused Rust |
|---|---|---|---|---|
| 64 valid | 0.786 [0.759, 0.795] | 1.093 [1.087, 1.119] | 0.893 [0.888, 0.959] | 1.057 [1.054, 1.136] |
| 4,096 valid | 0.980 [0.977, 0.982] | 1.037 [1.013, 1.117] | 0.815 [0.813, 0.826] | 1.006 [0.982, 1.185] |
| 65,536 valid | 0.996 [0.994, 0.998] | 1.059 [1.028, 1.080] | 0.813 [0.809, 0.816] | 1.094 [1.060, 1.115] |
| First key invalid | 0.958 [0.936, 0.970] | 0.854 [0.806, 0.917] | 2.192 [2.093, 2.243] | 1.069 [1.042, 1.195] |
| Last key invalid | 0.958 [0.941, 0.970] | 0.877 [0.804, 0.927] | 2.183 [2.090, 2.245] | 1.116 [1.043, 1.194] |

The invalid cases both use 4,096 elements. Computing the sum
on a failed request wastes work. Keep both source algorithms
in the trial. These results give no basis for automatically
fusing every validation loop.
