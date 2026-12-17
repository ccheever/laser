# LLP 0047.010.004, Private calls — OpenAI Astra 6.3

**Family:** OpenAI Astra 6.3
**Provider/runtime:** Codex CLI gpt-6.3-astra, high effort, ephemeral and read-only
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent compiler code review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/proccode106.txt, SHA-256 6b7a54d73f8abdd34f8cbd676149b425aaa5bacc277a62b19c942d0b19893a1f

**Recommendation — retain as a test-only experiment.** I found no demonstrated silent miscompilation in the supplied fixtures. Three evidence gaps remain material.

### Blockers

1. **The return theorem assumes the critical intermediate state.** `Returns` starts its third transfer at `stop` with the expected saved link and return address. `summary` checks forward control and register effects separately. No theorem connects entry at `base` to arrival at `stop` with both link cells preserved. Prove this by induction over the bounded forward body, then compose it with `returnsAt` and the expanded control correspondence. This is within the proposed abstract machine scope.

2. **Exact linked execution needs independent evidence.** `trial.rs` assigns `words = linked.to_owned()`. Consequently, comparing `leaf.words` with `call_image()` checks agreement with the proposal by construction. The packet does not establish independent readback of the assembled, linked executable range. Require that comparison before execution, including the second continuation. Show successful native runs for both branches and replay the strengthened, ignored Lean test. Existing timings remain useful for identical bytes.

3. **The certificate does not independently establish exact inferred roles.** `summary` accepts subsets of definite writes. Append `mov x9, #1` followed by `eor x9, x9, x.low` to `pair`. Forget x9 in the certificate immediately before the EOR and add x9 to claimed inputs. `inferred` can now classify scratch as an incoming dependency. Rust rejects this declaration, but Lean can accept the inflated claim. Reconstruct exact predecessor intersections or explicitly limit the theorem to conservative safety.

### Corrections and coverage

- `writes == self.writes` makes destruction mandatory for `take` and `scratch`. The proposal permits destruction. Separate permitted and actual writes, or document the stricter rule. The proposal’s `take x11` example also conflicts with the fixture’s overwrite-before-read.
- The first shared oracle masks swapped values: `(1+4)^2` and `(2+4)^1` both equal 7. Add `c=1`, overflow cases, and independently observable halves.

### Performance and future work

Outlined K shows no reliable advantage over inline K. Against matched dense Rust, prepared rows improve approximately 4–5%, yet independent same-contract tuned Rust beats K by **32–34% prepared and 3.5–4.6% live**. The hooked original’s roughly 22% saving requires an unhooked shipping comparison. Specialized and uncapped arms change guarantees.

Profile row traversal first. Test construction-certified zero initialization and predecoded handler masks while retaining validation, ownership and pass limits. Record paired uncertainty, memory, proof cost and integrated timings. Keep shipping Rust.
