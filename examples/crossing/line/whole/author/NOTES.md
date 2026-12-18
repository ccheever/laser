# Frozen whole-procedure replay

This was a disclosed translation of the supplied `asm.S` into K machine companions for `line.lsrk`. I read the kit README, reference and K source and inspected the supplied image statically with LLVM tools. I used no compiler source or edits and ran neither the target nor any candidate. Times below use the kit host clock on 2026-12-18 UTC. First kit listing was at 11:20:41, both first linked queries succeeded by 11:21:06, and the register control was complete by 11:21:16. The separate byte check completed at 11:21:32. No blocking issues.

## Attempts and observations

- `expand.py` preserves the disclosed ordinary instructions, translates alignment and labels, lists the full write sets, and expands the 17 four-instruction search steps. Each stride is a literal or a shifted immediate. The ADR displacement is −448 bytes. The computed branch has 18 destinations including the final eight-word window. The largest friction was manually accounting for dispatch targets and offsets. The local expansion made these mechanical.
- Both procedures passed the first linked query. I removed a stray comment about the hit arguments from the fit footer and rechecked fit. The emitted entries occupy adjacent ranges up to the following symbol, as listed by `llvm-nm -n target`. Fit occupies 128 words at 0x100001000, with seven internal alignment NOPs at 17–23 and a final NOP at 127. Hit occupies 135 words at 0x100001200, ending at 0x10000141c. The declared clobbers exactly match the union of inspected writes in each procedure.
- For a separate author control I assigned the vector broadcasts in fit to v18 and v19 in place of v28 and v29. Both new temporaries are unused caller-saved vector registers. Each is defined by DUP and consumed by one ADD in the same block. There is no intervening branch or live range conflict. Inspection accepted the change. Only words 68–71 differ. All inspected rows and clobbers match after the renaming. The linked demand on this alternate correctly returned exit 1 at word 68.
- `verify.py` independently packs the inspection words little-endian and compares each entire interval to the image, including padding. It checks clobbers, dispatch edges and the register change. The comparison covers 512 + 540 = 1,052 bytes.

## Replay

Run in this directory with the pinned tools.

```sh
export PATH="/opt/homebrew/opt/llvm@22/bin:/opt/homebrew/opt/lld@22/bin:$HOME/.elan/toolchains/leanprover--lean4---v4.36.0/bin:$PATH"
python3 expand.py
./laser query entry line.lsrk fit.lsrm --symbol-prefix gold_ --require-linked-entries target --json >fit.json
./laser query entry line.lsrk hit.lsrm --symbol-prefix gold_ --require-linked-entries target --json >hit.json
./laser query entry line.lsrk fit-registers.lsrm --symbol-prefix gold_ --json >fit-registers.json
python3 verify.py
# This last command must fail at word 68.
./laser query entry line.lsrk fit-registers.lsrm --symbol-prefix gold_ --require-linked-entries target --json >fit-registers-negative.txt 2>&1
```

## Limits

The disclosed reference supplies the algorithm and schedule. This exercise establishes expressibility, linked byte identity and local register control. It supplies no independent algorithm, timing, runtime binding or production selection. The query leaves access bounds, termination and equivalence open. In particular the hit algorithm assumes ordered cumulative ends. The dispatch calculation relies on trusted operand encoding, register flow and inferred bounds. No unproved code was executed.
