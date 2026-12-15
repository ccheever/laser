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
