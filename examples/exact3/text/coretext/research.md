# Core Text port study

## UTF-16

[observed] The first slice uses base snapshot 006 text.lsrk unchanged.
The record program consumes the glyph and paragraph TSVs and engine
captures read by fast_path, certify and judge. It compares the two public
arrays and every byte and unit position with Rust, then records the arrays
and sampled queries for the three execution modes. The 419 strings include
empty text, NUL, surrogate pairs and scalar boundaries. This is evidence for
conversion only. It does not replay the containing layout tests.

[observed] [Raw paired samples](oracle/bench.txt) show a loss in all 11
pairs. The two-pass K writer validates and sizes before writing, where
Rust starts with a valid str. Capacity reflects Rust growable buffers
versus caller-preallocated K storage, excluding the adapter's u16 copy.
K writes four bytes per code unit. Neither peak memory nor a speedup
can be inferred from the smaller capacity on this particular sequence.
The machine was shared. The measurement times refill and length
consumption after a full equality pass, excluding index lookup.

[observed] On this Mac the default lld invocation failed to locate system
symbols including bzero and printf. The SDK clang driver in oracle/env.sh
keeps sanitizer flags and omits only the lld override. Cargo's optimized
objects require a matching ThinLTO link.
