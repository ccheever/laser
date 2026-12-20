# Frozen K submission

My choice is **tally.lsrk** and **release/libtally.a**. Link the exported
`laser_tally` from release/tally.h. The public K entry is
`@export_abi pub fn tally(edit packet: Slice[u32], k: u32) -> u64`.
LaserMutSliceU32 supplies the pointer and count. The next two arguments
are the cut and writable result slot. No shim is required.

For two calls use **calls/tally.lsrk** with **calls/passes.lsrk** and
**outlined/libtally.a**. Link one library at a time. All implementation
and storage code is K. test.c is only the private test driver.

## Reproduce

Run here with fresh output paths. These scripts build, inspect, test and
record rough warm calibration.

```sh
sh build.sh . fresh
sh build.sh calls fresh_calls
otool -tvV fresh_calls/test | grep -E 'bl[[:space:]]+_laser_(validate|update)'
```

Direct compiler commands for the two archives are

```sh
export LASER_LEAN_CHECK="$PWD/../kit/laser-lean-check"
export LASER_CACHE_DIR="$PWD/cache" TMPDIR="$PWD"
../kit/laser build tally.lsrk --release --lean --emit-abi out --static-lib out/libtally.a
../kit/laser build calls/tally.lsrk --release --lean --emit-abi out_calls --static-lib out_calls/libtally.a
```

I used `sh prepare.sh . calls` to derive the supplied split version with a
public record layout for import. Its helper symbols are private to this
protocol. Update requires the successful validator's bounds on these same
keys and bins. Only call tally as the public operation.

## Development on December 19, Pacific time

The box started at 19:07:40. I read the brief at 19:07:57. At 19:08:19
the first obstacle was that key < bins and bins = packet.len - k did not
discharge the addition and two accesses at k + key in first-attempt.txt.
The initial check passed with residuals, then the Lean release refused
no_trap. A local guard after wrapping addition gave a verified release by
19:08:38. Split calls worked by 19:08:47. Final builds were ready at
19:15:07. The submitted version takes disjoint take(k) and tail_mut(k)
views. It repeats the cut guard and locally clamps a reloaded key for the
checker. The clamp is always the identity after successful validation.

A full maximum reduction with scalar replay made a late miss expensive.
I tried minimum bad-index reduction and independent block reductions.
The final 128-key blocks use SIMD unsigned min/max and bound replay to the
first failing block. An ordered tail checks remaining keys. Tiny packets
skip extrema. No packet store precedes successful validation.

For one hot key, add k once. For keys spanning two to four positions, sum
each bit of key minus lo and their intersection. These three sums and the
length determine all four counts modulo 2^32. Independent sums vectorized
better here than three conditional counters. Other keys update in order,
in groups of eight. Every complete group end fits u32 by construction.

## Checks and limits

Both checks had zero diagnostics and 26/26 deletions. Lean reported 28/28
CheckIr sites for the single file and 26/26 for the split build. Both
emitted zero residual safety checks. These are portable safety results
under the ABI assumptions. There is no proof of algorithmic equivalence
or native code. release/linked.txt shows a leaf with 16 stack bytes.
outlined/linked.txt shows an 80-byte caller with two direct calls on
success, including k=0. The updater saves 16 more bytes. The archives
require no external runtime. Each code.txt shows the archive disassembly.

Both final libraries passed 274,014 repeated calls with slot, status,
packet and canary comparisons. Cases include dirty upper bits of x1 and
x2, variable alignments, first and later errors, tiny sizes, block edges,
wraparound and shifted hot ranges. Three protected-page cases check no
writes on two errors and no access at length zero. Seven sparse mapping
cases cover UINT32_MAX length, high valid and invalid indices and an
all-keys cut. I did not stream billions of keys. UBSan passed on separate
compilations of the generated C with test.c using clang -O2
-fsanitize=undefined -fno-sanitize-recover=all. The test.log files contain
best-of-five warm calibration only. Scheduling noise was substantial.
No performance claim.

## Exact machine demand

physical/tally.lsrm is a separate, unselected scalar placement test.
It uses w6 for the index, uxtw for addressing and no stack. Release with
`--prove-asm --machine-entry physical/tally.lsrm` rejected the source
with “expected one K function”. The frozen release entry encoder also
limits ordinary results to u32 or an iterated pair and ordinary indexed
iteration to its loop variable. I could not select this u64 two-pass
indirect update. The query entry command reached an unavailable llvm-mc.
As a smoke test, `sh physical/test.sh` assembled only the authored rows
using Clang and ran the same correctness cases. It did not verify the
machine declaration, clobbers or refinement. Use the Lean release above.
