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
