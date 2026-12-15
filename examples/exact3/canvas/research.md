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
The header-only text scan matched 4096 inputs. Lean approved 13 of 16 sites on both widths. Baseline workload is scanning to the last record for text.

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
