# LLP 0035 guarded record reads — Astra 6.3 via Codex CLI (gpt-6.3-astra)

**Date:** 2026-12-12
**Method:** Independent read-only design review, one pass. The same packet went to every reviewer for this stage. Review predates the final revision.
**Input:** Laser-Field-Proofs.8iGyFi/panel/fields.txt, SHA-256 `a7b5b3608b18f3a3e24da492d20b9383c3c675f34cf2a40df85f28b3f8b6d92f`
**Redacted:** No substantive redactions. Trailing whitespace normalized.

**Choice B, with a narrower initial scope. Confidence 90%.** Make direct field guards idiomatic. Keep A as the fallback for unsupported cases.

### Fundamental risks

- **Shared lowering can hide a miscompilation.** Lean, the interpreter and C could agree on a stale snapshot. The proof would correctly certify the wrong program. Differentially execute transformed and untransformed TypedIR, including programs where an intervening write makes previously safe arithmetic trap. The exhaustive transition oracle cannot cover this compiler-wide risk.
- **Mutable receiver eligibility needs a precise justification.** `Copy` establishes value semantics. It does not establish exclusive access to the underlying storage. Admit `edit` receivers only where existing ownership and ABI guarantees establish stability throughout the reuse interval. Otherwise retain explicit lets.
- **Dominance alone is insufficient.** Require the same reaching snapshot definition on every incoming live edge, with no intervening overlapping write. Include fallthrough after early returns. Preserve an existing snapshot across subsequent qualifying guards so earlier bounds remain usable. Initially discard facts at loop boundaries and ambiguous joins. All three examples should work within this restriction.
- **Certification identity must survive rewriting.** Synthetic lets must consume neither arithmetic site IDs nor check budget. Version the cache transformation and test cold and warm builds against mutations that invalidate previously successful proofs.

C would require establishing correspondence between verifier-only field identities and independently emitted reads. B gives that correspondence a concrete representation using existing assignment semantics. That is its strongest advantage.

### Rust and performance

The 8.74% isolated burst improvement over shipping Rust largely reflects eliminating a lookup. Equivalent checked Rust with one lookup left K 1.34% slower at the median, with an unresolved interval. The smaller finish wrapper also failed to establish a timing improvement.

A promising experiment is **specializing `plan_finish` at callers with a known `deferred` value**. For direct releases, acceptance reduces to `count > u32(queued)`. For deferred releases, acceptance requires a positive count and an existing reservation. Both preserve the full count range and rejection behavior. Generate internal specialized paths while retaining the public ABI, and give optimized Rust the same opportunity. Inspect linked hot paths and repeat paired isolated and integrated measurements.

Adopt B for verification ergonomics once semantic equivalence is established. Keep Rust in production. No performance advantage follows from the additional arithmetic approvals alone.
