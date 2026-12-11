# LLP 0015 + Sub-RFCs 0015.000–0015.003 (Pass 1) — Claude panel review

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
**Reported model:** claude-fable-5-1
**Date:** 2026-12-11 (UTC); started 2026-12-11T10:20:55Z, finished 2026-12-11T10:25:45Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 1 on the frozen packet (prepended with 1-line no-tools reminder after initial run emitted XML tool calls); all tools disabled (`--tools ""`)
**Input SHA-256:** `ea2c5b887933548ef971c201329178108bc7204bfdf6f0f5552df67823d6f49b` (core packet `73cc468843fb7f1d4da021a5f111c075ae82ee202e32ae071ecb56874a2d0ef1`)
**Response SHA-256:** `8768e41f8ebb86a2d10e2ffdeffad7f61eba520611ec76337e757dbd2118796e`

[observed] Independent Pass 1 review of the [frozen Pass 1 packet](0015-phase2-a0-a2-cracks-and-subrfcs.pass1.panel-input.md): LLP 0015 + sub-RFCs 0015.000–0015.003 as drafted on 2026-12-11 before revision. The seat did not see the other responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Verdict:** four fundamental issues, most serious first. The bundle is ready with minor fixes, except the non-trapping Pool section of 0015.001, which should be pulled from this pass.

## Fundamental issues

**1. The compiler fingerprint fix does not close the bug it claims to close.** 0015.002 §1 hashes the runtime header verbatim, but leaves the emitter on a hand-bumped revision number and omits the verifier entirely. The hand-bumped field is the same failure mode as the hardcoded version string it replaces. Omitting the verifier is worse. 0015.001 §1 changes which checks are elided, so once it lands the cache would serve stale objects and stale certify verdicts for every unchanged module. Since the trace lookup now runs before verification, caching the verdict is only sound if the fingerprint covers everything that determines it. Instead, derive the fingerprint in a std-only build script that hashes every compiler source file plus the runtime header, embed it at compile time, and append the clang version line and output-affecting flags at startup. No manual bumps anywhere. The pch key and the trace key both inherit it. Cold rebuilds after every compiler edit are the correct price.

**2. The non-trapping Pool API solves the wrong problem at the wrong time.** The RFCs describe no removal path for block states, and a dataflow worklist has none. A Pool that never removes is an Arena with a generation tag bolted on, so the six Pool traps and the copy-out cost that 0015.003 suspects are both self-inflicted by container choice. The §1 seeding fix plus a switch to an Arena indexed by block id takes `ibc_cfg` to zero traps with no new language surface. Separately, the proposed metric becomes gameable. A bool-returning lookup keeps the identical dynamic generation check, makes the user write the branch, and relabels a program-bug signal as a domain error. Instead, fix A2 by container choice. Decide the Pool API when a target actually removes and reuses handles, design it together with an in-place access form so the copy cost is solved at the same time, and never count explicit try-forms as deleted checks. If A2 does remove states, the RFC should say so, because it changes this conclusion.

**3. The pass orders decision-informing measurement last and closes A2 on evidence that does not yet exist.** The headline latency ratio sits inside its own measured noise band and excludes Stage 2b. The warm-build figure comes from a path that skips the certify gate. So the performance claim, the warm-build claim, and the zero-trap claim are each partially unsupported until 0015.002 §2 and 0015.003 §2 land. Yet Bucket 2 is sequenced after three RFCs of surface work, and its result feeds directly into the Pool question in issue 2. Instead, land the two soundness fixes and the Arena length seeding first as plain bug fixes, run Bucket 2 next, then do const, integer match, tilde, and on_err_drops. Split files only as each is touched.

**4. Fork 3 is being decided on an unmeasured attribution.** The clang time is attributed to re-parsing the runtime header and libc headers, but process spawn and O0 codegen of the module body are likely the larger share, and a precompiled header cannot touch those. PCH also couples the cache to the exact clang binary and flag set, the same fragility you just paid for in issue 1. Instead, time the body alone once with the header stripped. Take Lever B for free with 0015.000. Adopt PCH only if the header share alone clears the target.

## Forks and readiness

- **Fork 1:** Keep `if` statement-only now. Confidence 70. The argument is consistency with statement-only match and deferral, not LL(1); an expression form is unambiguous in initializer position and can be added later. Fix the parser error cascade regardless. Keep the five-integer core. Confidence 80. Widen on read and revisit only if a C struct overlay needs 16-bit fields.
- **Fork 2:** Drop from this pass and fix A2 with an Arena. Confidence 80. When a target needs generational removal, prefer the explicit try-form over flow refinement, designed alongside in-place access. Confidence 70. Pure TypedIR on_err_drops is right. Confidence 85.
- **Fork 3:** Lever B now, PCH deferred pending the measurement in issue 4. Confidence 75.
- **Fork 4:** The pass is justified but should be trimmed and reordered as in issue 3. Confidence 80.

**Readiness:** 0015, 0015.000, 0015.003, and 0015.002 are ready with minor fixes, the fingerprint rewrite being the one that must happen. 0015.001 §1 and §3 are ready. 0015.001 §2 is not ready and should be deferred.
