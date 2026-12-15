# LLP 0038, Borrowing item groups — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-14
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent review of the experimental port, LLP 0038 addition and paired measurements. The research records revisions and follow-up tests.
**Input:** Laser-WhiteHeaders.wl3nDJ/panel/whiteheaders.txt, SHA-256 fdee3e54439e9921ee151fe66db168986e99f38beaa22d1fecc6032a27d241ca

## Recommendation: revise

Keep stream replay, but do not keep grouping as written. The clearest result here is that K beats Only on overflow by 20–34% on every probe.

**Evidence**
- **Net effect:** only accent wins (−23.6% Section against Prior), and it still trails Earlier (+3.8%) and Aligned (+3.9%). Rtl loses 8.9% (Section) and 15.0% (Paid), and brackets loses 4.6% and 8.2%.
- **Brackets:** `cases.rs` never places two byte-bearing items adjacently, so no group can form there. That loss is pure attempt overhead, and method.md's focus list omits it.
- **Cause:** `gather_group` zeroes 1.5 KB of headers before learning `used < 2`. By my estimate, K minus Fused on rtl is about 39 ns per five-item cycle, consistent with zeroing roughly 4 KB.
- **Endpoint:** whitespace is 5.5% of accent Full, so the 24% Section gain is about 1.3% of Full, under the 3% bar. The final protocol was not run.

**Challenges**
- **Mutation:** K's reject-and-retry contract is tested, but the host asserts `count >= used`, so a rejection panics inside a suspended job. Return `None` on zero.
- **Provenance:** span arithmetic matches the reference. `single_text` is a convention maintained in `append`, with nothing protecting it from a future mutator.
- **UTF-8 and items:** the loan comes from `&str` and is revalidated, but Valid ≈ Aligned, so validation is not the gap. K never checks tag against scalar, or that non-text items hold one scalar.
- **Scheduler:** reserving by bytes under-admits multibyte text up to 4× near a checkpoint. Accent Scheduled is −2.5 [−4.6, +4.5], so there is no demonstrated gain where the job runs. `uninterrupted()` is absent from the reviewed `work.rs`, so I could not check it.
- **Failure order:** sound by exclusion, and the test does exercise a group ahead of a bad item. `compare` checks poll counts, not trace positions.
- **Cancellation:** no loan crosses a checkpoint. The new path adds about 2.5 KB of stack per call, which memory.md excludes.
- **Verification:** refusal tests run in debug, so the build eliding 576 checks sees only twelve benign inputs. Forced shows elision is worth about 14%, so run the adversarial tests on release and diff Forced against elided. No `WhiteHeader` layout assertions are shown.
- **Comparators:** `controls.py` splices by string index, and Fused scans items twice, so it is not the best Rust. Make Earlier primary.

**Friction**
- Tag and mode are bare `u32` with overlapping values (`WS_BREAK` = `WS_NORMAL` = 1), and `tag > WS_BIDI` encodes "not atomic" by ordering.
- The `u64` word is hand-packed in four K sites and unpacked in three host loops.
- Guards such as `i >= words.len` repeat what `words.len >= text.len` already implies, and `item.end` needed rebinding to verify.
- Every call carries `.expect` for fuel on a loop bounded at 128 iterations.

**Fixes**
- Gate on the next item's eligibility before touching scratch, and size scratch to the group.
- Hoist header validation to item boundaries.
- Use enums and a two-field word record.

**Beating Rust**
Three passes (headers, words, rows) cannot beat one-pass Earlier, and admitting atomic tags only amortizes the copies.
- **Zero-copy headers:** maintain a `repr(C)` header column in `append`, plus a per-style mode table.
- **Direct rows:** have K write `WhiteRow` directly and commit the longest eligible prefix. Skipping row zeroing would need a write-only loan, which is a language question.
- **Edges inline:** handle box opens and non-rewriting closes in K, since styled text normally arrives with edges.

Withdraw grouping if that revision cannot match Earlier on rtl and brackets.
