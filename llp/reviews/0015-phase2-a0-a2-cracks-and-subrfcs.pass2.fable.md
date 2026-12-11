# LLP 0015 + Sub-RFCs 0015.000–0015.003 (Pass 2) — Claude panel review

**Reviewer family:** Claude
**Provider / runtime:** Claude Code CLI; `claude -p --model claude-fable-5-1 --effort xhigh --tools ""`
**Reported model:** claude-fable-5-1
**Date:** 2026-12-11 (UTC); started 2026-12-11T10:28:23Z, finished 2026-12-11T10:31:38Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; Pass 2 on the frozen packet; all tools disabled (`--tools ""`)
**Input SHA-256:** `da4d1c4796964fef3aa797befbd60c3b53eb7046fa39e9b9e38b542b38606e15`
**Response SHA-256:** `f852c7e19c70b1dd789233c5c52d88d750f2bf4e24ecad06cc26186b9562044f`

[observed] Independent Pass 2 review of the [frozen Pass 2 packet](0015-phase2-a0-a2-cracks-and-subrfcs.pass2.panel-input.md): LLP 0015 + sub-RFCs 0015.000–0015.003 revised after Pass 1. The seat did not see the other Pass 2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

**Verdict: ready with minor fixes. Confidence 80.**

All six Pass 1 revisions are reflected and none of the remaining concerns is directional. Five precise items remain, most serious first.

1. **Trace identity must cover every input to `certify_ok`.** The warm-path enforcement in 0015.002 §2 is only as sound as the CAS lookup key. If that key is a canonical TypedIR hash that treats `certify:` as metadata, two modules identical except for one annotation share a trace and the stored verdict is wrong for one of them. State this as an invariant and add a unit test: same body, differing `certify:` line, must not share a trace.

2. **Fingerprint scope is slightly too narrow.** Hash every file under each crate's `src`, not only `.rs` files. A header or table pulled in through `include_str!` would otherwise slip through, which is exactly the hole this RFC exists to close. Include the CLI crate, since it builds the flag vector and the residuals policy inputs. Note that a build script cannot link the library's own hash module and must include it by path. `DefaultHasher` is not an acceptable substitute, since it is not stable across rustc releases and is weak for content addressing. Add a test that a byte change to a non-Rust file under any listed `src` changes the digest.

3. **Two Step 1 soundness rules are unstated.** First, `on_err_drops` is specified for affine locals only. Say what happens to a live linear local at a propagating call: either the linearity checker rejects it or it is dropped. Deleting the emitter fallback removes whatever caught this before, so add a Pilot and ASan test. Second, Pattern B's promise not to havoc a length when the container is read-only in the loop needs a conservative definition: no push, no clear, and no `inout` pass through any call in the body. Without that, the fix can be unsound.

4. **`pub const` ROM linkage and `switch` duplicates need a decision.** A `static const` array has translation-unit-local linkage, so a `pub const` ROM imported across modules needs either a non-static symbol with an extern declaration in dependents or a per-using-module copy. "Emitted once per module" must pick one, and the `.lsri` must carry the bytes or at least length plus content hash so dependents can seed length and generate code. For integer `match`, duplicate case values through named consts or overlapping alternatives must be rejected by the elaborator rather than surfacing as a Clang error, or Pilot and C parity breaks.

5. **Rationale hygiene and cross-reference drift.** The "Verified result" bullet in 0015.001 §1 and the warm-build soundness claim in 0015.002 §2 describe unimplemented work. Mark them inferred or move them into the exit gates. The parent §2 cites 0015.001 §1 and §3 for Step 1 and §2 for the deferred Pool, but the sub-RFC body has §2 as `on_err_drops` and §3 as the deferral, and its own revision line says the opposite. The parent Summary quotes the headline latency ratio without the leaf-only caveat that Crack 4 concedes. The Clang phase breakdown is specified as a single shot, which contradicts the bundle's own median-of-five bar. The 0015.003 exit gate requires each split file under 1,000 lines, which is stricter than the narrowed intent. Keep that as a target and gate on `npm run check`.
