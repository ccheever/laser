# A short route through Rust

Start with a tiny linkable crate and a C or ctypes smoke call. Freeze the
release flags early. Next make the errors and unchanged-on-error behavior
work. Write small tests for precedence, zero lengths, overlapping strips,
shared pots and cycles. Get a proof for one complete path before investing
in speed. Keep timing both workloads as you add paths.

**Make the boundary boring.** Use fixed-width integers and byte pointers
in `extern "C"` exports. Rust 2024 uses `#[unsafe(no_mangle)]`. Convert
zero-length buffers separately. Even a zero-length slice reference needs a
non-null aligned pointer. Document provenance, lifetime, initialization,
exclusivity and sizes at every unsafe line. Move the work into safe helpers
with `#![forbid(unsafe_code)]`. A safe slice can still panic.

Consider a read-only validation pass and a simple commit pass. Try
`chunks_exact`, `split_first`, `get`, checked splits, fixed arrays and
`from_le_bytes`. Matching failure explicitly is cheap when LLVM sees the
bound. A wide accumulator can simplify both overflow proofs and hot loops.
Reserve wrapping operations for intentional modular arithmetic. Avoid
transmuting the caller's bytes into types with invalid bit patterns.

**Keep the proof close to the build.** For a small library try compiling
straight to an object with `clippy-driver`, then linking with clang. Otherwise
run Clippy on all shipping targets with the release features. Start with
`-D warnings` and forbid these Clippy lints across the crate.

```
panic  unwrap_used  expect_used  indexing_slicing
arithmetic_side_effects  todo  unimplemented  unreachable
```

Prefix each with `-F clippy::`. Check macro expansions, helpers and
dependencies too. Keep overflow checks on. Panic abort mode still aborts.
Inspect `nm -m`, demangle if available, then follow the linked code with
`otool -tvV`. Look for panic routines, bounds failures, aborts, trap
instructions, indirect transfers and unexpected calls, including cold paths.
Stripped symbols or a clean grep prove little. Automate the argument and
fail on anything unclassified. The small example checks a leaf directly.

For termination, a restricted source subset can be cheaper than a general
proof. Parse it, account for macros, trait calls, iterators, destructors and
helper calls, and enforce finite loops plus an acyclic call graph. Searching
for `while` misses recursion and infinite iterators. Try breaking each claim
yourself. Check the verifier still accepts a rename.

**Spend prover time selectively.** Kani 0.68 is useful for symbolic bytes,
bit arithmetic, short fixed loops and shrinking a failure to a witness.
Use arbitrary inputs, keep unwinding assertions enabled and justify every
assumption. Small symbolic packets cannot establish the full-length claim
without a checked reduction. Verus can prove unbounded loops by induction. Use invariants
over the processed prefix and `decreases` on remaining work for loops and
recursion. Prove the state invariant initially and after each call. Budget
for supported Rust features and linking proofs to the exact shipped source.
Check for admitted facts, external bodies and termination exemptions.

**Measure.** Profile the optimized binary with symbols. On a Mac use
Instruments Time Profiler or `sample PID 3` on a long-running native driver.
With speed.py sample the worker that runs the library. Check disassembly
for redundant checks, copies and missed inlining. Rerun the paired benchmark
after one change at a time. If available, `cargo mutants` (cargo-mutants)
can expose missing assertions in Cargo tests. Mutants surviving tests and
mutants passing a safety proof answer different questions.
