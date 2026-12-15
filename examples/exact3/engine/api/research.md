# Engine API study

[observed] The arrival slice passed three arms, Wasm and 10,009 differential
cases. Both seeded edits failed on all three arms. A pair of complemented
u64 fields needs no heap and preserves negative zero. This establishes
value semantics only. The first offline build reported “can't checkout
from 'https://github.com/expo/ibex3': you are in the offline mode”.
One locked Cargo fetch resolved it. Clang reported “posix_spawn failed:
No such file or directory” for wasm-ld-21 until the scratch link. The
first oracle links reported E0514 and “requires panic strategy abort”.
Use the Exact3 toolchain and its release panic convention.

## Measurement plan

Before measuring, compare optimized native Rust and K admission of a
mixed stream of binary64 readings. Return complemented finite ingress
or zero and check every result before timing. Alternate order after warmup.
Report raw elapsed ns, median paired change, spread, repeat Rust as noise
control, live input storage and heap allocations. Include the K ABI.
No inference about whole-engine performance.
