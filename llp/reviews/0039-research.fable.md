# LLP 0039, verification research — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI print mode on Anthropic subscription, fable (claude-fable-5-2), text only
**Date:** 2026-12-13
**Redacted:** No substantive redactions. Outer whitespace normalized.
**Method:** Independent single-response review of identical material, no tools or other reviewers’ replies. Author responses are in the research document. Reviewers had no repository access.

## 2026-12-13, pass 1

**Input:** Laser-K-Verification.u2NM6v/panel/research/input.txt, SHA-256 a3708b02b16250bcc924aa64c0f349bc6dd00a19281ec79f820245f16ccba60b

**Verdict:** the diagnosis is right, but the portfolio is too wide and misses its cheapest and most urgent items.

**1. The emission boundary matters more than the weak contract.**
- **Problem:** The return-zero variant failed verify and audit, yet `build --lean --release --emit-abi` still produced runnable C. The theorem also covers only the checker representation, not the source or the binary. Stronger postconditions add little while unproved exports ship unmarked.
- **Resolution:** Implement first. Emission should fail, or stamp per-clause status into the ABI artifact. Characterize every entry mode. Each report should name the theorem's endpoint and the first untrusted step.

**2. The proposed first claim can be satisfied vacuously.**
- **Problem:** Soundness is partial correctness. A body that always traps, or exhausts fuel, satisfies any elementwise `ensures`, just as the omitted loop satisfied the count.
- **Resolution:** The first claim should be: for all lengths, with fuel at least a stated bound, the function returns normally, `result==dst.len`, `dst[i]==i` for all `i<result`, and nothing outside `dst` is written.
- **Also needed:** Add always-trap and early-exit mutants to the fixed mistakes. State what happens when `dst.len` exceeds `u32`, since the current count proof may hide a narrowing assumption.

**3. The controls, including Rust, are underpowered.**
- **Tests:** A three-line test kills all three surviving mutants. A lint for "`edit` parameter appears in no `ensures`" flags roots with no proof machinery. Safe Rust would also accept all three mutants, and `iter_mut().enumerate()` already has no bounds checks, so roots shows no K advantage in assurance or speed.
- **Resolution:** Implement the lint and mutant-survival report before the postcondition. Adopt the postcondition only where it beats lint plus test, which is plausibly at ABI exports where "all lengths" matters.
- **Where K could run faster without weakening guarantees:**
  - Charge fuel once per proved trip count instead of per iteration.
  - Emit `restrict` from proved `edit` exclusivity. The current C has neither `restrict` nor strict aliasing, so it gives up what Rust's `&mut` gets.
  - Remove residual checks on irregular indexing, such as Exact3's 154 unapproved sites, where Rust retains them.
  - Let callers skip revalidation or pre-zeroing after a proved producer.
- **Caveat:** Each of these turns a representation mismatch into undefined behaviour. Gate them on translation validation or a differential checked build. Compare against Rust on the same LLVM.

**4. The portfolio is too broad for one reproduced defect.**
- **Implement:** the emission gate, claim report, mutant corpus, and the array postcondition on roots plus a held-out producer.
- **Simplify:** index-to-slice inference should be an invalidation test only. Perturbation testing should be a harness, not a feature.
- **Defer:** the ghost-sequence queue, the line-loop lift (the extractor is still trusted), and offline proof search. There is no evidence yet that obligations are expensive.
- **Withdraw from this study:** native instruction proofs, the concurrent ownership protocol, and the Ibex3 and Exposé work. They have no reproduced problem here.

**5. Costs and accounting overclaim.**
- **50 ms budget:** It is unanchored. Line verification already takes 16 ms and LayoutGraph takes 322 ms. Set per-workload baselines instead.
- **Exact3 approvals:** 280/436 to 285/439 is under one percentage point, bought with a host-trusted assumption. Report it as a trade, not an improvement.
- **"Complete accounting":** It cannot total omitted behaviours, and the denominator is whatever the tool emits. Claim completeness only over enumerated exports and clauses.
- **Proof cost:** The plan does not say who writes loop invariants. Predeclare a limit, such as at most one invariant line per loop and zero edits to unrelated proofs. Verus's 13.3:1 ratio is the warning.

**What would falsify it**
- Lint plus direct test catches the same seeded mistakes at lower cost.
- The held-out producer needs hand-written invariants beyond the limit, or proofs flip under renaming or reordering.
- A second programmer cannot make an ordinary change unaided.
- Mutant survivors are mostly equivalent mutants, so the report is noise.
- Verification time regresses materially on LayoutGraph.

