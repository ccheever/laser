# Experimental comparison

The first slice uses caller storage and no heap in K. The native harness
links the unmodified crate and the generated ABI. The linker executables
came from the Rust toolchain via a local PATH entry. Clang initially
reported `invalid linker name in argument '-fuse-ld=lld'` and then
`unable to execute command: posix_spawn failed: No such file or directory`
for the versioned Wasm linker. The script supplies that alias under scratch.

Baseline rule chosen before measurement. Compare repeated matched calls on
resident input, alternating optimized implementations, retaining all samples
and checking output. Report process peak RSS and elapsed time without a
production parity claim. No host callbacks in this comparison.
The direct dash test matched 7168 inputs. Lean approved 14 of 14 sites on both widths. Baseline workload is validating one encoded path with dashes. Direct u32_to_f32 failed with pilot=Err("Trap(Unsupported(\"binary operand type mismatch\"))") and both native arms returned false. Explicit widening through f64 fixed it.

## Vector replay

The vendored base text snapshot is identified by its original commit
in vendor/base/snapshot. It replaces local UTF-8 validation. Its Unicode
tables increase the Wasm size, and its two tests contribute to the totals.
The harvest includes only operations listed in evidence.json. Rust test
helpers run against the stock implementation. No integration claim.
Harness bring-up failures included `expected item after doc comment`,
`cannot find struct, variant or union type Row`, `use of undeclared type Dynamic`
and `requires panic strategy abort`. Trimming at a declaration boundary,
importing the two types and matching the release panic strategy fixed them.
The path mutation helper now replays 162 Rust results. The test-only K rewrite walks UTF-8 bytes and locates arc flags even without a separator. All three mutation variants were detected.

Compiler update dc92ac9b permits importing flat integer records in native
code. The join still serves Wasm and functions passing records between
files. There are no duplicate declarations to remove.

The second check matched 520 vectors including six catalogues from real
fixtures and two refusals. Rust supplies lowered records. K constructs
catalogue bytes and indices, expands compact paths, estimates lengths
and handles wire I/O. The 16 mutants each failed a replay or private test.
Serde and detailed diagnostic payloads remain Rust.

The integrated check at dc92ac9b passed 33 vector tests (two ignored)
and 17 SDUI host tests with the Rust record functions and catalogue
builder replaced. Six additional refused encodings compare byte-exact
messages. The three-arm replay now runs 526 vectors and rejects 17
mutations. The overflow vectors omit unused tails following counts.
The adapter materializes record tapes on both sides. It proves the
forwarding boundary and makes no integrated performance claim.

The base decimal code is vendored unmodified from the same tree as
base/text. SVG numeric tokens are parsed directly into single precision.
The private helpers for view box, aspect, length and dashes are extracted
verbatim from the Rust source by prepare.py for harvesting.

The lowering slice now compares 602 string inputs plus eight numeric
casts. The Rust adapter passed all active crate and host tests. As with
the rest of lower.rs, the plan traversal supplying these values remains
an open dependency. The base number test contributes to the 105 tests.
