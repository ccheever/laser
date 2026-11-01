# Hoist duplicated LZ4 word-proof helpers into Lz4W.Machine

**Status:** Closed
**Resolution:** [observed] Hoisted duplicated arithmetic, rank stability, finite prefixes and checked word paths into Lz4W.Machine; all slices and headline build with the standard axioms. Distinct P/W periodic statements remain local; see validator-lz4w/SPLIT.md.
**Systems:** Compiler
**Author:** Charlie Cheever
**Date:** 2026-10-31

[observed] The nine LZ4 path slices in `validator-lz4w/Lz4W/Paths/` were
proved in parallel, and each re-proved the same small helpers. The Sol and
Grok proof reviews (`llp/reviews/0002.003.003-decompressor-record.proof.*`)
both flag this as Low. The duplicated helpers are:
- pointer subtraction;
- unsigned-flag construction;
- abstract-rank stability (`walk_stable`);
- the initialized byte-prefix predicate;
- word-list-to-`Segment` composition.

Copies are in `EExec`, `OMachine`, `LArithmetic`, `LCommon`, `SWords`,
`SMemory`, `XMachine`, `WMachine`, `PScalar`, `PPeriodic`, `TMachine`,
`TTransfer` and `REnd`.

[inferred] Hoist one copy of each into `Lz4W.Machine`, and keep
slice-specific instruction tables local. This changes no frozen statement.
`Lz4W.headline` must still build with standard axioms only.