The research currently has no thresholds. Add them before any RFC is drafted.

**What the first implementation should prove**
- The claim in issue 2, on roots and one held-out producer.
- All listed mutants are rejected, with non-zero exits and no emitted ABI.
- The 0/0 case reports "no evidence" before the clause is added.
- Annotation count, verification time, and the trusted steps are recorded.

## 2026-12-13, pass 2

**Input:** Laser-K-Verification.u2NM6v/panel/refocus/input.txt, SHA-256 667d3ad648707b2f721779fac2bfe37111b18af6f0b87f20dea2efc2b1f38869

**Verdict:** a staged pilot is justified for the build-path and hint/mutation stages only. The array theorem should wait on two blockers: the checker has no memory model, and no caller consumes the proved fact.

## Five issues, most serious first

**1. The first theorem is a semantics extension, not "one family of array contracts".**
CheckIr has no memory update, and the existing theorem covers approved trap sites and clauses on normal return over opaque values. Final cell values need stores, framing, exclusivity and quantified postconditions in both the contract language and Lean.

- **Resolution:** write a one-page memory-model delta before any RFC and price it.
- **Simplify:** prove final values plus a frame condition, and withdraw write-trace coverage. A caller cannot observe it, and it forbids eliding redundant stores.
- **Completion:** treat fuel exhaustion as an approvable trap site under a derived bound, reusing the existing theorem shape, instead of a new termination result.

**2. The proof would bind an artifact that does not run.**
The serializer and the C emitter appear to be separate translations of the same source. A stronger CheckIr theorem still says nothing about `roots.c`, and differential checks do not link them. The title's "promise" therefore overclaims.

- **Resolution:** state every result as "of the encoded CheckIr".
- **Implement:** fix the reproduced defect, which is ABI emission succeeding after verify exits 1. Carry the verdict in the emitted artifact, or refuse emission. This needs no research.
- **Entry validation:** make "length representable in the ABI" a runtime-checked entry validation, not an assumption. Otherwise `return dst.len` as `u32` truncates silently.

**3. No consumer is named.**
By the proposal's own rule, a proof must serve a caller's need or beat direct tests. For roots, one two-cell test kills every listed mutant, so the comparison is predetermined. The table shows a weak contract behaving as specified; the real finding is that the stronger contract cannot be expressed.

- **Resolution:** name the caller that uses ∀j, dst[j]=j before the array stage. Without one, stop at hint plus tests.
- **Grapheme writer:** its "caller-classified" precondition is an owner assumption unless it is checked at the call site.

**4. The evaluation is heavier than the pilot.**
Thirty changed inputs per class, confidence bounds on medians and about a dozen metrics, set against three-line writers and two authors, will produce apparent rigor from anecdote. The 5 ms floor is 31% of the 16 ms baseline.

- **Simplify:** treat the thresholds as go/no-go smoke checks.
- **Keep four metrics:** proof and annotation lines, attempts, verify-time delta and mutants surviving.
- **Defer:** the statistical protocol, until a workload has real edit history.

**5. The Rust comparison is likely null, or biased against K.**
`iter_mut().enumerate()` vectorizes to an iota fill with no bounds checks, and Clang will do the same for the C unless per-iteration fuel accounting blocks it. A fuel-matched Rust baseline is unidiomatic, so report both the matched and idiomatic versions. Include the FFI boundary, where lost inlining may dominate a function this small.

K could plausibly run faster in four places without weakening guarantees:

- **Caller-side elision:** a caller indexing by root values can drop bounds checks from the proved value fact, which safe Rust cannot express. This is the only distinctive win.
- **Fuel hoisting:** charge fuel once from the proved trip count. This changes the cells visible on a fuel trap, which the "no changed trap order" rule forbids. Decide explicitly whether partial writes on trap are contractual.
- **Duplicate validation:** drop repeated entry validation on K-to-K calls where the precondition is proved.
- **`restrict`:** emit it only where exclusivity is checked internally, never from host-asserted entry assumptions.

## Disposition

- **Implement:** build-path characterization, the emission gate or label, the missing-output hint (an `edit` parameter with no clause over its contents), the mutation suite, and reporting 0/0 as "no sites" beside the proved clause.
- **Simplify:** the theorem (values plus frame) and the metrics.
- **Defer:** the array theorem, pending the memory-model delta and a named consumer, and the grapheme writer.
- **Withdraw:** trace coverage and the roots performance claim.
