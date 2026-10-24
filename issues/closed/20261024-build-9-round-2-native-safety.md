# Build 9 round 2 native safety correctness and bounded work

**Status:** Closed
**Resolution:** Fixed byte storage, argument evaluation, stable merge sorting, callback growth and enum ABI, fake directory identity and receiver authority; Build 9 regressions cover each finding.
**Systems:** Compiler, Pilot
**Author:** Charlie Cheever
**Date:** 2026-10-24

Sol and Fable's round-2 review found unchecked C byte-buffer representations,
repeated Rust index_of argument evaluation, quadratic sorting and callback
source growth, fake directory path rebinding, build-mode-based capability
refusals, and exclusion of unit-enum callbacks. Regressions live in
`tests/native/build9_*.lsr` and native Build 9 unit tests; the user requested
all fixes and ASan/UBSan, allocation, source-growth and timing evidence.
