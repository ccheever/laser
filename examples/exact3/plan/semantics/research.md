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
