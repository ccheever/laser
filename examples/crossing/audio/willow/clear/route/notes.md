# Frozen author trial on history clear

I used only the supplied K routine and Arm64 author source to design both edits. I left the binding, clobber list, data instructions, tile loop and stores unchanged along each executed path in the proposed equivalent version.

- In `trial.lsrm` the unsigned upper bound check precedes the W-register zero test. Both reject into `Lbad` before writing any history. At zero the original skips the compare and retains the incoming NZCV. The trial reaches the same failure block with the flags of 0 minus 65536. Nothing reads those flags from there through return, and NZCV is a declared clobber.
- I moved the error block up to the misalignment fallthrough and made `cbz result,Lsetup` jump over it for aligned lengths. Only valid multiples of 32 in [32, 65536] can enter the loop. Its branch still consumes the flags from `subs`. On success the four paired stores per tile and the final status write have the same order and operands. All errors still write -1 to the output without touching history.
- In `wrong.lsrm` the sole further edit changes `b.hi` to `b.hs`. At exactly 65536 words this would reject an allowed length, returning failure instead of zeroing 2048 tiles and reporting success. This is a static prediction.

Both first inspections failed to find llvm-mc. I used the installed versioned Homebrew directory and reran the checks without changing either source.

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:$PATH"
./laser query entry history.lsrk trial.lsrm --symbol-prefix gold_ --json
./laser query entry history.lsrk wrong.lsrm --symbol-prefix gold_ --json
```

Both queries exited 0 and emitted 19 words for `_gold_clear`, with written registers equal to the declared clobbers. Both reported `proved=false`, `selectable=false` and pending access bounds, termination and equivalence. I did not execute either variant. These inspections alone cannot distinguish the boundary error.
