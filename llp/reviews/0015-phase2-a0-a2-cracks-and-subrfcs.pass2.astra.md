# LLP 0015 + Sub-RFCs 0015.000–0015.003 (Pass 2) — GPT panel review

**Reviewer family:** GPT
**Provider / runtime:** Codex CLI; `codex exec -m gpt-6-astra -c model_reasoning_effort="max" -s read-only`
**Reported model:** gpt-6-astra
**Date:** 2026-12-11 (UTC); started 2026-12-11T10:28:23Z, finished 2026-12-11T10:33:42Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 2 on the frozen packet; read-only sandbox
**Input SHA-256:** `da4d1c4796964fef3aa797befbd60c3b53eb7046fa39e9b9e38b542b38606e15`
**Response SHA-256:** `33cef68dc43563a6d1819d335d765c2cbc34d60568656e9bccc613f3ad59b158`

[observed] Independent Pass 2 review of the [frozen Pass 2 packet](0015-phase2-a0-a2-cracks-and-subrfcs.pass2.panel-input.md): LLP 0015 + sub-RFCs 0015.000–0015.003 revised after Pass 1. The seat did not see the other Pass 2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Not ready — confidence: 86/100.** Three fundamental concerns remain in the supplied text:

1. **The certification predicate conflates different contracts (`0015.002 §2`).** Defining both `bounds_eliminated` and `no_trap` as `residuals == 0` can reject a bounds-certified function that retains unrelated checks. Conversely, zero local residuals does not establish that callees cannot trap. Compute `certify_ok` using the authoritative, obligation-specific verifier verdicts, including relevant call effects, and test these distinctions on cold and warm paths.

2. **The proposed length bound needs an established runtime invariant (`0015.001 §1`).** Seeding `len <= i32::MAX` is sound only if every permitted container construction and mutation enforces that limit. The bundle does not establish this. Cite the existing enforcement or use the actual supported range; also require negative regressions showing that incorrectly guarded accesses and facts invalidated by havoc retain their checks. Three successful check-elimination tests alone do not validate soundness.

3. **Object-cache identity still omits header/toolchain inputs (`0015.002 §1`).** Clang’s version string, target, and flag vector can remain unchanged while resource headers or sysroot/libc headers change at the same paths. That permits stale `.o` reuse. The system-header identity requirement appears only in the deferred PCH proposal, but ordinary object caching already needs it. Include those dependencies in invalidation, or explicitly bind the cache to an immutable toolchain and sysroot.
