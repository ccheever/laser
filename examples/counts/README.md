# A portable count and a host length

[The K functions](counts.lsrk) add two byte counts with checked u64
arithmetic. The sum can describe a file or a stream larger than one
buffer. At an interface with a 32-bit length, `length32` checks the
precondition before casting. A bare `as_u32` would truncate. The
[driver](check.c) also converts a count to the actual host's `size_t`
after checking `SIZE_MAX`. Rust callers can use `usize::try_from(n)`.
A representable length still needs bounds, allocation and lifetime checks.

At 4,294,967,296 bytes the sum succeeds everywhere. A 32-bit interface
refuses it on either machine. A 64-bit host can represent it. No part of
the test allocates that buffer. The driver checks the returned status
before consuming a result and checks that failures preserve the sentinel.

## Run on native and Wasm32

From the repo root, with a release Laser build, Lean checker, Clang,
wasm-ld and Node on the path, run the following in Bash.

```bash
set -eu
src="$PWD/examples/counts"
out="$(mktemp -d)"
target/release/laser build "$src/counts.lsrk" --release --lean --emit-abi "$out"
(
    cd "$out"
    clang -std=c11 -O3 -I. counts.c "$src/check.c" -o native
    ./native
    clang --target=wasm32-unknown-unknown -ffreestanding -DLASER_FREESTANDING \
        -ffp-contract=off -std=c11 -O3 -I. -c counts.c "$src/check.c"
    wasm-ld --no-entry --export=check_counts counts.o check.o -o check.wasm
    node -e 'const fs=require("node:fs"); const run=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("check.wasm"))); process.exit(run.exports.check_counts())'
)
```

Both processes should exit with status zero. Repeat with
`--force-all-checks` on the Laser build. See the
[width trial](../../llp/0041.003-portable-width.rfc.md) for the
cross-target failure this avoids and the remaining limits.

## When the answer depends on the machine

[Native positions](native_size.lsrk) use the high bit as a tag. With
`0x80000005` as input, `position` should return 5 on Wasm32 and
2,147,483,653 on native64. Both answers fit in 32 bits. A range check
on the final value would miss the difference.

Use these commands on a 64-bit host. Each verification covers one
width. The native test runs Pilot, optimized code and a sanitizer build.
The last command includes a Wasm execution test when wasm-ld and Node
are available.

```bash
set -eu
src=examples/counts/native_size.lsrk
out="$(mktemp -d)"
for target in native64 wasm32; do
    target/release/laser verify "$src" --target="$target" --lean --json
done
target/release/laser test "$src" --target=native64 --json
target/release/laser build "$src" --target=wasm32 --release --lean -o "$out/size.wasm"
cargo test --test cli_excellence target_sizes
```

Use `usize_from_u32(index)` to widen an index and `as_u64(size)` to
obtain a portable count. The reverse operations `u32_from_usize(size)`
and `usize_from_u64(count)` check the range. An out-of-range conversion
fails the call. If the caller needs to retry or return an ordinary
error, test the bound first, as in `fits`. Check inputs before calling
the fixed-width foreign function. A Wasm argument already coerced to
32 bits cannot reveal its original value.

The [trial](../../llp/0041.004-target-sized-integers.rfc.md) supports
scalars and ordinary record fields in a standalone source file.
Indices and collection lengths still use u32. Native builds require
the compiler host to match the requested width. Generated C and Rust
signatures use the corresponding fixed-width types. Pass a typed
temporary for outputs and consume it only on success. Never pass a
cast pointer to a host `size_t`.
