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
