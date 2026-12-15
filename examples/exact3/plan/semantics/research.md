# Plan semantics experiment

**Type:** Research
**Status:** Draft
**Systems:** Exact3, Language, Interop
**Author:** Codex
**Date:** 2026-12-15

[observed] The first slice validated 14 font fixture paths from format.rs
and 70 additional inputs (seed 23 and boundaries). Three arms agree.
Removing the percent or traversal guard failed. Both routines scan
borrowed memory with no heap and constant space. K checks UTF-8 at
the byte boundary using the lead's base snapshot 002. Rust already has
a str. The first standalone rustc link failed with LLVM 23 bitcode in
Apple LLVM 21. Passing -Clto=thin to rustc resolved it.

[observed] bench.csv records 15 rotating triples after three warmups on
the 14 paths repeated 10,000 times. Rust is shipping optimized exact-plan,
K uses its checked binding. Both consume all answers. K loses. The host
boundary, forced UTF-8 validation and compiler are confounded. Keep Rust.
No change to K syntax proposed. Independent Astra, Fable and Neon seats
are open under the brief's review restriction.

## Components

[observed] The K adapter uses the schema group's generated typed readers.
The original fixture constructors from query.rs run in a separate
harness against stock Rust. The same errors include the failing row.
The 20,000-definition case runs through the native ABI because Pilot
limits a single test to five million steps. The 16 and 17 boundaries
run on all three arms. An iterative DFS rechecks the finished child on
return, preserving which parent exceeds depth. Dense region indices
replace two ordered maps. Walk numbers avoid per-use set allocation.
Each region needs three u32s of scratch, each definition four, each
nested use two and the stack 64 bytes, excluding arena slack. These
costs are inferred from layouts. Sparse plans may favor Rust. No
component speedup is claimed. The portable path workload measured
median 1.384 ms Rust and 6.848 ms K. Paired ratios were 3.43 to 6.05
between quartiles with median 4.67. The repeat Rust median was 1.600 ms.

## Semantic checks

[observed] The first word replay passed 63 and failed 3. All arms
disagreed with Rust on a backslash before final LF, CR or FF. Trimming
trailing CSS whitespace before lexing matches Rust on all 66. An
earlier nested word search failed the Lean cutpoint check. A single
scan with a per-word flag passed. A separate function scopes page
scratch on each iteration (LSR1005). Semantic validation uses the
landed code, text and value groups. There is no new exact-num or
external library dependency. Data travels through structural projections.
The 27 differential validations use sample() and timer fixtures from
format.rs, then isolated faults. Unchanged Cargo cases exercise the
larger interaction surface.
