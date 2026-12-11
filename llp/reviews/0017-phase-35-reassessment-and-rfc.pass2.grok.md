# Panel Review — LLP 0017 / LLP 0017.000 (Pass 2): Grok (`grok-4.7`, `xhigh`)

- **Family:** xAI (Grok)
- **Provider / Runtime:** `grok -p ... -m grok-4.7 --effort xhigh`
- **Date:** 2026-12-11
- **Redacted:** No
- **Method:** Independent blind Pass 2 panel review over frozen [pass2.panel-input](0017-phase-35-reassessment-and-rfc.pass2.panel-input.md); zero visibility into other panel seats.

---

The six Pass 1 decisions still hold. Two load-bearing defects in the revised staging and in the `out` contract remain.

## 1. Step 0 contradicts the hotfix, the hard cap, and Edge 2 priority

Step 0 is titled as the standalone P0 commit, but its scope is the `ParamPassing` rewrite, `inout`/`out` ownership laws, the `@export_abi` guard, restoration of `sha256_compress`, a full `op × width × ParamMode × type × multi-module` matrix, and a 200+ program differential generator. Gate 3.5a (the splits) is after that, and Decision 6 says the Priority-1 Edge 2 witness checker starts only once 3.5a exits. Decision 6 also places that same matrix in Gates 3.5a/b.

That packaging cannot be executed as written:

- The live bug sits in `laser-emit-c` (`emit.rs` at 1,410 lines, 90 left under the 1,500 cap) and the new ownership rejects land in `laws.rs` (1,411, 89 left) and likely `elaborate.rs` (1,382, 118 left). The cap that motivated the splits is on the files the hotfix must edit, and the splits are ordered second.
- Crack 5 says the Edge 3 response is the cheap directed matrix, and that Edge 2 is Priority 1 because unsound deletions hide. A generator of well-typed linear programs is a separate project. Gating the hotfix’s completion on it keeps the silent miscompilation open and keeps the witness checker behind the largest new artifact.
- Section 3 of LLP 0017 and §1.6 / §2 of LLP 0017.000 disagree on which gate actually carries the matrix.

**Change:** pure split commit first (behavior unchanged), which unblocks Edge 2 immediately. Then a hotfix commit whose only product is `ParamPassing` plus directed 3-arm cases for the two historical bugs (`u64` wrap, `inout`/`out` on `Scalar` / `Record` / `Sum` / `FixedArray`) and the new reject rules. Park the generator and the ABI checker in their own gate after the hotfix is green. Keep `ParamMode::In` / `move` identical to today’s `is_large_in_record`; this RFC restates that path as `size > 16` with no equivalence claim, so a well-meant hotfix can change the calling convention of code that is already correct.

## 2. The `out` contract contradicts itself, and zero-init does not make `Sum` safe

§1.1.1 makes `c_param_passing` the single ABI authority for emit, FFI, and Sunfish hashing, and it defines `MutPtr` as `InOut` or `Out` on `Arena*` and `Pool`. §1.1.2 forbids `out` on `AffineRaii` / `LinearProtocol` and allows `out` only on `Copy` types. One function cannot both lower `out Arena`/`out Pool` and reject them. Whichever side an implementer follows, the hash, the caller, and `DropLocal` disagree about who owns the container.

The same bullet says `out` storage is zero-initialized so trap unwinding never observes an invalid `Sum` discriminant. Bitwise zero is a valid inhabitant only for types where that bitpattern is defined to be one. A `Sum` whose first tag is not the all-zero pattern fails the safety claim in the sentence that asserts it: unwinding then reads an invalid discriminant, which is the hole `out` initialization was added to close.

**Change:** the authority function should not return `MutPtr` for `out` on `Arena`, `Pool`, `AffineRaii`, or `LinearProtocol`. That mode is a Tier-0 error. `out` initialization should be a language-level default inhabitant (the variant the spec says is valid), and `Sum` stays out of `out` until that inhabitant is defined and tested on the trap-before-write path in both Pilot and C.

## Verdict

**Ready with minor fixes.** Confidence **76**. The architectural choices from Pass 1 (no `restrict`, no `extern fn`, narrow `std/`, lexical views, friction study, Edge 2 ahead of a Core-C lifter) are consistent. Section 2’s packaging and the `out` ABI paragraph need a revision before implementation; the rest does not.
