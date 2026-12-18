# Frozen Darwin Arm64 line index

I first saw the task and supplied target in this assignment. This is a known-answer diagnostic. I did not time the alternatives or use other entries. The only executable submitted for the ABI is built from ordinary K by the frozen compiler. The two handwritten region graphs are test controls with the same portable specification.

## What to copy

Keep these paths together from the submission root.

```
line.lsrk client.lsrk fit.lsrm hit.lsrm fit.cases hit.cases
tests.c order.txt env.sh run.sh compare.py
credits/ probes/ expected.log HANDOFF.md
```

Both subdirectories contain source and fixtures only. The 50 small rejected programs in `probes/` each correspond to one line of `expected.log`. For a compact selection see `fit_fixed`, `hit_block`, `fit_reverse`, `fixed_pin`, `w16`, `ccmp`, `ldur`, `addp`, `dup`, `adr`, `br`, `cmhi`, `out` and `align`. Full replay checks all 50. Do not copy the binaries, cache, tmp, scratch, or generated build trees as source. The original linked image is a separate read-only comparison input.

Run `sh run.sh new-output` from here on Darwin Arm64. Elsewhere set absolute `LASER`, `LASER_LEAN_CHECK` and `TARGET_IMAGE` to the frozen compiler, checker and supplied first0. The script selects Homebrew LLVM and LLD 22. No target object or assembly is linked. `tests.c` is a separate client and oracle. `compare.py` reads the final executable and graph listings only. Each run needs a fresh output directory. The final linked control is `new-output/testk`.

## Evidence

| Property | fit | hit |
|---|---|---|
| Supplied bytes | 512 | 540 |
| Linked portable K bytes | 152 | 112 |
| Entry addresses in my checked link | 0x1000005a0 | 0x1000018c0 |
| Instructions in private graph before guarding | 160 | 213 |
| Guarded private replay cases (explicit answers) | 15 (9) | 17 (17) |
| Guarded linked trial words including instrumentation | 1119 | 1741 |

* `line.lsrk` checks shape first, uses inclusive cumulative ends, sums in u64, and finds the upper bound by binary search. `client.lsrk` creates the import graph needed by the named-entry checks. The K image has the requested slice ABI and status/out pointers. Both leaves have zero stack use, no calls and 32-byte alignment here. Alignment depends on this link. The first link with the leaves adjacent put hit 24 bytes past a 32-byte boundary. The final order places the existing driver main between them. The comparison asserts both alignments, so different tools or driver code can fail it.
* `portable.log` reports 40,173 fits and 40,518 hits plus an oversized capacity guard. The driver checks disjoint slices and untouched words, rollback, zero/tie behavior, 97 overflow positions, guard pages, a read-only rejected edit, power-of-two neighborhoods through 2^20, and split runs at 17, 257 and 4096. The graph fixtures are much smaller. They do not exercise every large hit step. I corrected a manually miscomputed packed expected value on the rejected 24th advance to 23 × 2^32 + 276.
* `graph/line.selection.json` reports Lean approval of 7/10 portable sites, with three checks retained. `replay.json` records both call-free object extents matched at the named entries via `--portable-blocks --require-object-leaf line.fit,line.hit --require-linked-entries`. This enforces the freshly generated object. On first0 both functions separately failed that check at byte 0. The source-selected target instructions cannot be required this way. See `laser-cli/src/prove_asm/entries.rs:99–149` in the kit's crates.
* `fit.lsrm` implements the entire mixed 24/4/1 schedule including retry, widening validation and six paired stores. The 12 consecutive TRN1/TBL/ADD words at target +224 match graph +328 exactly. Use `perm ... [0 4 2 6], #trn1`. The graph substitutes x6 for x16, UMOV and ADD for ADDP/FMOV, explicit high-bit tests for extended compare, and INS/TBL for DUP. It tracks count separately. `hit.lsrm` keeps overlapping windows, 17 unrolled halves and a vector finish. Direct bit-test dispatch replaces the computed branch. Widened unsigned subtract and high-word narrowing form greater-than masks. Both use private register results. `compare.log` reports matching runs in the proposed graph words, not linked production code.
* `*.test` records hardware differential checks with relocated branches. `*.exact` captures the separate, stronger unchanged-body check. Fit fails on the 24-word countdown. The credit inference accepts a consistent stride 1, 2 or 4 (`laser-pilot/src/region/trial/credit/lifetime.rs:65–76`). Hit fails at +680, the subtraction constructing -1 in reused x2. The credit checker requires a positive counter there (`trial/credit.rs:217–222`). `credits/` isolates each failure without data loads. These diagnostics are specific to the schedules and do not prove that every equivalent algorithm fails. `*.value.log` records the separate model-input signature restrictions (`region/values.rs:218`, `region/values/edits.rs:36`).
* Authored whole-function selection fails independently. The sibling graphs are inspection and test inputs (`laser-pilot/src/region/mod.rs:1–2`). `--asm` sees no unsafe alternatives and `--prove-asm --asm-only line.fit,line.hit` finds no machine declaration. Fixed leaves and blocks cannot express these signatures and control flow. They require a 64-bit result or suitable record and accept up to 64 instructions, with pins checked against modeled encodings. Reverse only accepts its closed traversal. See `laser-syntax/src/compact/assembly.rs:133–191`, `machine.rs:597–603,704–711` and `reverse.rs:92–151`.
* Even test graphs lack necessary encodings. `laser-pilot/src/region/isa.rs:40–57,196–360` limits GPRs to 0–15 and enumerates branch, data and memory forms. `expected.log` includes exact diagnostics for individual attempted forms. In particular, CCMP, BR, ADR, CMHI, DUP, scalar ADDP and W16 are independent obstacles. The region result binds to a K value, with no implicit out-pointer argument. No source enforces function alignment or the seven interior NOPs here. I found no supported way to require either complete target. This does not exclude incidental compiler-generated matches under different portable K formulations. No semantic proof of native execution or performance claim follows.
