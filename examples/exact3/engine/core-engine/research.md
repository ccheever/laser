# Core engine port observations

## Inset border colour

[observed] The lead slice starts with src/border.rs. The ABI is a u32
colour and a boolean. One K call reads a 1,024-byte immutable binary32
table, computes luminance and shades the channels, retaining alpha.
The fixed input domain makes the nonlinear operation a constant table.
The offline Decimal calculation in oracle/linear.py rounds intermediate
binary32 operations and never calls Rust. The committed table builds
without access to Exact3. No heap storage or host services are required.
The normal Rust path calls powf for channels above the linear breakpoint.
Its no-std libm alternative has no separate comparison here.

[observed] The 264 rows include both colours from the private test's
border, black, white, channel boundaries, threshold neighbours and a
deterministic LCG. The native exhaustive comparison tests both directions
for all 16,777,216 RGB codes with one alpha per code. It establishes
agreement on this host. See [evidence](evidence.json) for all three arms,
the Wasm export and the mutation counts. Initially the change to a 0.015
threshold survived with “16/16 passed”. Adding neighbours on each side
of the cutoffs killed that mutation. The first direct rustc call reported
E0514 because Laser and Exact3 select different toolchains. Resolve rustc
from the Exact3 root. The stock library baseline passed 89 with 4 ignored.

[observed] The benchmark is 500,000 colours per sample with alternating
shadow mode, one warmup, nine alternating-order pairs, equal checksums,
and median elapsed ns including the ABI. On Linux x86_64 the initial
medians were 15,732,108 Rust and 8,807,732 K. See [pairs](oracle/bench.tsv).
Both paths use scalar temporaries, zero per-call heap allocation. K spends
an additional 1,024 bytes in ROM. The standalone K Wasm module was
3,204 bytes. These are storage baselines, not process RSS or a shipping
comparison. The algorithm differs and this shared machine supplies no
noise control. Keep production Rust.

[observed] A native consumer imported CeStackInput from types.lsrk and
passed a three-arm probe at dc92ac9b. The same declaration is usable by
other groups without copying the type. Passing a whole row to a helper
across a file boundary still requires joining or scalar parameters.

## Scene visitor

[observed] The scene build request loop in paint/sides.lsrk chooses Cargo
directives and paths. The adapter supplies the requested environment values
and file operations. In scratch the stock build script and adapter produced
identical stdout and identical 7,683-byte visitors on all eight flag settings.
Twenty-two small catalogues exercise empty and missing tables, Unicode,
duplicate keys, omitted fields, ordinary and sparse features, and invalid
JSON. Unsupported features and malformed inputs refuse publication. The
adapter reports the failed step, losing the original panic text. The schema
compiler has a 64-level nesting bound. The oracle compares failure status
and absence of output on these inputs. It does not assert equivalent stderr.

[observed] The JSON image comes from the unchanged schema compiler,
schema types, number and common helpers, and base snapshot 002 (text
and number). Dynamic field lookup reads the image in K. The schema
reader for immutable SC_ROM cannot take a runtime image. The lookup
here accepts a slice instead. The working buffers are host loans. A
failed generation discards them. K selects the size and checks lengths.
The budget is 16 times the input plus 1,024 bytes each for two byte
buffers, plus a u32 reference buffer. This is a build-time path.

[observed] The adapter replaces bodies in scratch only. The first
dependent run passed 41 exact-engine-worker tests. The unmodified engine
suite failed at compilation, reproduced with stock Rust alone.

```text
error[E0063]: missing field `clipboard` in initializer of `Links`
 --> engine/core-engine/tests/../../core-link/tests/fixtures/body.expr:1:1
  |
1 | exact_core_plan::Links {
  | ^^^^^^^^^^^^^^^^^^^^^^ missing `clipboard`
```

[observed] The pinned emitter supplies a fresh fixture in a separate
diagnostic run. That run does not establish rung 3. No tests are edited.
