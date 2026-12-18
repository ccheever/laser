# Rust controls for the line index

These are disclosed development replays after reading Gold. Both use
the layout, ABI and validation rules in [the brief](../../brief.md).
Neither adds a production implementation.

* `rust.rs` implements both algorithms in Rust with AArch64 NEON
  intrinsics. It contains no assembly. Fit validates two consecutive
  12-word groups together, each with eight vector words and four scalar
  words. A rejected block restarts in fours and then single words.
  As in Gold, all arithmetic that decides acceptance is exact in u64.
  The local vector prefixes use TRN1 and TBL. Hit uses overlapping
  power-of-two windows, a shared suffix of up to 17 halving steps,
  and a final eight-word comparison. Short windows use two overlapping
  four-word comparisons or at most three scalar reads.
* `identity.rs` passes Gold's assembly directly to Rust’s assembler.
  It checks whether Rust can package those instructions unchanged.
  The author of Gold supplied the machine-level implementation.
  This control offers no independent evidence about Rust code generation
  from higher-level constructs.

## Replay from this directory

Run on Darwin arm64. LLVM 22 tools are on PATH below. The temporary
directory holds all objects, test executables and extracted text bytes.

```sh
set -eu
export PATH=/opt/homebrew/opt/llvm@22/bin:$PATH
d=$(mktemp -d "${TMPDIR:-/tmp}/line-rust.XXXXXXXX")
rustc -O -C target-cpu=native --edition=2024 --crate-type=lib --emit=obj rust.rs -o "$d/rustneon.o"
rustc -O -C target-cpu=native --edition=2024 --crate-type=lib --emit=obj identity.rs -o "$d/identity.o"
clang -c ../../gold/asm.S -o "$d/gold.o"
llvm-objcopy --redefine-sym _gold_fit=_rustasm_fit --redefine-sym _gold_hit=_rustasm_hit "$d/identity.o" "$d/rustasm.o"
for name in gold identity rustasm
do
    llvm-objcopy --dump-section "__TEXT,__text=$d/$name.bin" "$d/$name.o" "$d/copy.o"
    cmp "$d/gold.bin" "$d/$name.bin"
done
for name in rustneon rustasm
do
    clang -O3 -mcpu=native -Dgold_fit="${name}_fit" -Dgold_hit="${name}_hit" ../../gold/test.c "$d/$name.o" -o "$d/$name"
    "$d/$name" check
done
printf '%s\n' '#include "check.c"' 'int main(void) { check(); return 0; }' > "$d/shared.c"
clang -O3 -mcpu=native -I../.. -Delm_fit=rustneon_fit -Delm_hit=rustneon_hit \
    -Drain_fit=rustasm_fit -Drain_hit=rustasm_hit -Dgale_fit=gold_fit -Dgale_hit=gold_hit \
    "$d/shared.c" "$d/rustneon.o" "$d/rustasm.o" "$d/gold.o" -o "$d/shared"
"$d/shared"
llvm-size -m "$d/rustneon.o" "$d/identity.o"
llvm-nm -u "$d/rustneon.o"
llvm-objdump -d "$d/rustneon.o"
shasum -a 256 "$d/"*.bin
```

## Observations on rustc 1.97.0, LLVM 22.1.6

Both controls passed [Gold’s checker](../../gold/test.c), including
40,000 randomized extensions, overflow and tie cases, power-of-two
boundaries, guard pages, read-only mappings and invalid shapes.
Both also passed [the shared checker](../../check.c) with their symbols
mapped to two entries. In that run the printed labels elm and rain
refer to the intrinsics and assembly controls respectively. The
other two entries run Gold. No timings were used to select the sources.

The Rust intrinsics object is 2,080 bytes. It has 1,160 bytes of code,
a 16-byte mask, an 18-byte jump table and 64 bytes of compact unwind
data. The disassembly shows leaf functions with no stack use or calls.
All storage belongs to the caller. The safety arguments for the raw
accesses and the dispatch range are in the source.

LLVM fused lane-wise addition into UADALP and then repeated two pair
sums in an earlier version. Reassociating each exact eight-word sum
with ADDP preserves the four UADDLP results for reuse. Rust’s match
dispatches through a byte table. LLVM selects an offset and then adds
it to the search base, using five or six instructions per step. Gold
computes the entry address directly and selects the pointer in four
instructions per step. These differences may affect measured cost.

The original identity object is 1,448 bytes. Object metadata differs
from Clang’s. The 1,052 bytes of text match Gold both before and after
symbol renaming, with SHA-256
`1647ce61311d5109e32a7939ab1ce1aefb9d0a1771179180daa9a5c50c402f86`.
