# LLP 0038 — Break decisions and edit checkpoints in Exact3

**Type:** Research
**Status:** Draft
**Systems:** Language, Compiler, Verification, Interop, Exact3
**Author:** Codex
**Date:** 2026-12-13
**Related:** [Graphemes](0036-exact3-graphemes.research.md#unicode-18-linker-rule), [Writing K](0037-writing-k.research.md), [Forced checks](0038.000-forced-checks.rfc.md)

## Where preparation spends time

[observed] On Apple M5 Ultra, `Laser-Phases.2JR5EO/profiles` records 25 shuffled runs of the same four input sets at Exact3 `c412b1a3` with the production Rust source and the last experimental grapheme replacement. Markers divide paragraph preparation into elapsed spans including unit-budget polls. Dumps agree. These medians describe instrumented execution, particularly intrusive for labels. Line breaking here includes word segmentation, tokenization, CSS decisions and gathering results.

| Input | Rust graphemes | Rust line breaking | With K graphemes, line breaking |
| --- | ---: | ---: | ---: |
| Labels | 2.71% | 17.99% | 18.20% |
| ASCII | 0.26% | 29.33% | 28.95% |
| Mixed | 5.89% | 19.26% | 19.64% |
| Combining marks | 5.29% | 12.35% | 12.62% |

## State and lookahead

[observed] `text/engine/src/linebreak.rs` resolves characters into tokens. A base can absorb later marks and change its final joiner bit. `BreakState` needs two previous tokens, the latest non-space class, four flags and two tokens beyond the current decision. `linebreak/css.rs` may examine a decision before consuming its token. `edit.rs` retains both states around a checkpoint. Offsets alone would discard information required to resume.

[observed] The [K port](../examples/line_break/kernel.lsrk.in) computes the default allow decision and next summary for every resolved token. The [adapter](../examples/line_break/adapter.rs.in) retains both exact Rust tokens and the compact summary. It converts 64 tokens and two lookahead positions to words in a local array, passes an exclusive synchronous loan, and reads decisions back in place. No K loan crosses a suspension. Rust owns tokenization, CSS tailoring, characters, budget charging, allocation and publication. Stored flags distinguish the transition result from history. There is no per-token FFI call. The public state keeps equality semantics in these tests. Its private layout and derived debug rendering change.

[observed] In the first version both ordinary and forced native runs passed Exact3's 19,346 pinned line-break rows, 853 grapheme rows, 255,266 comparisons of transition results and all history fields with the original Rust and 223 suffix resumptions. Separate dumps compare every returned state, CSS output, cancellation residues at every poll for five initial budgets, paragraph runs and line layout on four workloads. These are differential and conformance tests. Lean approved 30 of 31 sites. `certify no_alloc` applies to the kernel. The adapter trusts the descriptor mapping, monotone cursor and two padded slots. No theorem covers the full state machine.

## What it took to write

[observed] The Rust source uses enum patterns and named options. K uses explicit predicate functions and comparisons. The fixed state is easy to follow. In the first version bit 10 had two meanings. The revised mapping separates the break bit, but input and output still assign different meanings to bits 6 through 9. Encoding absence, lookahead and the overlapping slot requires care. An earlier [compiler issue](0038.000-forced-checks.rfc.md) made two supposedly independent trials identical. Before the repair, directory builds on K-only input could also report success because the Beam directory loader only reads `.lsr`. Neither result is useful feedback.

[inferred] Keep the caller's scratch storage visible. Before proposing typed token arrays or pattern syntax, test whether a simpler mapping and clear examples remove the hard part. A second pass should reduce eager Unicode lookups and repeated encoding without changing normalization or token timing. Compare matching Rust both with and without the same improvements. Preserve the 64-token maximum speculative work and measure its cost. Refuse a language shortcut tied to a Unicode release.

## First measurements

[observed] The first 17 exploratory paired rounds in `initial/summary.txt` include shipping Rust, a Rust line scanner with K graphemes, the new scanner, forced checks and a one-token version. Relative to shipping, raw opportunities took 14% less time for ASCII and 26% more for mixed text. CSS was 24% slower on mixed text. Every integrated interval against shipping included zero. Batching reduced mixed raw time by 62% versus one-token calls, including reduced lookahead packing. Label job peak requested live memory grew by 256 bytes to 9,172. Mixed dropped from 585,300 to 576,340. Allocation counts matched. These figures exclude stack and executable data.

[inferred] Retain shipping Rust. Measure an equivalent packed Rust implementation, a compact property table and two link orders. Preserve type and memory checks. Establish section and integrated parity independently on every primary input before adoption.

## Rolling lookahead

[observed] The [Astra](reviews/0038-window.astra.md), [Fable](reviews/0038-window.fable.md) and [Neon](reviews/0038-window.neon.md) reviews questioned eager property lookup, poll cost, packed state, the strength of the returned-count proof and the missing packed Rust numbers. On the first version, mixed preparation was 4.6% slower [0.9%, 15.8%] than retaining the Rust line engine with K graphemes. Label CSS regressed 3.6% and marks rules and CSS regressed 14.8% and 12.3% against shipping. The earlier one-token control includes repeated encoding of neighbors. It cannot isolate FFI cost.

[observed] We changed the interface. The two leading descriptors arrive by value. Each slot supplies its own two-ahead descriptor or zero at EOF. The kernel shifts that through locals and writes exactly one decision to the same slot. The allow bit moved to 12, outside the descriptor fields. This removes indexed lookahead, the explicit subtraction and the conditional short count. The resulting `ensures result==words.len` proved, with 25 of 25 Lean sites approved. Two runtime checks are elided in the ordinary object and retained in the forced control. The distinct object hashes are in `generated/{roll,rollforce}.json`. Site totals include obligations beyond runtime-check candidates.

[observed] A 15,104-byte property table replaces repeated width, quote and pictograph queries. Each of 1,112,064 scalar descriptors matched the direct computation. This table is additional executable data. `trial/summary.txt` contains the preliminary table comparison, including packed Rust. Those rounds overlapped a build. The revised [adapter](../examples/line_break/adapter.rs.in) checks the chained summary during tests and in debug mode. Repeated peeks, the entire remaining sequence at both checkpoint positions, two strictness settings and 11,529,602 synthetic class windows passed. The class test enumerates four positions and two branches of numeric lookahead with plain characters. It does not exhaust all property bits and incoming states. All 112 changes to earlier lookahead, extending marks, joiners and flags yielded the same lines as fresh paragraphs. An edit discards the cache and relies on the existing Rust invalidation policy.

[inferred] Keep this shape experimental. A single poll can perform up to 64 speculative decisions per refill. The same immutable token stream, consistent incoming state and monotone cursor remain host invariants. Preserve the independent Rust oracle and the transient-state checks. Retain the existing language for now. A result length equal to the loan length was easier to prove by changing the data flow. Consider typed descriptors after a second application. No fast path is justified by weakening proof or ownership requirements.

[observed] The final protocol in `profiles/design.txt` specifies two link orders with longer samples, 43 randomized paired rounds per order and 60 simultaneous comparisons in each. The public operation includes tokenization, decisions and checkpoint publication. Scheduled CSS uses precomputed graphemes and a fixed initial work counter. The integrated job includes preparation and release. The acceptance criterion is an upper elapsed-time change bound at or below zero per workload against both shipping and matched Rust. No positive slowdown allowance.

## Matched comparison and review

[observed] `ship` uses the production algorithms. `base` retains Rust line breaking with K graphemes. `page` uses the first K window with the new property table. `roll` uses both K kernels and rolling lookahead. `rollforce` keeps both checks in the line loop. `rustroll` shares the same K graphemes, Rust adapter, packed representation, table and rolling algorithm with a Rust decision loop. The measurements use synthetic text, default styles, a deterministic shaper and a unit budget. They exclude real font and application workloads.

[observed] In `result` and `repeat`, public opportunities took 12.0–26.3% less time than shipping and 7.3–14.9% more than packed Rust. All eight intervals against each baseline excluded zero. Across both orders, preparation saved 6.2–7.1% for mixed text and 5.9–6.5% for combining marks against shipping. Labels and ASCII were unresolved. Every job interval against `base` spanned zero. The comparison cannot attribute an integrated benefit to replacing the line rules alone. The first ASCII job comparison against `rustroll` was +3.0% [+1.2%, +6.3%]. The other order was +2.4% [−0.8%, +5.3%]. One order overlapped review work.

[observed] [Astra](reviews/0038-rolling.astra.md), [Fable](reviews/0038-rolling.fable.md) and [Neon](reviews/0038-rolling.neon.md) reviewed the revision with the first link order available. All recommended keeping the port experimental. We added predecessor checks in tests and debug builds, made the window bounds check unconditional and added a stale-cursor regression. A stale cursor one slot before the start previously read the second descriptor. The caller still supplies one immutable stream. Its cursor may repeat while peeking. The two-token dependency means an edit can affect a decision two resolved tokens before the first changed token. A combining mark can change an earlier token itself. Reuse needs a valid prior history and fresh lookahead. The existing edit comparisons include both directions between `$(.2` and `$(.x`.

[observed] A separate native test compared 10,747,904 output words with matched Rust in each check mode, including all 1,024 possible incoming ten-bit histories, all 64 property masks, varying classes, seven lengths and the untouched suffix. This exercises synthetic states, including unreachable ones. The reference shares the encoding. Only the original Rust and conformance tests give independent semantic evidence. The count clause constrains the reported length. It cannot establish that the values were written or that they are correct.

[observed] Peak requested live job bytes for shipping and K were 8,916 and 9,172 on labels, 712,932 and 702,948 on ASCII, 585,300 and 576,340 on mixed text, and 544,144 and 536,048 on marks. Job allocation counts agreed. The scheduled CSS future grew from 688 to 960 bytes in both packed versions. An initial maximum mixed poll grew from 33 to 71 µs. Fifteen more shuffled trials with the release cursor guard gave median per-run p99s of 3.33 and 3.50 µs on ASCII, 3.25 and 3.13 µs on mixed text, and 2.54 and 2.33 µs on marks for shipping and K. These diagnostics overlapped a build and do not establish a latency bound. Measure the future, stack, cancellation and poll latency under real contention before adoption.

## Final comparison with the cursor check

[observed] The clean full replay in `guard` repeated both link orders, 43 pairs each. The table reports medians with simultaneous bounds for the public operation. Negative values mean K took less time. The default order was considerably noisier. The K object hash was unchanged. The release check is in the Rust adapter shared by both packed implementations.

| Input | vs shipping, default | vs shipping, alternate | vs packed Rust, default | vs packed Rust, alternate |
| --- | ---: | ---: | ---: | ---: |
| Labels | −5.6% [−12.4, +0.9] | −10.8% [−13.6, −6.6] | +10.5% [−2.5, +31.7] | +8.2% [+5.1, +12.2] |
| ASCII | −12.6% [−19.2, −9.6] | −20.0% [−21.8, −15.6] | +20.4% [+13.9, +28.5] | +14.7% [+11.6, +18.8] |
| Mixed | −22.1% [−30.5, −13.5] | −25.7% [−27.5, −22.7] | +11.4% [−7.8, +30.0] | +10.5% [+7.4, +12.6] |
| Marks | −15.0% [−26.8, +9.9] | −18.0% [−20.1, −15.6] | +10.3% [−5.5, +28.3] | +7.5% [+5.3, +10.5] |

[observed] Scheduled CSS took 7.8–8.5% longer on ASCII and 5.7–6.5% longer on mixed text than packed Rust, with positive lower bounds in both orders. Against shipping, combined preparation saved 6.5–7.6% for mixed text and 4.5–5.9% for marks at the median. Only the alternate order excluded zero. Neither order resolved the integrated effect against `base` or `rustroll` on any input. All memory counts and output digests matched the earlier runs. The combined consumer passed 90 tests per packed variant and separately ran the full pinned Unicode line and grapheme suites. Seven default ignores remain in the general test command.

[inferred] Keep shipping Rust. Use the clean replay as the current baseline. Next compare generated branches, cross-language calls and fuel accounting on the same packed loop. Test a common-letter path and descriptor reuse in both languages. Reduce work per refill and measure cancellation under load. Keep bit masks named and investigate generating them from a common definition if the representation persists. Defer new pattern syntax and type features. This experiment rotates the working links for 0036.004 and 0036.006 to 0038 and 0038.000. The earlier documents remain in place.

## Fast transitions

[observed] The next experiment follows the [second review](#matched-comparison-and-review). The generated K loop passes a block through one ABI call. The optimized object contains no per-token fuel debit. In `Laser-Dispatch.FxUSIA/micro/sizes.txt` a Rust wrapper with the same status result, count output and exclusive slice calling convention took between 1.1% less and 3.4% more time than the direct Rust call for 64-token blocks. The previous K decision loop took 20–56% longer than the Rust wrapper in that diagnostic. This isolates decision work on prepared inputs with a common block copy. It cannot assign a precise causal cost to inlining or register pressure.

[observed] The [revised K kernel](../examples/line_break/kernel.lsrk.in) treats spaces separately. Only a mandatory predecessor class allows a boundary before a space. The new history retains the most recent non-space class and the opening-quote bit. For a plain alphabetic token and exactly alphabetic history, a preceding plain alphabetic token suppresses the boundary and a plain space permits it. Comparing whole descriptors preserves the joiner and quote exceptions. The general path still implements the remaining rules. The loop masks the decision back to history before the next step.

[observed] A research extractor over the compiler's TypedIR generated `generated/Step.lean` from both modules. It translates a single counted-loop iteration with one load and one store. For arbitrary values of the six 32-bit inputs, Lean proved that both models agree on all five next locals and the output word. Dropping the retained quote, dropping the break after a space or keeping the break bit in history each produced a counterexample. This evidence trusts the limited extractor and Lean's native bit-vector proof checker. It does not cover Unicode semantics, Rust, Clang or the whole loop. The standard K verification separately approved 27 of 27 sites and the count postcondition. Ordinary and forced C sources emitted zero and two bounds checks. Clang produced byte-identical optimized objects. The forced release arm is a repeat control for the same instructions. Unoptimized K produced distinct objects. The forced unoptimized kernel passed the 91 consumer tests and both full Unicode suites. Both unoptimized objects also passed the 10,747,904-word comparison.

[observed] We screened 16, 32 and 64 tokens per refill. We selected 16 to reduce speculative work and the suspended future. The [tests](../examples/line_break/checks.rs.in) now exercise both sides of the new refill boundary. For ordinary K, forced K and matched Rust the integrated suite passed 91 tests each, with seven defaults ignored. Separate checks passed the full pinned line and grapheme suites. The original Rust control agreed on 255,266 transitions and 335 checkpoint resumptions, and 154 edits agreed with fresh preparation. Both K modes matched the previous packed Rust loop on 10,747,904 words each. All workload dumps match shipping.

[observed] The scheduled CSS future shrank from 960 to 768 bytes against 688 in shipping. Requested peak job bytes were 8,980 on labels, 702,756 on ASCII, 576,148 on mixed text and 535,856 on marks. Call counts matched shipping with zero net live growth. In 15 shuffled runs the median within-run p99 for a CSS poll was 3.21 µs on ASCII, 3.00 µs on mixed text and 2.33 µs on marks for K. These are diagnostics, with no scheduler or stack bound.

[observed] `result` and `repeat` contain 43 paired rounds after warmup for each link order. The following medians compare elapsed time, with simultaneous sign bounds for 84 comparisons within each order. Negative values favor K. The new Rust control shares the fast paths, 16-token adapter, table and K graphemes.

| Public opportunities | vs shipping, default | vs shipping, alternate | vs matched Rust, default | vs matched Rust, alternate |
| --- | ---: | ---: | ---: | ---: |
| Labels | −29.7% [−31.6, −27.6] | −29.6% [−31.3, −25.9] | +3.0% [+1.0, +4.9] | +2.3% [−1.0, +4.8] |
| ASCII | −60.6% [−61.8, −57.9] | −60.2% [−61.5, −58.8] | −0.3% [−2.9, +3.4] | +0.5% [−1.6, +3.7] |
| Mixed | −35.3% [−36.4, −34.3] | −35.6% [−36.7, −34.2] | +3.9% [+2.5, +5.6] | +3.8% [+1.8, +6.0] |
| Marks | −23.9% [−25.3, −22.9] | −25.9% [−28.1, −24.3] | +3.3% [+1.3, +5.0] | +0.3% [−1.1, +2.5] |

[observed] Against previous K, ASCII opportunities improved by 50.5% in both orders. Against shipping Rust, scheduled CSS improved by 6–27%. Combined preparation saved 5.3–6.2% on ASCII, 8.3–8.5% on mixed and 5.2–5.8% on marks, with labels unresolved in one order. Against just K graphemes, only ASCII preparation improved consistently in both orders, by 6.4–6.6%. Integrated comparisons against matched Rust were unresolved. Keeping 64 tokens in optimized Rust made its mixed public loop about 6% faster than 16-token K by the paired K/Rust time ratio.

[inferred] Keep the smaller window for experimentation. Keep shipping Rust. The remaining mixed-text gap is visible against both optimized Rust sizes. Prioritize non-space decisions and the way tokenization produces descriptors. The repeated input patterns favor prediction. Add varied paragraphs, real styles and real shaping before judging production readiness. The [build study](0034.004-k-frontend-and-incrementality.rfc.md#development-build-measurements) tracks the edit cycle separately.

## Moving a hot call to a sibling K module

[observed] The [native module trial](0034.004-k-frontend-and-incrementality.rfc.md#native-graph-trial) split the existing kernel in a scratch archive of Exact3 `c412b1a3`. The file containing `decide` imports `transition` from `rules.lsrk`. The provider now declares `pub` and `certify no_alloc`. The rolling loop, descriptor format, borrowed slice and Rust adapter stayed the same. `Laser-Native.WSj0wG/src/line-project.sh` reconstructs this variant. Neither shipping Rust nor the [single-file example](../examples/line_break/kernel.lsrk.in) changed.

[observed] The final build approved 26 of 26 Lean sites across the two modules. The normal and forced modes retained zero and two runtime checks respectively. Each passed 89 ordinary Exact3 text tests with seven ignored, then the two separately requested Unicode suites with 19,346 line-break and 853 grapheme rows. Checks included 255,266 decisions and histories and 335 resumptions. A separate Rust driver checked 10,747,904 output words in each mode against a matched Rust algorithm, including all 1,024 incoming summaries. See `checks/final-line.log` and `checks/flags.log`.

[observed] `src/runtime/timing.rs` exercises the decision loop with the same 512 windows of 64 descriptors for each implementation. It copies each input into stack storage and exposes the full output to the optimizer barrier. The two K functions share the same generated Rust calling convention. The Rust control uses the packed algorithm directly. Rust can optimize across the driver boundary. These measurements exclude token preparation, the rest of Exact3 and shipping Rust. No heap storage is added to the K loop. The caller allocates the test corpus before timing.

[observed] The initial run (`runtime.txt`) showed a large regression on alphabetic descriptors with spaces. We then tested two interventions outside the compiler. `src/runtime/link.sh` links the LLVM bitcode for both emitted C files before optimization. A second arm additionally marks `transition` for mandatory inlining. The two interventions each matched the same 10,747,904 reference words. Only the ordinary and forced compiler builds ran the full text suite. The table gives median ns per input word on the M5 Ultra, across three invocations with 18 balanced execution orders each. The numbers in each cell are matched Rust, single-file K and split K, in that order. `runtime-summary.txt` also lists each invocation's paired ratio.

| Experiment | Alphabetic with spaces | Random descriptors | Split K object text |
| --- | ---: | ---: | ---: |
| Ordinary objects | 0.723 / 0.696 / 1.598 | 8.687 / 7.769 / 8.663 | 2,284 B |
| Linked bitcode | 0.735 / 0.695 / 1.612 | 8.181 / 7.538 / 8.679 | 2,276 B |
| Linked with inline hint | 0.730 / 0.703 / 0.696 | 7.811 / 6.928 / 8.170 | 2,740 B |

[observed] Disassembly shows a call to `transition` in the loop for both ordinary objects and linked bitcode. The hinted build calls `allows_nonspace` on the slower path and skips that call for the common alphabetic case. The single-file kernel uses 2,164 bytes of object text. Across invocations the split to single-file median ratios were 2.29–2.30 on alphabetic inputs and 1.11–1.17 on random inputs. With the hint the ranges were 0.98–0.99 and 1.11–1.18. The random distribution includes unreachable states. The repeated orders are dependent observations, insufficient to demonstrate parity.

[inferred] Keep this loop and its transition in one module for now. An imported call per token can cost more time than the decision on common inputs. Test a release-only cross-module optimization against moving a whole window per call. Account for added object bytes, compilation cost and changed invalidation when an importer consumes a private body. Keep the development path independent and repeat integrated measurements before changing adoption status.

## Repeated tokens and spaces

[observed] On 2026-12-13 we revisited the mixed-text gap in [fast transitions](#fast-transitions). The experiment starts at Laser tree `963d7768fc39` and Exact3 `c412b1a326ed`. The Rust adapter still borrows at most 16 slots for one call, owns the suspended state and discards buffered decisions on edit. The [K loop](../examples/line_break/kernel.lsrk.in) can skip most of the rules for some identical descriptors and for ordinary classes following spaces. Identical words alone are insufficient. Flags can change the break before a regional indicator, and a joiner can suppress a break.

### What the proof caught

[observed] The first draft allowed a break between two identical descriptors of class H2 with the dotted-circle bit set, followed by class VF. The previous rule treats both as aksaras and suppresses that break. A research translator over TypedIR and Lean found this counterexample with two `1044` words. It is synthetic. Removing the dotted-circle guard passed both 10,747,904 sampled words and 19,346 line-break conformance rows. The [new regression](../examples/line_break/checks.rs.in) failed on that draft and passed after the correction. We excluded the draft from performance conclusions.

[observed] In the local evidence folder `Laser-Decisions.qvOLoy`, `generated/original.lsrk` preserves the earlier kernel. For each corrected variant `generated/Trace.lean` compares the output and all five next locals on arbitrary six-word input. Induction carries equality through any finite list of two-ahead words and a split followed by resumption from that modeled state. Removing the dotted guard, changing the opening punctuation guard and reversing regional-indicator parity each produced a counterexample. The argument trusts the translator and Lean's native bit-vector checker. It cannot establish Unicode semantics, native code correctness or which checkpoint the Rust host may reuse. The ordinary verification command separately proves the count on normal return. The build report labels the postcondition unevaluated in that invocation.

### Review and measurements

[observed] [Astra](reviews/0038-decisions.astra.md), [Fable](reviews/0038-decisions.fable.md) and [Neon](reviews/0038-decisions.neon.md) reviewed the same source, plan and preliminary evidence independently before full timing. All three conditioned experimental retention on measurement. We included prior and revised direct Rust, an identical K binary under another name to estimate noise, and separate 64-token and Rust-through-the-generated-binding comparisons. The longer window permits more speculative work. A separate Rust object behind the same C ABI isolates part of the effect of changing the call boundary. Inlining, placement and code generation can all differ.

[observed] On an M5 Ultra with Clang 22.1.8 and consumer rustc 1.100.1 we randomized order within each round and discarded one warmup. Each link order used 43 primary rounds, five inputs, three operations and seven arms. We report median paired time changes with simultaneous 95% sign intervals over 90 comparisons within each order. Negative favors K. The two orders share inputs and hardware. The intervals assume sufficiently independent rounds and do not correct for repeated variant selection. We also ran 35 rounds of individual public calls with 72 comparisons across the two orders. All tables, absolute timings, early and late medians, dumps' hashes and memory counts are in the evidence folder.

[observed] The first corrected version took 11.9% and 11.8% less time than prior K for public mixed-text opportunities. For the 18 passages of Exact3's `breaks.txt`, withheld from the initial screen, it took 9.2% and 7.3% less. The individual comparisons found a Hebrew passage 4.4% and 4.2% slower. In `letters/` we generalized the ordinary letter shortcut to both AL and HL in K and matched Rust. That passage then took 31.0% and 31.8% less time, but one Khmer passage took 2.9% more [+1.2, +6.2] in the default layout and 1.2% more [−2.9, +2.3] in reverse. This missed our stricter individual criterion. After this diagnosis the passages are tuning data.

[observed] A named membership helper and one long disjunction both proved equivalent but grew the first corrected object and took 2.205 and 2.221 ns per mixed word against 2.078. In another screen generated masks used 80 fewer text bytes and took 2.272 and 2.276 ns against 2.299. Those small timing differences are descriptive. The backend already recognizes part of the class list as a bit test. A single pass over a deterministic mixture of passage fragments reduced kernel time by 31.5% for the first correction. It reuses text and cannot stand in for a live application.

[inferred] Keep the named classes visible. The 14-way predicate is harder to maintain than Rust's `matches!`. These controls give too little evidence for new syntax or for changing the compiler, the status ABI or verification. The remaining general rule is the fallback. Revisit class membership when a second workload needs it.

### Ordinary and zero-width spaces

[observed] The final candidate in `spaces/` takes the same decision before an ordinary space and a plain zero-width space. Only a mandatory predecessor permits a break there. Ordinary spaces carry the previous non-space class and initial quote. A plain zero-width space starts a new history. The general rules still handle descriptors carrying exceptional properties. Both Rust and K implement this distinction.

[observed] Verification approved 28 of 28 CheckIr sites on the final kernel and proved its count postcondition. Ordinary and forced C emitted zero and two checks respectively. The release objects were identical. The two development objects differed. Each of the four matched the earlier packed Rust oracle on 10,747,904 words. Ordinary K, forced K, forced development K and the matched Rust control each passed 92 integrated tests with seven ignored by default. Coverage includes 255,266 decisions and histories, 335 resumptions, 11,529,602 synthetic class windows and 154 lookahead edits. Separate full suites passed all 19,346 line and 853 grapheme rows. The standalone example also passed with shipping Rust graphemes and built with `exact_core_no_std`.

[observed] Executable text in the K object grew from 2,164 to 2,424 bytes. The linked default measurement executable stayed at 1,241,944 bytes. Allocation calls, requested peak heap and net live growth match prior K and the matched Rust control on both passes. Peak additional job bytes for K versus shipping Rust were 8,980 vs 8,916 on labels, 702,756 vs 712,932 on ASCII, 576,148 vs 585,300 on mixed text, 535,856 vs 544,144 on marks and 62,516 vs 68,660 on the corpus. These exclude stack, static tables and allocator overhead. Jobs use plain items, unit polling and a deterministic shaper.

[observed] The Laser workspace tests overlapped parts of the first timings of this candidate. In `spaces/overlap`, public mixed opportunities took 11.0% and 9.6% less time than previous K. Matched Rust took the lead in one order on mixed and combining marks. We preserved that sample and repeated both primary orders and individual comparisons with the same binaries and seeds after the tests finished.

[observed] In the repeat, public opportunities on the Hebrew passage took 31.0% and 29.5% less time than previous K. The Khmer estimates were −1.4% [−14.9, +0.9] and −4.2% [−7.7, +0.5]. Both intervals cross zero. None of the 18 individual comparisons showed a resolved regression in either order. Some remain imprecise. For example, the first order for one Arabic passage allows as much as a 26.1% slowdown. Its duplicate control allows 26.7%.

[observed] Final paired elapsed changes follow. The first two columns compare against the K example before this study. Matched Rust uses the same packed representation and shortcuts. The final two columns include the comparison to shipping algorithms. The job rows against shipping include the K grapheme change.

| Workload | Prior K | Prior K reversed | Matched Rust | Matched reversed | Shipping | Shipping reversed |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Label opportunities | −2.8% [−5.4, +0.2] | −2.0% [−8.9, +4.1] | +0.1% [−3.5, +4.3] | +0.2% [−6.7, +4.6] | −30.9% [−33.5, −27.0] | −29.7% [−36.7, −24.2] |
| ASCII opportunities | +2.4% [−1.7, +7.7] | +1.6% [−5.5, +9.0] | +0.1% [−7.8, +7.7] | −0.5% [−8.4, +10.2] | −58.4% [−61.9, −54.8] | −57.2% [−61.6, −53.4] |
| Mixed opportunities | −10.8% [−13.5, −8.6] | −10.6% [−21.2, −1.5] | +1.3% [−1.6, +5.1] | +2.8% [−3.9, +12.2] | −41.2% [−43.9, −40.1] | −39.0% [−43.6, −35.0] |
| Combining mark opportunities | −0.9% [−5.1, +4.5] | −1.1% [−4.3, +9.0] | +5.0% [−0.1, +12.8] | +1.8% [−3.4, +12.3] | −26.5% [−29.9, −23.4] | −23.8% [−29.3, −10.6] |
| Corpus opportunities | −5.9% [−10.4, +0.3] | −7.7% [−12.5, +7.8] | +3.3% [−3.5, +10.5] | +1.2% [−2.6, +13.0] | −38.0% [−41.3, −31.2] | −36.5% [−39.3, −32.2] |
| Mixed CSS | −4.5% [−10.4, −0.9] | −4.9% [−8.9, +2.0] | +1.6% [−3.3, +5.5] | +0.4% [−6.3, +9.8] | −17.3% [−20.8, −14.7] | −17.5% [−20.2, −9.0] |
| Corpus CSS | −3.5% [−7.1, +1.7] | −7.7% [−15.2, −3.3] | +1.0% [−3.8, +5.7] | −1.3% [−10.6, +3.5] | −18.1% [−21.8, −11.9] | −18.6% [−22.4, −16.0] |
| Mixed preparation | +0.1% [−2.0, +4.6] | −0.9% [−3.0, +9.9] | +1.0% [−3.7, +5.6] | +0.1% [−4.3, +7.0] | −7.3% [−10.0, −4.7] | −5.3% [−12.5, +0.9] |
| Corpus preparation | +0.5% [−6.1, +7.3] | −0.9% [−14.7, +11.1] | 0.0% [−6.9, +11.0] | −0.1% [−12.1, +11.5] | −9.9% [−15.7, −4.3] | −10.8% [−21.7, −3.2] |

[observed] For mixed opportunities the extra 33-round diagnostic found K versus Rust behind the generated binding at +1.9% [−3.2, +6.1] and +0.1% [−10.1, +9.3]. Against the 64-token Rust reference the same changes were +2.3% [−1.1, +5.8] and −1.0% [−4.5, +4.9]. The noise control in the latter order spanned −18.0% to +15.2%. The measurements cannot identify a precise ABI cost. See `spaces/boundary`, `spaces/boundary-alt`, `spaces/results.txt` and `spaces/checks/individual.txt` for all comparisons.

[observed] The clean repeat met the experimental criterion in both layouts. Mixed opportunities improved in the early and late halves of each run. The reduction for all 18 passages together remains uncertain. ASCII medians rose in both orders. Whole-job changes against previous K are unresolved for every input. No primary comparison establishes parity against matched Rust in both layouts. Against shipping Rust, both orders show a clear reduction in time for public opportunities on every input. Some integrated comparisons remain open.

[inferred] Keep the corrected [example](../examples/line_break/README.md) and its negative controls. Keep shipping Rust in Exact3. The best next measurement is to profile preparation with real styles and shaping on fresh multilingual text, with particular attention to the ASCII cost, cancellation latency and the work outside this loop. The interval width still permits meaningful slowdowns. Further shortcuts would add more duplicated rules without explaining the cost of the full job.

## Resolving tokens across windows

[observed] At Exact3 `c412b1a3`, `push_token` folds ambiguous classes and combines marks and joiners with the preceding base before either public or CSS decisions. Changing the previous row can affect an edit after a window boundary. The new [K resolver](../examples/line_break/kernel.lsrk.in) implements these LB1, LB9 and LB10 decisions on up to 32 scalars. The [Rust adapter](../examples/line_break/adapter.rs.in) still owns Unicode lookup, the strictness callback at the original byte offset, copying the result into the token store, the two predecessor tokens and the budget. The prior 16-token K decision pass follows. This experiment uses shipping Rust graphemes throughout.

[observed] A scheduled charge can become due before the next scalar. The adapter finishes the paid prefix, releases its loan and suspends before lookup and callback for that scalar. On resume the first scalar consumes the saved charge. The adapter carries the last resolved class from the actual store across both kinds of boundary. Fixed scratch lives in a synchronous frame. No pointer into it crosses a poll.

[observed] The final normal and forced builds and the corrected packed Rust control each passed 93 tests, with seven ignored by default. The separate Unicode 18 line suite passed all 19,346 rows. Checks include all scalar values in contiguous pages under both strictness policies, 1,216 comparisons of rows, callback offsets and suspension history plus four edge cases, edit and resumption tests, and full state dumps on six input groups. Losing the last class at each window failed the token test. The ordinary example also built with `exact_core_no_std`. The combined K module received 33/33 Lean site approvals and two count proofs. It emitted zero checks normally and six when forced. Clang produced identical release objects. This is one optimized implementation. These proofs do not establish Unicode semantics, class table identity, initialized token contents or the native ABI.

[observed] [Astra](reviews/0038-tokens.astra.md), [Fable](reviews/0038-tokens.fable.md) and [Neon](reviews/0038-tokens.neon.md) independently reviewed the same source, research draft and initial timings. All three found that the direct Rust control matched resolution but used earlier Hebrew and zero-width space shortcuts in the decision pass. The packet retains the initial 17 observations, eight reversed pairs plus a final draw, in `results/times.jsonl`. Supersede that integrated comparison. The first 1,216 direct comparisons also included 608 unscheduled runs. Their scheduled halves started at step zero.

[observed] The revised test exercises every starting step, a stateful strictness callback and cancellation at all pending polls. Comparison includes 1,024 completions and 3,151 stops with an empty fragment release queue after each drop. An intentionally double-charged scalar on resumption failed this test. Token rows are plain values. The test cannot establish teardown of unrelated owned payloads. Within a window some callbacks precede materialization of earlier rows. Callback order and arguments are observable. The store is private and the experiment makes no guarantee about intervening allocator calls or allocation failure.

[inferred] The exclusive synchronous slice works well for a stateful scan. Rust's match arms communicate the disjoint class cases more clearly. The K loop is short, but both sides need to distinguish phase-specific words. Bit 7 can mean context, replacement, East Asian width or numeric history. A raw word of the wrong kind still typechecks. The host now names the resolver masks and checks enumeration order during compilation. The K generator separately checks the same pinned enumeration. Keep the bounds and base assertions, status result and [forced checks](0038.000-forced-checks.rfc.md). A count proof alone cannot justify removing them. All three reviewers favored waiting on language changes. Reconsider distinct packed types or generated field access if another port encounters the same problem.

### Token and preparation measurements

[observed] The corrected comparison in `Laser-Tokens.iLwx9e/results/{followup,relink}` aligns both decision shortcuts. Prior K uses shipping tokenization with K decisions. Matched Rust uses both packed loops in Rust. The full tables also cross the two engines independently, run a Rust resolver behind the generated calling interface with K decisions, and repeat the K binary in another process. The release build uses ThinLTO for Rust. The native resolver and Rust ABI control are separate objects. Each comparison uses the same Rust grapheme implementation.

[observed] The five original groups contain twelve labels, repeated ASCII, mixed scripts, combining marks and all 18 corpus passages respectively. CJ adds a strictness-heavy diagnostic. Tokens use an unscheduled constant policy. Scheduled tokens include work setup, a fresh arena, byte-dependent strictness and polling to completion. Rules time public opportunities. CSS starts with grapheme boundaries and polls scheduled decisions. Jobs prepare a paragraph with the deterministic shaper and unit poll budgets, then drain the queue. Final layout is in the untimed dump only. Across the six groups, public histories, scheduled results, cancellation positions and remaining charges for five step seeds, and paragraph dumps agreed.

[observed] Negative percentages mean less time with K. Brackets give pointwise intervals. Each of 18 blocks averages two paired percentage changes in opposite orders. We report the median and the fifth and fourteenth ordered values, about 96.9% coverage for a median under independent blocks. Order and workloads are shuffled. The second run reverses symbol order at link time and uses another seed. These are warm repeated inputs on one Apple M5 Ultra. Machine drift, code layout and many comparisons limit inference.

| Input and stage | Shipping Rust | Shipping relinked | Prior K | Prior K relinked | Matched Rust | Matched relinked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| label tokens | +76.2 [+67.7, +82.5] | +65.2 [+59.2, +70.5] | +80.2 [+71.2, +82.4] | +66.7 [+59.9, +69.6] | +13.5 [+10.6, +16.3] | +7.6 [+6.6, +8.9] |
| ascii tokens | +145.9 [+139.6, +150.7] | +131.7 [+128.2, +135.7] | +147.0 [+143.8, +151.7] | +133.0 [+127.7, +137.0] | +39.4 [+36.4, +40.9] | +29.3 [+27.7, +31.1] |
| mixed tokens | +59.1 [+55.3, +60.5] | +54.4 [+51.6, +56.4] | +61.0 [+56.7, +62.1] | +53.8 [+53.0, +55.7] | +24.3 [+21.9, +25.2] | +18.2 [+16.3, +19.8] |
| marks tokens | +56.6 [+54.7, +58.3] | +52.6 [+50.5, +54.4] | +56.1 [+52.2, +57.7] | +51.2 [+48.1, +52.3] | +15.4 [+14.4, +16.4] | +9.5 [+7.1, +10.5] |
| corpus tokens | +7.2 [+4.1, +8.0] | +4.6 [+3.8, +4.7] | +6.8 [+4.3, +8.4] | +4.6 [+3.9, +4.9] | +9.9 [+7.9, +12.2] | +7.1 [+5.6, +8.7] |
| cj tokens | +56.4 [+55.5, +58.9] | +45.5 [+43.9, +46.8] | +57.4 [+54.3, +59.3] | +44.6 [+43.8, +46.0] | +23.3 [+21.5, +24.2] | +16.9 [+15.7, +18.4] |
| label scheduled | +6.6 [+4.7, +8.1] | -1.6 [-4.9, +0.9] | +4.7 [+1.2, +6.1] | +2.6 [-3.5, +4.2] | +3.0 [-1.1, +5.2] | +5.7 [+2.6, +6.8] |
| ascii scheduled | +69.1 [+67.5, +70.2] | +68.5 [+66.7, +70.6] | +70.2 [+67.8, +72.2] | +67.2 [+66.1, +68.8] | +28.2 [+26.3, +29.4] | +28.3 [+27.3, +29.4] |
| mixed scheduled | +36.3 [+34.9, +38.9] | +35.9 [+34.5, +37.3] | +37.4 [+35.6, +38.9] | +35.5 [+34.8, +38.5] | +14.8 [+13.2, +15.9] | +18.0 [+16.1, +19.1] |
| marks scheduled | +42.2 [+40.5, +42.9] | +40.1 [+38.8, +41.6] | +40.2 [+39.1, +42.0] | +40.9 [+39.0, +44.1] | +11.3 [+10.6, +12.3] | +13.0 [+11.0, +13.4] |
| corpus scheduled | +4.8 [+2.3, +6.6] | +3.9 [+2.5, +5.4] | +4.7 [+3.3, +6.5] | +5.0 [+2.7, +5.6] | +5.8 [+4.7, +7.1] | +6.7 [+4.4, +8.1] |
| cj scheduled | +39.1 [+37.2, +42.0] | +38.6 [+38.1, +40.7] | +40.3 [+38.1, +43.8] | +41.0 [+38.9, +43.9] | +10.2 [+9.3, +11.3] | +9.6 [+9.2, +11.1] |
| label rules | -13.7 [-15.4, -12.1] | -12.5 [-15.6, -11.9] | +27.0 [+22.8, +29.0] | +29.2 [+25.4, +32.3] | +0.2 [-1.4, +3.7] | +4.7 [+2.7, +6.4] |
| ascii rules | -39.6 [-40.2, -37.4] | -39.9 [-41.0, -37.8] | +26.7 [+25.8, +27.8] | +27.2 [+24.9, +29.3] | +15.8 [+13.0, +18.0] | +16.1 [+14.1, +17.4] |
| mixed rules | -26.7 [-28.0, -25.9] | -27.7 [-28.7, -26.8] | +24.3 [+22.4, +27.6] | +25.5 [+24.3, +26.7] | +10.6 [+7.3, +11.4] | +9.1 [+8.2, +9.6] |
| marks rules | -3.7 [-5.6, -1.9] | -4.0 [-5.3, -3.3] | +31.6 [+29.7, +33.7] | +31.1 [+29.0, +32.7] | +9.7 [+5.7, +11.6] | +4.9 [+3.9, +6.8] |
| corpus rules | -35.5 [-36.6, -34.7] | -37.3 [-37.9, -36.4] | +2.4 [+1.0, +4.4] | -1.0 [-1.6, +1.5] | +5.3 [+3.6, +8.1] | +4.2 [+3.4, +6.1] |
| cj rules | -6.5 [-8.2, -5.2] | -8.8 [-10.0, -7.2] | +15.4 [+13.4, +16.0] | +12.3 [+11.0, +16.5] | +9.4 [+7.3, +10.8] | +8.7 [+6.8, +10.0] |
| label css | -2.4 [-4.5, -0.7] | -3.1 [-4.8, -1.9] | +13.3 [+10.6, +15.5] | +8.5 [+7.6, +11.0] | +6.8 [+4.8, +10.0] | +2.8 [+0.4, +4.6] |
| ascii css | -13.4 [-14.8, -12.1] | -16.2 [-17.4, -15.1] | +17.3 [+15.2, +18.8] | +13.8 [+11.9, +15.5] | +12.6 [+9.1, +15.2] | +10.5 [+8.5, +12.5] |
| mixed css | -11.9 [-13.0, -10.5] | -11.4 [-12.5, -11.1] | +7.0 [+5.3, +8.1] | +6.3 [+5.6, +7.9] | +7.0 [+5.5, +7.5] | +7.3 [+6.3, +8.8] |
| marks css | +2.8 [+1.3, +4.9] | +1.6 [+0.4, +3.5] | +13.2 [+11.8, +14.2] | +12.2 [+11.3, +13.1] | +7.7 [+6.5, +8.5] | +7.3 [+6.1, +8.4] |
| corpus css | -19.7 [-20.2, -18.9] | -20.7 [-21.6, -19.0] | -2.9 [-4.4, -1.6] | -3.3 [-5.5, -1.7] | +2.5 [+1.2, +4.8] | +2.7 [+1.2, +4.1] |
| cj css | -18.2 [-20.7, -16.3] | -19.7 [-21.4, -18.5] | +1.1 [+0.3, +2.8] | +3.0 [+1.4, +3.3] | +1.0 [-0.4, +2.9] | +1.5 [-0.3, +9.6] |
| label job | -4.5 [-6.9, -2.0] | -4.7 [-5.7, -3.3] | -2.0 [-4.4, +0.4] | -2.8 [-3.5, +0.4] | -3.3 [-5.2, -0.9] | -1.8 [-3.8, -0.4] |
| ascii job | -5.1 [-6.5, -4.3] | -5.5 [-7.1, -3.4] | -0.2 [-2.8, +1.6] | -0.1 [-0.5, +0.9] | +0.4 [-1.0, +1.4] | +1.0 [-0.2, +2.0] |
| mixed job | -3.7 [-5.0, -0.8] | -6.2 [-7.3, -4.9] | +2.7 [+1.1, +4.7] | -0.1 [-2.1, +0.8] | +0.7 [-0.5, +2.6] | -0.5 [-2.2, +0.6] |
| marks job | -3.0 [-4.9, -2.2] | -4.5 [-5.7, -3.8] | +2.2 [+0.4, +3.6] | +1.1 [-0.8, +1.8] | +1.0 [-1.3, +2.2] | +0.3 [-0.6, +1.8] |
| corpus job | -9.5 [-11.2, -8.3] | -8.2 [-9.3, -5.8] | -1.6 [-3.5, -0.5] | +0.1 [-3.5, +2.5] | -1.1 [-2.6, -0.3] | +1.9 [-1.9, +4.4] |
| cj job | -9.3 [-10.5, -8.3] | -11.1 [-12.6, -9.4] | +1.3 [-0.1, +3.0] | +0.9 [-0.9, +2.7] | +0.7 [-0.2, +1.8] | +0.1 [-2.0, +1.1] |

[observed] Job allocation counts in table order were 485, 114, 2,563, 4,403, 1,025 and 3,160 for each implementation. K peak requested bytes were 9,004, 702,780, 576,172, 535,880, 62,540 and 495,500. Shipping used 8,916, 712,932, 585,300, 544,144, 68,660 and 539,812. Both packed engines added 24 bytes per job over prior K. Tokenization alone matched allocation counts and peak bytes for each work mode. No net growth remained at the end of either pass. The token future grew from 376 to 400 bytes. Synchronous scratch arrays have a combined source size of 640 bytes, outside the future. Requested heap excludes stack, allocator overhead and tables. The K object text segment grew from 2,440 to 2,628 bytes.

[observed] The corrected direct Rust resolver has no separately visible call in the symbol and branch listings. Both external resolvers do. Unstripped instruction bytes agreed with the timed release in each arm before reordering. On ASCII the new tokenizer took 145.9% and 131.7% more time than shipping. The gaps were 39.4% and 29.3% against direct packed Rust and 15.4% and 27.3% against the Rust resolver behind the same interface. The latter also keeps K decisions. Even the token-only comparison changes when only the unrelated decision engine is switched. Code layout matters. The differences cannot identify a universal cost per call.

[observed] On the five original workloads, preparation took 3.0–9.5% less time than shipping in these runs. The earlier K decision pass already provided substantial savings. Against prior K, the new token pass increased elapsed time for public opportunities on every original input in both layouts. CSS on combining marks also took 2.8% and 1.6% more time than shipping. Integrated parity against matched Rust remains open.

[inferred] **Retain the experimental example and keep Rust in Exact3.** The performance issue crosses language boundaries. Both packed paths stage values and walk them again. In the separate optimization pass, first measure eliminating the parallel character array by carrying the original scalar alongside the low eight bits, with checked reconstruction and offsets computed from the original UTF-8 length. Compare the same change in Rust. Include callback-heavy input, both link layouts and the cancellation controls. Check real styling and shaping before treating the job numbers as application performance.

## CSS break kinds

[observed] At Exact3 `c412b1a3`, the existing K tokenizer identifies the base of a marked run and the preceding K decision pass advances default Unicode history. CSS needs the actual characters on either side, their raw classes, the last resolved token, the resolved right token when present, and an independent style choice. A missing right token inside an absorbed suffix differs from end of input. The new [K policy](../examples/line_break/kernel.lsrk.in) decides every suppression, soft, emergency, forced and end result. It also handles the ordering of dictionary, word, punctuation and East Asian overrides.

[observed] The [adapter](../examples/line_break/tailor.rs.in) asks for style at the original left byte, keeps the lookahead state and calls K once per nonzero cluster boundary with eight scalar values. K receives no pointers or callbacks. All work charges, shaping, style lookup, dictionary query, grapheme boundaries, projection, restoration and publication stay in Rust. A minus is one ASCII byte, so a preceding ASCII alphanumeric byte is equivalent to a preceding ASCII alphanumeric character. A UTF-8 continuation byte cannot qualify.

[observed] Lean approved 44/44 sites in the combined module and proved that `tailor` returns at most four. The compiler accepted `no_alloc` and `no_trap`. The ordinary build emitted zero runtime checks. The forced build emitted six. Both produced byte-identical optimized objects. The unoptimized forced object was distinct and passed the suite too. The result bound leaves rule selection open.

[observed] The previous Rust CSS loop remains a test oracle over the same K tokens and decisions. On 12 texts, 360 styles and two hint settings, all 8,640 output vectors agreed, including both checkpoint states. Five prefixes and all 256 initial step counts produced 1,280 matching histories. We compared stateful style callback traces, polls, remaining work budget and 7,910 cancellations. The arena release queue stayed empty.

[observed] The [Astra](reviews/0038-css.astra.md), [Fable](reviews/0038-css.fable.md) and [Neon](reviews/0038-css.neon.md) reviews covered the same first version and initial timings. All recommended keeping the example experimental. They questioned eager host work, the positional arguments, the result bound as evidence of behavior, and the effect of process placement. The original review packet included the benchmark template without the step that injects its persistent loop. The corrected packet `Laser-Tailoring.MMT0gp` includes `src/instrument.py` and the resulting `results/code/runner.rs`.

[observed] Rust and K now consume [one definition of the flags and outcomes](../examples/line_break/css_words.rs.in). This produced the same K release object. The adapter skips dictionary searches for no-wrap, anywhere and break-all, and skips CJK property queries when the right character is absent or ASCII, or wrapping policy rules them out. It still computes a right token decision even when CSS can short-circuit. The dictionary lookup here reads previously supplied hints. The callback to the shaper remains in the Rust flow pass.

[observed] Exchanging mandatory and end precedence, dropping dictionary hints and reversing the tab condition all retained 44/44 site approvals but failed the CSS matrix. Transposing the two raw classes, the two resolved classes or two context flags in Rust also failed it. Three separate attempts to express precedence or emergency eligibility with disjunctive postconditions produced `Unsupported`. The [regression tests](../examples/line_break/tailor_tests.rs.in) exercise 1,254,400 combinations of left class, right class including end, and policy bits with one context per combination. Another test deliberately supplies a boundary inside an absorbed mark. A soft break there carries the same state on each side. These checks leave the three conditional properties unproved.

[observed] The final K example passed 97 integrated tests with seven ignored by default, plus the separate 19,346-row Unicode line suite and a no-std build. On those same input strings, six styles and two hint settings produced 232,152 vectors containing 501,802 decisions. Their bytes, kinds and both public checkpoint histories matched the shipping Rust dump exactly. This checks agreement with the pinned implementation. Here the Unicode corpus supplies input strings only.

[inferred] Keep the ordered early returns. A character literal is easier to audit than a hexadecimal number for punctuation. The side-by-side comments and shared names help. Eight positional integers leave room to exchange arguments, especially on the Rust side of the generated binding. The incorrect host variants show why this matters. Keep the status check and invalid-code arm. There is insufficient evidence for a new syntax or ABI sub-RFC. Before changing the binding, measure how much of the cost remains with a cheaper representation of the facts supplied by Rust.

### CSS measurements

[observed] All arms keep shipping Rust graphemes. The comparisons below use shipping Rust, the previous K tokenizer and decision pass with Rust CSS, and optimized Rust with the same packed loops and the original short-circuit CSS. The packet also measures direct packed Rust for all three passes, only the policy replaced by direct Rust, a separately compiled Rust policy behind the generated interface, the first K revision and an independent process with the same K executable.

[observed] Tailored includes synchronous grapheme discovery. CSS measures scheduled interpretation with clusters already available. Jobs include preparation, unit budget polls and release draining with a deterministic shaper. Final layout is in the correctness dump only. Styled uses loose line breaks, preserved spaces and break-word. Every third cluster supplies a synthetic dictionary hint for its two section measurements. Jobs use the shaper's ordinary behavior. Untimed dumps also compare public opportunities and cancellation progress at five starting step counts.

[observed] Each cell gives a median percentage change in elapsed time with K. Negative means faster. Each of 18 blocks averages two opposite orders with shuffled workloads. The fifth and fourteenth ordered changes give a pointwise 96.9% median interval if blocks are independent. They share a machine and some processes. We retained a shorter run in `results/noisy` where two copies of K differed by 13.5% on the relinked label job. The tables use a repeat with a longer target per observation, six fresh process groups per layout and reversed symbol order in the second layout. Treat small differences and differences comparable to the repeat control as uncertain.

| Workload | Shipping | Shipping relinked | Prior K | Prior K relinked | Packed Rust with original CSS | Same relinked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| label tailored | +2.1 [-3.1, +8.7] | +2.2 [-0.5, +6.0] | +5.3 [+2.1, +8.6] | +5.9 [+1.8, +12.9] | +4.6 [+1.1, +8.7] | +8.2 [+2.6, +11.6] |
| ascii tailored | -6.9 [-12.0, -4.9] | -7.5 [-10.3, -5.8] | +9.9 [+8.5, +11.8] | +9.1 [+7.6, +11.2] | +11.0 [+9.5, +14.7] | +16.1 [+13.8, +17.7] |
| mixed tailored | -2.1 [-6.3, +1.3] | +1.0 [-1.9, +2.4] | +4.9 [+4.0, +10.4] | +4.0 [+2.5, +7.2] | +7.9 [+6.3, +11.5] | +9.4 [+7.4, +13.3] |
| marks tailored | +10.5 [+9.3, +14.7] | +11.7 [+9.5, +13.8] | +5.5 [+4.6, +7.2] | +7.3 [+4.9, +9.4] | +7.2 [+4.1, +8.5] | +9.3 [+7.9, +11.5] |
| corpus tailored | -8.7 [-10.4, -6.4] | -8.1 [-10.5, -7.6] | +4.2 [+0.6, +5.8] | +4.9 [+2.6, +6.7] | +4.9 [-0.0, +7.7] | +5.6 [+1.7, +7.0] |
| styled tailored | -2.7 [-7.9, -0.6] | -3.8 [-5.8, -1.8] | +7.0 [+1.6, +8.3] | +6.2 [+2.5, +8.2] | +9.3 [+5.5, +11.4] | +9.4 [+5.8, +10.7] |
| label css | -0.7 [-4.5, +1.9] | -0.9 [-3.5, +1.4] | +0.3 [-2.2, +4.4] | +7.3 [+4.3, +10.3] | +1.3 [+0.0, +7.7] | +5.0 [+1.6, +8.9] |
| ascii css | -11.7 [-12.9, -11.1] | -11.4 [-12.5, -9.3] | +7.2 [+5.2, +9.1] | +7.0 [+3.7, +10.6] | +14.3 [+11.0, +16.9] | +16.7 [+13.1, +19.7] |
| mixed css | -7.8 [-11.1, -6.9] | -8.1 [-10.3, -5.9] | +6.3 [+5.1, +7.0] | +4.5 [+2.1, +5.6] | +12.6 [+9.3, +14.6] | +12.0 [+8.1, +12.8] |
| marks css | +5.9 [+5.3, +7.5] | +6.9 [+4.1, +9.3] | +9.8 [+8.0, +13.0] | +8.6 [+7.6, +10.3] | +14.9 [+13.5, +17.8] | +15.6 [+14.3, +18.3] |
| corpus css | -15.2 [-16.6, -8.6] | -15.6 [-17.4, -14.0] | +7.3 [+3.3, +12.1] | +6.2 [+2.4, +8.7] | +9.4 [+5.6, +11.0] | +7.4 [+4.8, +10.2] |
| styled css | -9.4 [-12.0, -7.5] | -8.9 [-9.6, -7.4] | +5.7 [+4.5, +8.6] | +8.4 [+6.7, +12.0] | +10.0 [+7.7, +12.0] | +13.3 [+11.6, +16.7] |
| label job | +3.2 [-1.2, +5.4] | +1.2 [-4.5, +4.7] | +3.0 [+0.5, +6.3] | +2.4 [-0.2, +5.5] | +1.1 [-2.2, +6.8] | -2.3 [-5.1, +4.0] |
| ascii job | -4.1 [-4.8, -1.6] | -3.1 [-5.4, -1.7] | +1.5 [-1.7, +3.4] | +1.3 [-1.0, +2.5] | +1.2 [-0.8, +3.4] | +1.5 [-0.4, +5.2] |
| mixed job | +1.0 [-0.8, +6.8] | +1.4 [+0.1, +2.7] | +1.6 [-0.0, +5.4] | +2.6 [+1.1, +6.1] | +2.6 [+0.2, +6.1] | +2.9 [+2.5, +6.3] |
| marks job | -0.1 [-2.9, +1.6] | +0.7 [-1.4, +2.5] | -0.6 [-4.2, +1.1] | -0.8 [-2.0, +0.0] | +0.0 [-2.9, +2.4] | +0.8 [+0.1, +2.3] |
| corpus job | -5.0 [-8.0, +0.5] | -0.8 [-5.0, +1.9] | +1.0 [-5.5, +5.1] | +2.9 [-1.7, +5.5] | +2.0 [-8.2, +5.7] | +1.6 [-0.0, +3.7] |
| styled job | -2.3 [-8.4, +1.2] | +0.6 [-1.7, +2.7] | +2.2 [-0.0, +5.9] | +0.6 [-0.4, +2.7] | +1.2 [-1.3, +4.6] | +0.9 [-2.4, +4.5] |

[observed] On this M5 Ultra, scheduled CSS took 7.8–15.6% less time than shipping on ASCII, mixed, corpus and styled text across both layouts. It took 5.9% and 6.9% more time on combining marks. Label results overlap zero. For the five longer workloads the new CSS step cost 4.5–9.8% over the prior K pipeline. Comparing against packed Rust with the original CSS gives a larger 7.4–16.7% gap. The gains over shipping on those four sets already existed before this port.

[observed] Holding the earlier K passes and the new adapter fixed, replacing just the K policy with direct Rust narrowed most of those differences. On ASCII, K took 0.5% and 0.4% longer than that control. On marks it took 3.2% and 3.0% longer. Replacing the K policy with Rust behind the same interface left a 2.6% and 3.4% gap on marks. The job measurements were closer. Even the two identical K processes differed by 2.8% at the median on the first label job. The mixed job took 2.6% and 2.9% longer than packed Rust with original CSS. These measurements cannot establish parity across workloads.

[observed] Both allocation passes matched the prior K pipeline and the packed Rust controls in call counts and peak live bytes. All arms returned to their starting live bytes. Peak extra bytes for preparation were 9,004 / 702,780 / 576,172 / 535,880 / 62,540 / 811,432 in table order, versus 8,916 / 712,932 / 585,300 / 544,144 / 68,660 / 857,924 in shipping Rust. The CSS future for a callback with no captures measured 792 bytes, unchanged from prior K, versus 688 in shipping Rust. These are separate measurements of heap requests and a particular future type. The K object's `__TEXT` grew from 2,628 to 3,528 bytes.

[inferred] **Keep the port as an experiment. Keep shipping Rust.** In the integrated optimization pass, first compare computing decisions only when needed and reusing facts across adjacent boundaries in both languages. Preserve callback order and exact work charging. The direct Rust control suggests that optimizing the cross-language call alone would leave much of the gap. For the next correctness pass, follow the mapping between visible text and source bytes through `project_break_input` and `restore_breaks`. Include omitted cells and edit checkpoints before widening the scope to language runs.

## Paint positions

[observed] At Exact3 `c412b1a3` empty inline boxes and out-of-flow objects have byte positions used for painting. The engine omits them before finding breaks or asking a dictionary. A single visible opportunity can produce two breaks back in the paragraph, plus earlier opportunities at hanging spaces. An empty box can separate two groups of objects. A preserved tab counts as a blank during projection and can start text during restoration.

[observed] The [K functions](../examples/line_break/kernel.lsrk.in) select projection actions, track text since a forced break, mark a place following an empty box and choose one or two positions relative to the omitted run. The [Rust adapter](../examples/line_break/paint.rs.in) owns the loops, cell and style queries, work charges, projected flow and byte map. It skips scanning a gap for a forced break, materializes the selected positions, converts a supplementary end opportunity to soft, inserts earlier hanging breaks and copies both edit histories. Language runs, shaper calls, dictionary remapping and terminal repair stay in Rust. Only scalar words cross the new boundary. No pointer or suspended borrow crosses it.

### Review and revisions

[observed] [Astra](reviews/0038-paint.astra.md), [Fable](reviews/0038-paint.fable.md) and [Neon](reviews/0038-paint.neon.md) independently reviewed the first revision and both layouts. All recommended revising the experiment and keeping shipping Rust. The packet supplied the pinned loop bodies. The patch retains those bodies as test oracles under new names. The tests now compare the two cell classification expressions explicitly.

[observed] Fable predicted that a deliberate change from the preceding blank's style to the following blank's would survive testing. It passed all three original paint tests. A new [mixed-style regression](../examples/line_break/paint_tests.rs.in) rejected it. The final adapter looks up the preceding style only when there is a saved place, a new visible cell and a preceding blank. The caller's optional byte is the source of the pending bit. A marked middle position also lives in a single option. Each call derives its marked bit from that option.

[observed] The [shared table](../examples/line_break/paint_words.rs.in) generates six distinct Rust word types for cell facts, projection actions, visible text, gap state, wrapping facts and positions. Combining the text flag for a literal space with the cell flag for a place failed to compile, even though the latter has the same numeric value as the intended decoration flag. K still uses integer constants and the generated binding takes positional integers. Rust's checked decoding remains necessary.

[observed] All four exports passed `no_alloc` and `no_trap`. The combined module retained 44/44 approved Lean sites. The port adds four proved clauses. Projection returns 0–3, text presence 0–1, and placement 1–6 including the new lower bound. The prover returned `Unsupported` on implications relating hanging to a saved place and a middle choice to a mark. Executable checks exercise those relations on 32,768 projection inputs and 131,072 restoration inputs. Neither proof nor test establishes equivalence for all native executions.

[observed] The Rust comparisons include 95,232 synthetic restoration cases, 864 mixed-style pairs, 256 initial work counts and 4,554 cancellations, checking complete live results, suspension stage, remaining steps, poll count and empty release queues. Independent expected outputs cover consecutive opportunities with different histories at a decorated edge and the original bytes for two Thai dictionary calls. Six other intentional faults failed. Four changed K while retaining 44/44 approvals. Two changed how Rust selects a saved byte or sets the terminal offset.

[observed] The release suite passed 103 tests, with seven ignored by default. The separate 19,346 Unicode line cases exercise the underlying Unicode implementation. The paint tests supply the omitted objects. The `no_std` build succeeded. Ordinary and forced builds emitted zero and six checks and produced identical optimized objects. A distinct unoptimized forced object passed the same suite.

[inferred] In K, six names make the order of placement decisions easy to read. The Rust original is easier to change as a whole. It keeps the rule, the optional offset and the actual write together. Even with the shared definitions the host now spends substantial code on preparing and decoding individual facts. Keep the local type checks. Defer language and binding proposals until we can test the same logic with a larger unit of work on the K side.

### Measuring the mapping

[observed] `Laser-Projection.cHcodH` records two link layouts on Apple M5 Ultra. All paths use shipping Rust graphemes. In the packet tables the second column is K microseconds per whole group. Each later cell is the paired percentage change in elapsed time with K against one of the following controls, in order. Negative means faster.

1. `ship` uses shipping Rust for all line decisions.
2. `prior` keeps the earlier K passes for tokens and breaks with the original Rust projection and restoration.
3. `short` uses packed Rust for the earlier passes, including the previous adapter for CSS with a direct Rust policy. It uses the original Rust mapping.
4. `aligned` uses the same packed Rust passes and the new adapter with all four transitions written directly in Rust.
5. `direct` holds the earlier K passes fixed and implements only the four new exports in direct Rust.
6. `abi` uses those Rust transitions behind the same separate status and output interface, with the earlier K passes.
7. `bare` uses out-of-line Rust with one scalar return and no status or output slot for the new functions. This is a diagnostic for these total functions.
8. `first` is the first K implementation with the eager style lookup and combined action and state.
9. `repeat` runs the same K executable in another process.

[observed] Each layout uses 36 rounds in six fresh process groups. Each block averages two opposite orders. We report the median of the 18 paired changes and the fifth and fourteenth order statistics. These are pointwise 96.9% median intervals under independence, with no multiplicity adjustment. The shared machine and processes limit that assumption. We also compare an alternate order of linker symbols and repeat K. Small differences near the noise control are unresolved.

[observed] `map` projects and restores an already collapsed flow, cloning predetermined opportunities and retaining the projected result through consumption. `lines` runs the scheduled line pass, including projected graphemes, with original cluster starts available. Both start at work step 139. `job` includes cloning items, preparing a paragraph with the deterministic shaper, unit-budget polls and draining releases. A separate instrumented build confirmed one visit to the paint path per paragraph in both shipping and K. Layout and detailed state dumps run outside timing. The six inputs include six short labels, sparse and dense object placement, preserved spaces, multilingual text and hidden-only paragraphs. All use synthetic content. Real font shaping, incremental edits inside the host and application frame time remain open.

| Workload | Shipping | Shipping relinked | Prior K | Prior K relinked | All packed Rust | All packed Rust relinked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| label map | +8.2 [+4.8, +11.3] | +5.8 [+4.3, +9.3] | +14.3 [+8.3, +18.3] | +9.6 [+7.3, +13.5] | +5.7 [+1.4, +7.3] | +1.4 [-1.6, +6.5] |
| sparse map | +20.3 [+18.7, +23.4] | +22.6 [+20.5, +24.5] | +24.9 [+23.9, +25.3] | +26.7 [+25.9, +27.4] | +7.3 [+5.7, +8.8] | +7.8 [+5.8, +8.9] |
| dense map | +4.4 [+3.8, +5.9] | +6.0 [+5.3, +7.0] | +14.6 [+14.0, +16.7] | +16.2 [+15.6, +17.2] | +10.8 [+9.6, +11.1] | +10.9 [+8.7, +11.8] |
| spaces map | +20.6 [+19.4, +23.9] | +20.6 [+19.7, +23.4] | +29.1 [+27.2, +29.8] | +28.0 [+26.5, +29.2] | +10.9 [+10.2, +11.7] | +11.1 [+9.9, +11.6] |
| mixed map | +19.9 [+18.6, +20.2] | +20.8 [+19.7, +21.5] | +23.9 [+22.5, +25.9] | +24.6 [+22.6, +25.9] | +6.8 [+6.1, +8.8] | +8.1 [+6.9, +9.1] |
| hidden map | +54.0 [+51.3, +56.8] | +52.9 [+51.2, +55.5] | +52.1 [+49.6, +53.7] | +52.6 [+47.2, +56.3] | +47.9 [+45.8, +49.7] | +51.6 [+48.1, +54.1] |
| label lines | +7.8 [+6.4, +10.9] | +11.0 [+6.9, +13.7] | +3.4 [+2.0, +5.1] | +4.1 [+2.7, +7.4] | +3.2 [+1.8, +4.1] | +4.6 [+2.1, +5.0] |
| sparse lines | -1.4 [-3.5, -0.3] | -1.4 [-2.3, +0.0] | +8.2 [+7.5, +9.4] | +9.6 [+8.6, +11.6] | +6.9 [+4.9, +7.9] | +6.8 [+5.1, +7.9] |
| dense lines | +5.9 [+5.5, +6.8] | +5.8 [+5.0, +7.4] | +8.0 [+7.4, +8.2] | +8.8 [+7.8, +9.9] | +9.4 [+8.5, +11.0] | +9.2 [+7.4, +11.0] |
| spaces lines | +15.3 [+15.0, +17.1] | +14.7 [+13.5, +16.9] | +13.5 [+12.0, +16.3] | +13.7 [+12.3, +15.0] | +11.8 [+11.0, +12.6] | +10.6 [+8.7, +11.7] |
| mixed lines | +7.5 [+6.5, +8.9] | +7.9 [+7.0, +8.6] | +7.8 [+6.9, +9.7] | +8.3 [+7.1, +8.9] | +6.5 [+5.8, +7.5] | +5.9 [+4.8, +7.6] |
| hidden lines | +50.6 [+47.7, +54.8] | +50.3 [+47.2, +51.8] | +48.1 [+46.5, +50.8] | +48.4 [+47.1, +50.5] | +45.5 [+42.1, +47.9] | +46.3 [+44.5, +47.9] |
| label job | -0.3 [-2.2, +3.0] | +1.4 [+0.2, +3.0] | +2.0 [+0.1, +5.4] | +1.8 [+0.3, +3.6] | +0.5 [-1.2, +3.4] | -1.3 [-3.4, +3.6] |
| sparse job | +0.5 [-0.6, +1.7] | +0.3 [-1.4, +1.0] | +3.7 [+2.2, +4.8] | +3.4 [+2.2, +5.8] | +3.0 [+1.4, +4.0] | +2.7 [+1.5, +3.9] |
| dense job | +0.9 [-0.6, +3.0] | +1.9 [-0.7, +4.8] | +1.3 [+0.5, +2.9] | +0.6 [-0.9, +3.8] | +1.3 [-0.7, +2.6] | +3.6 [+1.3, +4.8] |
| spaces job | +3.2 [+0.8, +4.2] | +0.5 [-1.9, +2.0] | +2.5 [+1.5, +4.7] | +0.9 [-2.3, +3.5] | +0.5 [-1.0, +3.5] | -0.5 [-2.0, +1.4] |
| mixed job | +0.6 [-0.8, +2.5] | +1.6 [+0.2, +4.0] | +0.3 [-1.7, +1.5] | -0.1 [-0.9, +1.2] | -1.3 [-2.4, +1.3] | -0.3 [-1.3, +1.0] |
| hidden job | +0.6 [-0.2, +1.6] | +0.3 [-0.7, +1.2] | +0.1 [-1.7, +1.8] | +0.2 [-1.0, +1.8] | +1.2 [-1.2, +3.3] | -0.3 [-1.6, +2.8] |

[observed] Against shipping Rust the first version increased sparse mapping time by 22.2% and 26.0%, hidden-only mapping by 38.3% and 44.0%, preserved-space line time by 12.2% and 14.6%, and label job time by 4.1% and 4.5%. The table above reports the revision. Comparing both K versions within the same new runs, sparse mapping took 0.5% and 3.7% less time. Hidden-only mapping took 13.4% and 7.0% more. This bundles the style change, altered state representation, decoding and code layout. The initial and revised controls are retained separately.

[observed] On hidden paragraphs the revised mapping took 2.07 and 2.08 microseconds, 54.0% and 52.9% more time than shipping. The corresponding job took 129.26 and 129.52 microseconds, with 0.6% and 0.3% higher medians and intervals spanning zero. Compared with direct Rust in the same adapter, hidden mapping took 47.1% and 48.1% longer. K differed from the Rust status interface by +0.8% and +0.3%, and from out-of-line scalar-return Rust by −0.9% and +0.1%. The scalar-return control does help elsewhere. K took 5.8–7.5% longer than that control on sparse, dense, preserved-space and mixed mapping across both layouts. These are different implementations of the same transitions, so these gaps cannot identify the cost of one instruction or a universal cost per call.

[observed] Both allocator passes matched the previous K pipeline and the corresponding packed Rust controls on allocation counts and peak requested bytes. All final live byte deltas were zero. Job peaks in table order were 9,522 / 276,518 / 473,535 / 487,768 / 502,596 / 242,941 bytes with K and 9,434 / 283,518 / 479,543 / 496,848 / 511,164 / 242,861 bytes in shipping Rust. The mapping wrapper's future measured 784 bytes, equal to prior K, versus 768 before review and 800 in shipping. The line wrapper measured 1,640 bytes, unchanged from prior K and 88 bytes larger than shipping. The K object's text grew from 3,528 to 3,960 bytes. These measurements do not include total process memory.

[inferred] **Retain the revised example and keep Rust in production.** The checks make the ordered choices and position lifetimes easier to review. They do not justify shipping the additional cost. In the integrated optimization pass test processing a bounded span of cells per crossing and an equivalent Rust implementation. Stop before unpaid cells. Keep offset widths, releases, shaper calls and cancellation order observable. A scalar return alone appears insufficient. For the next experimental section follow language runs and dictionary segmentation, including the work charged on both sides of the shaper call.

## Language runs

[observed] At Exact3 `c412b1a3`, `breaks_in_flow` skips dictionary work for all-ASCII paragraphs. Otherwise it charges each language run, each cell and every returned boundary. The shaper gets the entire run if any cell has raw line-break class SA. Adjacent styles can share a language. Two records may contribute the same join byte. A provider can decline a query or return an empty answer with metadata.

[observed] The [K scanner](../examples/line_break/kernel.lsrk.in) borrows up to 256 complete scalars in one style directly from the UTF-8 paragraph. The [Rust adapter](../examples/line_break/dictionary.rs.in) charges the first cell separately and limits the rest to the charges before the next suspension. A call may end at a style change, a budget boundary or the end of the paragraph. K compares full language IDs, carries one bit of dictionary state and decides whether to continue, skip or ask. Rust retains the offsets, makes the callback after the loan ends and rebases the returned boundaries. A separate synchronous `css_breaks` helper still queries from Rust. Neither the dictionary implementation nor the scheduler moved to K.

[observed] The [generator](../examples/line_break/prepare.rs) groups the 757 Unicode 18 SA scalars by all but their last UTF-8 byte. It checks that each uses three or four bytes. K recognizes four ranges of prefixes and uses the last six bits to select one bit in a mask. The 21 occupied pages and 33 empty pages take 432 bytes. A three-byte prefix starts with a lead byte and cannot start inside a four-byte character. The retained version scans only possible lead bytes. Generation rejects an SA scalar outside those four lead bytes or with a different width. This depends on valid UTF-8 and matching cell offsets in `Flow`.

### Review of the language pass

[observed] [Astra](reviews/0038-runs.astra.md), [Fable](reviews/0038-runs.fable.md) and [Neon](reviews/0038-runs.neon.md) all recommended revising the experiment, retaining shipping Rust and deferring language proposals. Astra and Fable identified an invalid negative control in my draft. Comparing only the low eight language bits survived three tests. My fourth test failed on both correct and incorrect builds because ID 8 deliberately returned an empty record. I reproduced that failure, separated the provider behaviors, then verified a clean pass. The faulty build now merges IDs 0 and 256 at bit 8 and produces one request instead of two.

[observed] The [revised tests](../examples/line_break/dictionary_tests.rs.in) toggle every ID bit against both zero and the maximum. They classify all 1,112,064 Unicode scalars in isolation and between ASCII bytes, test 1,024-byte loans with the only SA scalar last or absent, and compare text with cells after whitespace collapse and paint projection. The original Rust loop agrees across 1,024 schedules and 4,635 cancellations including before the first poll. Tests observe call arguments and poll numbers, records, offsets and residual charges. This loop owns no arena entries, so the empty queue check says little about release handling.

[observed] All six dictionary tests passed in debug and release. For the intermediate table, release runs with ordinary K, forced checks, unoptimized forced C and the matched Rust implementation each passed 109 tests with seven default ignores. The pinned 19,346-case Unicode line suite ran separately. The `no_std` build passed. The intermediate table version emitted zero and nine checks respectively, with identical optimized objects and distinct unoptimized objects. The retained lead-byte version passed 109 tests in both modes. Its ordinary and forced builds emitted zero and 17 checks and produced distinct objects.

[observed] Lean approved 50/50 sites in the table version and 58/58 with the lead-byte filter and proved all eight listed postconditions, including the bound on the dictionary action. The CLI's 21/23 count uses its first verification pass. With `--tier1-only` the `decide` and `resolve` length postconditions remain open. Lean proves both. The new export passed `no_alloc` and `no_trap`. Three stronger claims about finishing at EOF, continuing within one language and retaining a match returned `Unsupported`. Truncating language IDs, forgetting a match and changing a four-byte prefix each retained all 50 approvals on the table version and all 58 on the retained version. Tests caught all three plus a cell index used as a byte base and a missing boundary charge.

[inferred] The direct slice loan and the single K loop work well. The first draft generated 21 comparisons and exposed five positional arguments at the scheduling site. The revised adapter confines that call to a typed decoder. It uses an optional next language, separate continuation and finish actions and debug checks on state and text. In K, naming the scaled byte offset and checking it against the table length let Lean establish the load bound. Masking the page number alone left a residual check. The existing diagnostic led to the repair. No new language feature was necessary.

### Dictionary costs

[observed] `Laser-Language-Runs.71gkVr` compares eight synthetic paragraphs on Apple M5 Ultra. Latin is ASCII and never enters K during the scan. CJK has no SA. Thai needs a dictionary from the first cell. Late ends with a supplementary SA character. Same switches style 255 times in one language. Mixed combines several scripts and a provider refusal. Churn changes language every cell. Accents changes styles often without needing a dictionary.

[observed] `scan` includes the scheduled language loop on a collapsed paragraph, the shaper call and record construction. The deterministic provider returns every fifth scalar start plus the end or declines language 7. Older controls copy the original loop body for the isolated measurement. `lines` runs the integrated line pass with precomputed cluster starts. Both start at work counter 139. `job` clones items, prepares the paragraph in unit-budget polls and drains releases. The job includes shaping. Layout and detailed dumps run outside timing. Both link layouts compare the results at five initial work counts and at the job boundary. These numbers use shipping Rust graphemes and a simulated dictionary.

[observed] Each layout has 36 randomized rounds in six process groups. Each block averages paired percentage differences from two successive rounds with opposite execution order. The table shows the median of 18 blocks and the fifth and fourteenth order statistics. Under independence those form a pointwise 96.9% interval. Processes are shared within groups and the machine can be busy. The packet gives the range across the six group medians and the repeat process as additional noise checks. Small or layout-sensitive differences remain unresolved. Negative values mean less elapsed time with K.

[observed] The comparisons include original shipping Rust, the prior K pipeline with the original language loop, Rust implementing only the new pass with earlier passes still in K, and all eight K exports implemented directly in Rust using the same representation. The direct Rust scanner uses a native enum and an optional language. Only tests translate its answer back into the numeric protocol. The all-Rust comparison measures how much room remains after giving Rust the same algorithm.

| Workload | Shipping | Shipping relinked | Prior K | Prior K relinked | Matched Rust | Matched Rust relinked |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| latin scan | +12.1 [-0.1, +22.9] | +19.0 [+12.8, +29.9] | +12.9 [+5.8, +16.8] | +22.0 [+11.6, +30.6] | -7.1 [-13.1, +2.9] | -1.3 [-4.7, +4.0] |
| cjk scan | -81.4 [-83.4, -79.7] | -80.8 [-82.1, -79.8] | -82.0 [-83.7, -79.6] | -81.2 [-82.5, -79.5] | -18.4 [-29.9, -12.2] | -12.7 [-23.6, -1.5] |
| thai scan | -70.2 [-73.3, -65.7] | -69.1 [-70.1, -66.4] | -69.6 [-71.4, -66.3] | -69.3 [-71.3, -66.6] | -0.7 [-6.5, +3.7] | -1.0 [-2.4, +1.6] |
| late scan | -46.6 [-49.8, -43.7] | -44.3 [-47.6, -43.0] | -44.6 [-49.1, -37.9] | -43.7 [-47.8, -41.6] | +2.8 [-5.1, +6.1] | -5.3 [-8.5, +1.1] |
| same scan | -49.2 [-54.1, -45.4] | -46.8 [-52.8, -44.2] | -49.3 [-54.4, -45.8] | -48.9 [-53.3, -45.0] | +7.3 [+5.9, +11.2] | +4.9 [+3.2, +7.1] |
| mixed scan | -40.8 [-48.9, -35.5] | -40.6 [-46.0, -37.7] | -47.4 [-50.3, -42.9] | -43.3 [-46.3, -39.5] | +2.5 [-1.5, +5.0] | +3.9 [+0.8, +6.7] |
| churn scan | +7.2 [+0.7, +15.6] | +3.6 [-1.1, +13.6] | +23.1 [+13.5, +36.1] | +24.1 [+19.9, +27.4] | +7.4 [+1.4, +15.9] | +3.5 [+2.1, +7.0] |
| accents scan | -38.8 [-45.9, -36.5] | -38.1 [-43.7, -35.0] | -38.9 [-49.2, -30.4] | -35.8 [-44.2, -33.1] | -6.7 [-10.7, +9.3] | -0.8 [-5.0, +4.3] |
| latin lines | -12.4 [-17.1, -5.1] | -15.2 [-17.8, -10.2] | -0.5 [-7.3, +4.8] | +2.0 [-1.1, +6.0] | +2.3 [-3.1, +11.9] | +4.9 [+1.4, +7.5] |
| cjk lines | -27.0 [-31.0, -20.1] | -25.3 [-28.6, -19.2] | -11.0 [-20.6, -3.2] | -10.6 [-14.5, -6.2] | +8.1 [+0.5, +18.8] | +2.0 [-3.4, +10.7] |
| thai lines | -18.6 [-24.9, -10.9] | -21.7 [-24.8, -16.3] | -13.9 [-18.7, -6.7] | -11.0 [-16.1, -4.9] | +6.5 [-3.0, +15.6] | +6.4 [-1.9, +10.8] |
| late lines | -13.8 [-19.5, -11.2] | -16.2 [-18.6, -8.6] | -0.6 [-7.3, +5.8] | -5.8 [-15.9, -1.7] | +7.7 [+5.1, +16.7] | +5.7 [+4.0, +11.6] |
| same lines | -24.2 [-26.9, -15.9] | -22.9 [-27.7, -20.7] | -12.4 [-17.2, +1.8] | -8.9 [-11.9, -2.9] | +3.9 [-5.1, +12.1] | +4.4 [+1.6, +8.5] |
| mixed lines | -18.7 [-22.7, -13.2] | -18.5 [-23.5, -12.9] | -9.5 [-15.4, +1.5] | -9.8 [-17.9, -4.6] | -0.3 [-5.9, +8.4] | +0.6 [-2.6, +2.6] |
| churn lines | -11.9 [-19.9, -7.9] | -11.5 [-14.7, -9.6] | -0.2 [-10.3, +4.0] | -1.2 [-7.0, +1.1] | +4.6 [-2.7, +19.0] | +3.6 [+1.7, +10.9] |
| accents lines | -22.0 [-25.2, -18.0] | -25.0 [-27.2, -20.4] | -7.5 [-12.7, +3.4] | -5.1 [-11.1, -2.6] | +2.3 [-0.8, +7.9] | +3.8 [+0.4, +12.6] |
| latin job | -4.4 [-7.8, +1.6] | -5.6 [-9.3, -0.8] | +1.9 [-2.7, +10.3] | +2.1 [-3.7, +12.2] | +3.4 [-0.0, +7.2] | +0.1 [-3.5, +2.9] |
| cjk job | -3.5 [-8.6, +9.0] | -6.8 [-9.9, -3.6] | -2.0 [-10.6, +2.5] | -2.7 [-8.7, -0.1] | -4.0 [-11.6, +6.3] | +0.5 [-6.0, +2.2] |
| thai job | -2.0 [-7.8, +3.6] | -5.6 [-9.8, +0.6] | +1.8 [-11.9, +11.8] | -2.7 [-6.3, +4.9] | +1.5 [-7.3, +10.5] | +1.9 [-1.6, +5.0] |
| late job | -1.8 [-10.6, +10.8] | -6.1 [-8.7, +2.1] | -0.7 [-4.2, +11.5] | -5.3 [-9.5, +0.0] | +1.7 [-6.5, +14.9] | -0.6 [-3.5, +2.5] |
| same job | -7.2 [-12.1, +6.0] | -6.2 [-9.5, +5.0] | +0.9 [-3.8, +4.6] | -2.9 [-5.0, +4.0] | +2.7 [-10.3, +14.5] | +3.3 [-2.6, +6.4] |
| mixed job | -5.8 [-14.8, +1.8] | +2.3 [-2.2, +8.7] | -3.6 [-19.0, -0.8] | +3.1 [-2.7, +13.3] | -2.8 [-8.0, +5.2] | +1.6 [-3.5, +12.5] |
| churn job | -4.6 [-9.1, +4.6] | -3.8 [-5.2, -0.9] | +2.2 [-10.5, +10.5] | -2.1 [-6.3, +8.9] | -0.5 [-12.6, +6.4] | +2.9 [-0.8, +4.4] |
| accents job | -7.4 [-15.2, -0.4] | -8.9 [-12.1, -6.6] | +0.3 [-10.4, +5.1] | -3.8 [-8.2, +5.7] | -1.5 [-9.6, +5.6] | +1.7 [-1.9, +5.5] |

[observed] The first K version used 21 separate mask comparisons. Replacing these with a table and updating the prefix on every byte increased CJK scan time by 18.1% and 17.2%. Skipping bytes other than `e0`, `e1`, `ea` and `f0` cut that time by 54.2% and 53.1% against the table alone. It also cut Late scan time by 15.7% and 17.9%. The effect on Churn was unresolved at +2.1% and 0.0%. Both matched Rust controls use this same filter.

[observed] The retained CJK scan took 81.4% and 80.8% less time than shipping, and 22.2% and 9.4% less than switching just this pass to equivalent Rust. The Thai scan took 70.2% and 69.1% less than shipping. Churn took 7.2% and 3.6% longer than shipping and 23.1% and 24.1% longer than the earlier K pipeline. The Latin scan changed by +12.1% and +19.0% at about 0.02 microseconds with zero K calls. Wrapper and layout effects remain possible.

[observed] Median line time fell by 11.5–27.0% against shipping across both layouts. This includes all earlier ports. Against matched all-Rust code the same medians ranged from 0.3% lower to 8.1% higher, with K behind on 15 of 16 comparisons. Job medians ranged from 8.9% lower to 2.3% higher than shipping. Several intervals span zero and the repeat and group measurements vary substantially. This study does not establish application performance or parity.

[observed] Two follow-ups isolate design choices on the intermediate table. Adding only the table-based K scanner to shipping cut Thai line time by 10.5% and 12.2% and job time by 4.1% and 5.1%. Churn line time changed by +0.5% and +0.1%, both unresolved. The second trial moved run decisions to Rust and asked K only whether a slice contained an SA scalar. Combining adjacent same-language styles and skipping redundant queries after a match reduced calls per job from 256 to 1 on Same, 264 to 9 on Accents and 10 to 1 on Thai. Churn still made 1,024 calls. Leaving the decision in K took 11.4% and 11.0% longer on the Same scan. Differences on Mixed (+1.8%, −1.1%) and Churn (+3.2%, +2.8%) were unresolved. The simpler predicate has yet to be compared using the retained filter.

[observed] Successful allocator call counts matched and final live byte differences were zero. Peak extra requested job bytes in table order were 181,732 / 445,164 / 328,332 / 384,380 / 316,610 / 275,054 / 434,233 / 192,148 for K and 184,876 / 460,948 / 328,276 / 393,020 / 321,058 / 279,878 / 442,369 / 194,148 for shipping. All eight K jobs used 32 fewer peak bytes than prior K. The scan future grew from 288 bytes in both baselines to 296. The line future measured 1,584 bytes against 1,616 in prior K and 1,528 in shipping. The K object’s `__TEXT` grew from 3,960 to 4,792 bytes, or 4,908 with forced checks. Stack use and process memory remain unmeasured.

[inferred] **Keep the filtered scanner in the example and keep Rust in production.** K retains the full run decision so we can test ownership of the subsystem. Retest larger same-language windows and the simpler predicate with the filter during integrated optimization, alongside earlier per-cell calls. Preserve work charges, language transitions and observable callback order. The next experimental section should cover projected dictionary offsets, terminal break repair and the separate `css_breaks` entry point.

## Returning to paragraph bytes

[observed] At Exact3 `c412b1a3`, `for_flow` breaks the text that remains after omitting paint positions. It then maps segmentation offsets back to the original paragraph. `Flow::index` rounds a byte inside a scalar forward. An offset past the final start maps to the paragraph end, including hidden trailing positions. If no break survives, `for_flow` emits the incoming edit state at the end. If a break survives short of the end, the added break uses its lookahead state twice. A final break already at the end keeps its kind and both states.

[observed] The [K output functions](../examples/line_break/kernel.lsrk.in) implement lower bound, dense lookup, gathering and the terminal action. The [adapter](../examples/line_break/output.rs.in) reuses the projection allocation for pairs of visible and original cell starts. `Cell::new` already checks that both starts fit 32 bits. The terminal byte is separate. With a nonempty dense index, the flow already specifies the cell at every byte. The adapter borrows this index directly. Rust keeps the fallback for a table larger than the ABI’s slice count.

[observed] Rust pays for each record and boundary. K edits up to 32 paid offsets synchronously. A 256-byte local array converts native-width offsets to `u64` without casting pointers. Only the local array is mutable during a K call. The host publishes the results before the next possible suspension. It owns all vectors, versions, callbacks and edit states. The public synchronous `css_breaks` now uses the existing K dictionary scanner. It splits oversized text on scalar boundaries, then requests the whole original string at most once.

### What changed after review

[observed] [Astra](reviews/0038-output.astra.md), [Fable](reviews/0038-output.fable.md) and [Neon](reviews/0038-output.neon.md) independently reviewed the first implementation and measurements. All three asked for revisions and stronger comparisons. All recommended keeping this experimental and deferring language changes.

[observed] The [tests](../examples/line_break/output_tests.rs.in) compare 12,397 projected offsets including every byte around the 1,024 and 1,025 visible cell threshold. They check 512 work schedules and 1,608 cancellations, including partially written records, metadata, polling and budget. These functions own no fragment releases. Separate cases distinguish the incoming, last and lookahead states. The first suite missed a deliberately broken synchronous wrapper that skipped strings of up to three bytes. Single-scalar cases now catch it. The revised tests force the Rust fallback separately for the row count and the dense index. A test lowers the ABI limit and another supplies synthetic offsets above 2³². A real 4 GiB paragraph remains untested.

[observed] The revised host asserts the scratch limit and checks each restored byte against Rust in debug builds. The revised K search halves the remaining width, rounded up, independent of which half contains the answer. For a nonempty table, the final comparison chooses the base or its successor. At most 32 reductions and one final comparison suffice. Maintaining `base + width ≤ rows.len` makes the wrapping addition and subtraction exact. The [Lean model](../examples/line_break/LowerBound.lean) proves the partition point for any sorted table with fewer than 2³² starts. It uses natural numbers. Relating it to the K operations, the input ordering, the dense path and the native instructions still requires separate reasoning.

[observed] The new tests compare 1,576,450 lookups across all lengths from 0 to 1,024 and ten more on 131,073 unindexed rows. A 16-step cap returned 1 for byte 2 on the large table. The model exhibits the same error. Making only the middle comparison inclusive survived the tests. Projected starts are strictly increasing. Keeping the equal row as the base and using the final strict comparison can still return that row. The implementation keeps both comparisons strict to support the model's weaker ordering assumption.

[observed] The retained and forced builds each passed 116 enabled tests with seven default ignores, then the 19,346-case Unicode line test separately. The retained build passed the core-only build. The generated module emitted zero checks in the ordinary build and 25 when forced. Lean approved 67/67 sites and ten postconditions. The separate first-tier counter reads 23/26 functions. The exports request `no_alloc` and `no_trap`. In particular, `result == offsets.len` proves a number. It cannot establish which bytes were written. A version that skipped every write passed the Lean build and failed the tests. The tests also caught the short search, a wrong final comparison, premature offset narrowing, a duplicate terminal action, wrong lookahead, a missing work charge and the broken public wrapper. Native behavior remains outside these proofs.

[inferred] The row representation is easy to write in K. Expressing midpoint safety and moving between `usize` and `u64` are harder than in Rust. The first search left a proof obligation for `lo + ((hi - lo) >> 1)` even with variations using division, a widened sum or an explicit guard. Halving removed that sum, but the new code still relies on a manual connection to the model. Retain these cases for checker work. There is no evidence yet for new syntax or a native-width borrowing feature.

### Paired comparisons after revision

[observed] The local evidence packet `Laser-Line-Output.hFu0Lf` preserves the initial panel input, revised sources, probes and measurements. The following results use its `revised/results` on Apple M5 Ultra and Rust 1.100.1. Eight synthetic paragraphs exercise a deterministic shaper. The provider returns every fifth start and the end, or declines language 7. Real dictionary costs can differ. The label is short, compact and indexed straddle the dense threshold, long has several thousand cells and churn changes language on each cell. Forced ends with a newline and hidden boxes. Hidden has only omitted cells. Latin has no dictionary.

[observed] Output restores prepared records and repairs the terminal break, including a common copy to reset offsets. Public calls synchronous `css_breaks`. Lines runs the scheduled line path on an already collapsed flow. Job includes preparation, shaping and draining releases with a one-unit budget. Final layout is compared outside timing. All arms matched full saved Rust dumps and timed checksums.

[observed] Each entry gives K elapsed time or paired percent change against the named reference, in ordinary and reordered links respectively. Positive is slower. Shipping is unmodified Rust. Matched is the complete Rust pipeline with the same packed representation, direct `partition_point` and no scratch for output. Prior is the previous K pipeline. The packet also measures branching Rust, the first K search, replacing just the terminal call with Rust, direct Rust output, Rust through the scratch buffer and another process running the identical K binary.

[observed] Each link used 36 rounds in shuffled order with the second order in each adjacent pair reversed. Use the median of 18 paired averages, with the fifth and fourteenth as pointwise limits. The nominal 96.9% interval assumes independent continuous samples. Three pairs share a process group. The panel flagged missing group ranges and drift in the identical-binary control. Both rounds now have the minimum and maximum of the six group medians in `groups.csv`. Before the rerun we required the whole interval to clear the greater of 3% and both absolute repeat limits in each layout to describe a direction as clear. The `noise.csv` classifications are descriptive. They cannot establish equivalence or correct for all comparisons.

| Case and path | K µs | vs shipping % | vs matched % | vs prior % |
| --- | ---: | ---: | ---: | ---: |
| label output | 0.02 / 0.02 | +60.2 / +66.0 | +56.0 / +59.2 | +66.1 / +71.6 |
| compact output | 1.59 / 1.59 | +36.6 / +38.2 | +29.7 / +30.5 | +35.7 / +36.1 |
| indexed output | 0.18 / 0.17 | -55.6 / -57.4 | +51.4 / +45.0 | -55.7 / -57.6 |
| long output | 0.62 / 0.64 | -59.2 / -57.3 | +39.5 / +45.2 | -59.2 / -57.7 |
| churn output | 4.09 / 4.03 | +49.7 / +47.5 | +38.1 / +37.4 | +50.8 / +47.5 |
| forced output | 0.14 / 0.14 | +38.3 / +37.0 | +26.1 / +24.8 | +42.0 / +38.7 |
| hidden output | 0.01 / 0.01 | +17.3 / +16.3 | +0.2 / -1.2 | +33.7 / +32.5 |
| latin output | 0.01 / 0.01 | +67.7 / +66.4 | +16.4 / +13.9 | +83.5 / +81.2 |
| label public | 0.49 / 0.47 | -1.6 / -3.4 | +6.5 / +2.1 | +0.6 / -2.4 |
| compact public | 72.80 / 73.06 | -2.4 / -3.4 | +4.1 / +3.6 | +0.1 / +0.2 |
| indexed public | 72.30 / 72.55 | -3.1 / -3.2 | +4.4 / +4.2 | +1.3 / -0.0 |
| long public | 214.32 / 213.09 | -7.8 / -7.1 | +2.9 / +3.4 | +0.7 / +0.6 |
| churn public | 30.26 / 30.36 | -3.7 / -4.1 | -4.5 / -5.5 | +0.6 / +0.4 |
| forced public | 7.05 / 7.13 | -5.7 / -5.6 | +3.4 / +3.7 | +0.2 / +0.7 |
| hidden public | 11.04 / 10.97 | -5.8 / -5.6 | +4.7 / +4.3 | -4.6 / -4.3 |
| latin public | 28.65 / 28.72 | -11.5 / -11.8 | +9.2 / +10.6 | -11.4 / -11.3 |
| label lines | 0.71 / 0.71 | +8.9 / +1.9 | +10.6 / +8.4 | +7.2 / +4.1 |
| compact lines | 81.83 / 81.17 | -8.5 / -8.4 | +4.3 / +4.8 | +0.0 / +0.2 |
| indexed lines | 75.79 / 75.65 | -7.7 / -7.4 | +3.8 / +3.6 | -1.3 / -0.3 |
| long lines | 267.83 / 267.39 | -10.3 / -9.8 | +2.6 / +2.6 | +1.3 / -0.4 |
| churn lines | 52.79 / 52.34 | -1.0 / -0.5 | +5.7 / +5.5 | +2.6 / +3.1 |
| forced lines | 9.77 / 9.78 | -6.8 / -7.2 | +5.6 / +6.8 | +0.1 / +1.7 |
| hidden lines | 0.91 / 0.90 | +41.9 / +40.4 | +35.2 / +33.5 | -0.2 / +0.2 |
| latin lines | 40.86 / 40.76 | +1.0 / +0.5 | +3.3 / +3.1 | +0.4 / +0.8 |
| label job | 3.28 / 3.29 | +2.9 / +2.1 | +2.7 / +1.0 | +1.3 / -0.3 |
| compact job | 314.13 / 313.13 | -2.0 / -1.3 | +0.5 / +1.3 | +0.5 / +0.7 |
| indexed job | 311.22 / 308.72 | -1.4 / -2.2 | +1.9 / +1.0 | +1.1 / +0.5 |
| long job | 874.83 / 872.28 | -3.3 / -3.5 | +1.4 / +0.5 | -0.5 / +0.5 |
| churn job | 201.30 / 200.74 | +1.2 / +3.1 | +1.1 / +2.9 | +1.8 / +3.0 |
| forced job | 38.95 / 38.75 | -1.9 / -3.3 | +1.5 / +1.3 | -0.3 / -0.4 |
| hidden job | 54.85 / 54.92 | +1.0 / +1.3 | +0.4 / +1.5 | +0.3 / +0.8 |
| latin job | 182.12 / 181.01 | +0.6 / -1.4 | +1.1 / +0.4 | +0.5 / -1.2 |

### What the comparisons support

[observed] Halving cut compact output time by 25.5% in each layout against the first K implementation. The six group medians ranged from −30.24% to −25.05% and from −26.05% to −23.41%. Churn improved by 20.6% and 23.0%. Compact now beat the branching Rust control by 11.0% and 10.7%, while the direct Rust partition point beat K. Switching from 1,024 visible cells to 1,025 kept 206 provider offsets and enabled the dense map. On that path K beat shipping by more than half, yet still took 45–51% longer than matched Rust. The scratch Rust comparison left K 11.0% slower on indexed in the first layout and close on long. The remaining gap varies with the workload.

[observed] Churn paid for 448 offsets across 224 records and 225 calls. Its line medians rose by 2.6% and 3.1% against prior K, below the decision threshold. Moving just the terminal decision back to Rust improved label and Latin output. On Latin, a roughly 0.01 µs operation, K took 15.0% and 13.7% longer. That change gave no clear improvement for lines or jobs. Calling the K dictionary scanner from the public entry cut Latin time by 11.4% and 11.3% versus prior K. It still took 9.2% and 10.6% longer than matched Rust.

[observed] The complete scheduled path beat shipping clearly on compact, indexed, long and forced. Matched Rust had the lower median for all 16 line comparisons. Hidden lines took 41.9% and 40.4% longer than shipping with zero offset loans. The change from prior K was −0.2% and +0.2%. Job medians against shipping ranged from −3.5% to +3.1%. No job cleared the threshold in both layouts. Even the churn job ranged from −2.47% to +3.28% across its first six groups and +1.64% to +4.76% across the other six.

[observed] Output allocated nothing. Successful allocator call counts agreed and net live bytes returned to zero. Peak extra requested job bytes in table order were 9,846 / 382,258 / 382,470 / 733,252 / 291,437 / 51,904 / 98,381 / 184,624 for K, identical to matched Rust and 56 bytes below prior K. Shipping used 9,846 / 392,098 / 392,326 / 748,616 / 296,829 / 53,152 / 98,389 / 187,840. The output future measured 208 bytes versus 176 shipping and 168 prior. The line future measured 1,528 bytes versus 1,528 shipping and 1,584 prior. The K object's `__TEXT` grew from 4,792 bytes to 5,128 on the first attempt and 5,456 after revision, or 5,692 with forced checks. These measurements exclude stack high water and RSS.

[inferred] **Keep the revised search and terminal decision in the example. Keep Rust in production.** This lets us test a line breaker whose decisions live together. The host still owns the work scheduler, shaping calls, storage and edit histories. Profile the existing hidden paint path separately. Try batching across records while preserving every suspension point, then measure the scratch copy and small calls together in the integrated path. Measure stack use before drawing a memory conclusion. Revisit native-width slices or cross-language inlining only if the local experiments isolate a persistent cost. None of this establishes replacement parity.

## Paint windows

[inferred] **Keep the window algorithm in the K example. Keep shipping Rust.** The regression on paragraphs made of hidden objects has gone away. Rust got essentially the same gain when given the algorithm. Matched Rust had the lower line median on all 11 paragraphs in both builds. Preserved spaces are the largest clear remaining line loss. No preparation job establishes a K win against shipping.

### One decision per paid window

[observed] Previously even a paragraph with no output offsets paid for a K call per cell. The [adapter](../examples/line_break/paint.rs.in) now charges one cell, potentially suspending, and up to 31 more before the next possible suspension. It builds place and empty-box masks for paid cells only. Bit zero comes first. [K](../examples/line_break/kernel.lsrk.in) selects visible cells and the first place since the last visible cell. The carry indicates that a place is still wanted. Text generates a carry, an empty box propagates it, a place consumes it. Rust visits the selected bits in order, retains the first original byte even across suspensions, and consults K about hanging only for a saved place following a visible blank. There are no callbacks or loans during mask evaluation.

[observed] The shift-based prototype was harder to prove. The retained expression uses wrapping addition with an incoming bit. XOR with 0xffffffff keeps complements visible in CheckIr. The ordinary verdict approves 67/67 sites and ten postconditions. None of those postconditions describes the event bits. [Draft 0038.001](0038.001-mask-complements.rfc.md) records the cost of spelling this with `~`, why we withdrew that compiler trial, and the independently reproduced [opaque result correction](0038.001-mask-complements.rfc.md#opaque-results).

[observed] [PaintCheck](../examples/line_break/PaintCheck.lean.in) finds the named function in the emitted module, checks the parameter slots, widths and return type, and proves successful return and every output bit for all environments and oracles. [PaintEvents](../examples/line_break/PaintEvents.lean) compares the outgoing saved byte with a scalar fold over any list of windows of at most 32 cells. The two lemmas cover the CheckIr result and modeled byte state. They leave classification, the decoder implementation, work charges, translation and machine behavior to tests. The separate full mask replay exhausted the default `decide` heartbeat allowance. Changing only the generated tactic to `decide +kernel` passed. None of these successful proofs uses a native decision axiom.

[observed] The [recipe](../examples/line_break/README.md#replay-the-event-proof) passed the 119 enabled tests and a separate run of all 19,346 Unicode line-break cases. Seven tests are ignored by default. Normal K, forced checks and matched Rust also passed the extended suite. The [tests](../examples/line_break/paint_tests.rs.in) compare 118,188 inputs with scalar K and a separate recurrence, 12,288 mixed-style partitions with Rust, and 5,346 scheduled boundary cases. Across 256 initial budgets they check 4,554 cancellations for completed prefix, phase, remaining budget, output when complete and empty release queues. Flipping the incoming bit or dropping bit 31 passed ordinary site checks but failed both the result proof and native tests. Losing a saved offset and undercharging a chunk failed host tests.

### Reviews and paired results

[observed] [Astra](reviews/0038-windows.astra.md), [Fable](reviews/0038-windows.fable.md) and [Neon](reviews/0038-windows.neon.md) independently challenged the first report. The second round ([Astra](reviews/0038-masks.astra.md), [Fable](reviews/0038-masks.fable.md), [Neon](reviews/0038-masks.neon.md)) reviewed the revised RFC, composition argument, schedule checks and additional controls. All favored keeping the port experimental. The final list proof, direct Rust ratios and separate correction followed that round.

[observed] Exact3 `c412b1a3`, Apple M5 Ultra, optimized builds, Rust 1.100.1 for Exact3. Scheduled projection and lines start at step 139. Jobs include preparation, shaping and draining releases with budget one. Layout is checked outside timing. Each cell below gives the original and reordered link layouts. Positive means K took longer. Shipping is the pinned Rust code. Matched Rust uses masks and the same ownership boundary with a direct Rust partition point. Prior K uses per-cell projection. Additional controls isolate grouped charging, replace only the mask with inline Rust and keep the shipping pipeline around a Rust mask.

[observed] Per layout we reversed the order within 18 pairs of randomized rounds. The estimate is the median of pair-mean elapsed ratios. Ranks 5 and 14 give pointwise bounds. A clear difference requires the interval to clear 3% and both absolute same-binary repeat endpoints in both layouts. These descriptive bounds do not correct for multiple comparisons. The local `Laser-Paint-Windows.zqe3Aq` packet contains the raw samples, `results/noise.csv`, six-group ranges in `results/groups.csv`, full output comparisons, costs and post-review direct ratios in `results/paired.csv`.

| Paragraph and scope | K µs | vs shipping % | vs matched % | vs prior K % |
|---|---:|---:|---:|---:|
| label project | 0.13 / 0.13 | +5.7 / +2.3 | +1.3 / +3.8 | -16.5 / -12.3 |
| compact project | 8.57 / 8.40 | +6.1 / +3.9 | -0.2 / -2.5 | -24.6 / -26.2 |
| indexed project | 9.83 / 9.60 | +2.0 / +2.6 | +0.9 / -1.2 | -24.3 / -24.1 |
| long project | 34.32 / 33.18 | +1.7 / +1.3 | +0.7 / -0.3 | -24.4 / -25.3 |
| churn project | 3.57 / 3.47 | -19.7 / -19.6 | -0.5 / -0.3 | -27.8 / -28.7 |
| forced project | 1.00 / 0.97 | +4.6 / +4.7 | -0.1 / +0.2 | -22.4 / -21.2 |
| hidden project | 0.21 / 0.20 | -61.4 / -62.8 | +2.0 / +2.1 | -72.9 / -74.2 |
| latin project | 10.41 / 10.13 | +2.7 / +2.3 | +1.3 / +1.3 | -21.8 / -24.5 |
| sparse project | 11.86 / 11.34 | +7.7 / +6.1 | +1.5 / +1.2 | -20.6 / -22.2 |
| spaces project | 5.13 / 5.03 | +6.4 / +5.6 | +4.4 / +2.7 | -24.5 / -24.8 |
| empty project | 0.33 / 0.33 | -65.1 / -65.0 | +4.2 / +6.6 | -73.6 / -73.6 |
| label lines | 0.68 / 0.65 | +5.7 / -3.3 | +3.0 / +4.3 | -3.9 / -2.8 |
| compact lines | 78.00 / 77.96 | -12.7 / -10.9 | +3.2 / +2.4 | -4.8 / -5.3 |
| indexed lines | 74.37 / 73.20 | -10.4 / -11.1 | +2.9 / +3.4 | -4.5 / -3.8 |
| long lines | 272.14 / 260.11 | -8.4 / -11.7 | +1.5 / +0.8 | -1.4 / -4.5 |
| churn lines | 52.20 / 51.57 | -2.2 / -3.5 | +5.7 / +4.8 | -2.1 / -4.0 |
| forced lines | 9.62 / 9.37 | -9.4 / -9.2 | +5.0 / +5.0 | -1.5 / -3.0 |
| hidden lines | 0.31 / 0.29 | -52.0 / -53.2 | +2.2 / +1.1 | -64.9 / -66.6 |
| latin lines | 38.05 / 37.18 | -5.8 / -6.2 | +3.2 / +1.9 | -9.3 / -8.3 |
| sparse lines | 43.56 / 43.24 | -6.7 / -6.5 | +0.9 / +1.5 | -8.1 / -6.8 |
| spaces lines | 16.10 / 15.72 | +8.9 / +8.8 | +7.7 / +5.3 | -8.3 / -10.6 |
| empty lines | 0.42 / 0.42 | -60.5 / -59.3 | +2.3 / +4.3 | -69.1 / -68.4 |
| label job | 3.27 / 3.25 | +0.6 / +1.0 | +0.1 / +3.1 | -2.6 / +0.3 |
| compact job | 315.12 / 311.88 | -3.8 / -3.4 | +1.0 / +1.8 | -1.7 / -0.7 |
| indexed job | 306.94 / 301.78 | -5.6 / -2.7 | +1.2 / +1.1 | -1.0 / -0.8 |
| long job | 884.59 / 854.82 | -4.0 / -4.7 | +0.5 / +0.5 | -1.5 / -2.1 |
| churn job | 199.51 / 195.97 | -1.9 / -1.1 | -0.9 / -0.7 | -3.0 / -1.6 |
| forced job | 39.34 / 38.26 | -3.1 / -2.2 | -1.7 / +2.6 | -1.9 / -0.5 |
| hidden job | 54.30 / 53.74 | +0.0 / +0.8 | +0.3 / +0.8 | -1.8 / -1.5 |
| latin job | 180.41 / 176.32 | -1.5 / -1.5 | +0.3 / +1.8 | -2.5 / -2.4 |
| sparse job | 133.22 / 127.13 | -0.6 / -0.9 | +2.9 / +0.8 | -0.9 / -2.1 |
| spaces job | 184.84 / 174.20 | +3.2 / +1.0 | +2.8 / -0.6 | +0.2 / -0.2 |
| empty job | 67.28 / 66.15 | -1.0 / -0.4 | +0.1 / +0.2 | +0.6 / -1.4 |

### What improved

[observed] Projection beat prior K clearly on ten workloads. The hidden line used nine mask calls instead of 270 scalar calls. It took 52.0% and 53.2% less time than shipping, with bounds [−53.4, −45.6] and [−54.0, −52.3] and group medians from −54.2 to −41.0 and −54.0 to −52.1%. Against prior K it took 64.9% and 66.6% less. Grouped charging alone left most of the regression. Matched Rust beat shipping by 53.1% and 54.0% on the same pairs. With only the new projection and charging in shipping Rust the supplemental medians improved 52.7% and 52.2%. The algorithm explains the main gain.

[observed] Preserved-space lines still cost 8.9% and 8.8% more than shipping and 7.7% and 5.3% more than matched Rust. Against matched Rust the intervals were [+5.3, +10.0] and [+3.7, +8.3], group ranges [+3.6, +17.3] and [+3.7, +7.6]. There are 192 scalar whitespace decisions in addition to 31 mask calls for 960 cells. Sparse projection lost 7.7% and 6.1% to shipping. A straight copy shortcut for entirely visible windows did not earn its complexity. Against K its sparse line medians changed by +0.3% and +1.1%, with repeat thresholds of 4.9–16.2% across the supplemental campaign. Long lines improved against the isolated Rust change despite slower median projection. That comparison also changes downstream work.

[observed] Allocation counts and peak extra requested bytes matched prior K and aligned Rust. Each run returned to its starting live byte count. The scheduled projection future fell from 384 to 352 bytes, versus 376 shipping. The lines future is 1,528 bytes. Hidden lines needed 7 allocation calls and 5,178 peak extra bytes, versus 7 and 5,186 shipping. Spaces needed 35 and 45,840 versus 35 and 48,928. The corresponding K jobs peaked at 98,381 and 240,684 bytes. Native K text grew from 5,456 to 5,500 bytes, or 5,736 with forced checks. Release objects match between the two complement spellings.

[inferred] Profile the visible restoration loop and the remaining whitespace decisions on preserved spaces next. Compare equal batching on both sides. Require paired bounds supporting at least parity against both Rust baselines per primary section and job, including memory and correctness checks, before adoption. Keep these synthetic stress cases separate from any future application trace.

## Direct tokens

[observed] The previous [adapter](../examples/line_break/adapter.rs.in) buffered and reread offsets and classes even when every character kept its class. The [K kernel](../examples/line_break/kernel.lsrk.in) now exports a bit for each class that can change or attach. Rust emits a token immediately if its bit is clear and no earlier scalar is waiting. The last such class becomes the predecessor for the next K window. A resumed charge pays for exactly one scalar, including one emitted directly. Special classes still take the existing path with the original callback order.

[observed] The pinned table has 49 classes. [TokenCheck](../examples/line_break/TokenCheck.lean.in) proves that the named CheckIr function returns exactly bits 1, 11, 13, 40, 41, 47 and 49 for any environment and oracle. [Native tests](../examples/line_break/checks.rs.in) derive the same set from 4,900 single-word resolver calls over 49 classes, 50 predecessors and two contexts. The theorem alone says nothing about which resolutions require those bits. The implementation depends on the one-based class order. There is no proof of the Rust decoder, the K to machine translation or end-to-end Unicode correctness.

## Paid gap windows

[observed] To put line breaks back into the source, Exact3 sometimes crosses a run of invisible places and empty boxes. The [adapter](../examples/line_break/paint.rs.in) supplies disjoint masks of up to 32 already charged cells. K runs the original transition on at most three representatives in order. They are a place before the first empty box, an empty box and a subsequent place, when present. Negating the empty mask in wrapping arithmetic leaves ones at later place positions because the masks are disjoint. The low four bits hold the resulting state. Higher bits select the first newly marked place. Rust keeps the original byte offset and any previous mark. With fewer than four cells before a potential suspension, it uses individual calls. No new buffer, borrow across a yield or callback is needed.

[observed] [GapWindow](../examples/line_break/GapWindow.lean) compares the state and new mark of this model with scalar steps for disjoint masks and any prefix containing the set bits. Its head lemma uses native `bv_decide` axioms. CheckIr represents the scalar call results as opaque, so this is a detached model. [Native tests](../examples/line_break/paint_tests.rs.in) compare 422,400 transitions, including all short masks through ten cells, and long inputs through bit 31. A deliberate missing charge exposed a hole in the first cancellation fixture. Normal tailoring could put the break elsewhere. We now supply the opportunity at the gap and require the old implementation to read exactly 514 omitted cells.

### Authoring and alternatives

[observed] A separate prototype packed follow-text and hanging rules into two words folded to constants by the compiler. It removed per-cell calls at the expense of another encoding of styles and states. In the initial screen the change in whole-line time on preserved spaces was under one percent. The token path instead removed all 18 resolver calls on that input with one mask query. The long gap went from 514 scalar calls to 17 window calls. On the long Thai input 122 slow resolver calls remain.

[inferred] Keep the two changes experimental. Drop the style tables. Reusing `gap_cell` avoids duplicating its policy. Repeating a class list and decoding manually packed fields in Rust are still maintenance costs. Exhaustive tests can guard a small finite interface. These two examples alone give little reason to add syntax, a compiler optimization or automatic search.

### Paired measurements

[observed] Exact3 `c412b1a3`, Apple M5 Ultra, local single-threaded release builds. The same 14 synthetic inputs informed the exploration and the comparison. `gap` is an extreme case. `spaces` uses PreWrap. `breakspaces` retains individual spaces. `unbroken` is 1,536 identical letters with a trailing place. The token measurement starts from visible text. Restoration includes cloning the vector of opportunities. Lines measure the full `for_flow` call. These scheduled scopes start at step 139. The preparation job uses a deterministic shaper, budget one and queue drain. Layout is compared separately. None measures a UI frame.

[observed] Each cell gives normal / reordered executable layout. Negative elapsed time changes favor K. Each layout uses 36 randomized rounds with reversed order within 18 pairs, restarting the processes every six rounds. We take the median of the 18 pair means of the percentage changes. Arrows mark a consistent direction only when ranks 5 and 14 lie beyond both 3% and the same-binary repeat band in both layouts. These descriptive ranges cannot establish parity. The local `Laser-Restore.B7CNoo` packet contains all paired observations, thresholds, six group medians per cell, controls with each change alone and the plugin builds.

| Workload | K µs | vs shipping % | vs prior K % | vs matched Rust % |
|---|---:|---:|---:|---:|
| sparse tokens | 2.70 / 2.51 | -30.2 / -32.1 ↓ | -60.5 / -61.1 ↓ | +3.5 / -0.5 |
| spaces tokens | 1.09 / 1.05 | -26.6 / -28.6 ↓ | -55.7 / -56.4 ↓ | +2.6 / +4.6 |
| breakspaces tokens | 1.17 / 1.14 | -25.6 / -28.1 ↓ | -56.8 / -58.1 ↓ | +4.8 / +4.1 |
| long tokens | 38.10 / 37.36 | +24.8 / +24.3 ↑ | -2.5 / -3.9 | +10.8 / +8.6 ↑ |
| churn tokens | 3.66 / 3.55 | +22.3 / +22.0 ↑ | +0.2 / +0.9 | +6.9 / +7.6 |
| gap tokens | 0.04 / 0.04 | +25.8 / +26.3 ↑ | -12.8 / -13.5 ↓ | +3.8 / +5.3 |
| gap restore | 0.24 / 0.23 | -77.3 / -76.9 ↓ | -84.5 / -84.8 ↓ | +2.1 / +3.0 |
| breakspaces restore | 8.44 / 8.25 | +0.6 / -0.5 | -3.4 / -2.5 | +6.6 / +5.1 ↑ |
| spaces restore | 2.44 / 2.36 | -16.5 / -17.4 ↓ | +1.8 / +2.7 | +9.5 / +5.0 ↑ |
| label lines | 0.65 / 0.64 | -1.9 / +4.3 | -2.4 / +1.7 | +4.2 / +4.7 |
| compact lines | 80.50 / 77.86 | -11.1 / -11.7 ↓ | -0.0 / +0.6 | +2.8 / +3.7 |
| indexed lines | 75.71 / 71.73 | -10.1 / -10.8 ↓ | +2.5 / -0.0 | +4.7 / +3.1 |
| long lines | 264.98 / 252.87 | -10.6 / -13.4 ↓ | +1.3 / +0.4 | +3.6 / +2.2 |
| churn lines | 52.37 / 49.92 | -3.1 / -2.7 | -1.0 / -0.9 | +5.0 / +5.6 |
| forced lines | 9.67 / 9.41 | -9.4 / -8.7 ↓ | -1.1 / -0.0 | +6.6 / +6.0 ↑ |
| hidden lines | 0.30 / 0.30 | -53.2 / -52.6 ↓ | -14.0 / -1.0 | +3.3 / +6.1 |
| latin lines | 35.40 / 34.60 | -12.2 / -11.6 ↓ | -8.6 / -6.7 ↓ | +2.8 / +3.1 |
| sparse lines | 41.32 / 40.01 | -12.8 / -12.4 ↓ | -7.4 / -7.5 ↓ | +2.9 / +2.3 |
| spaces lines | 14.97 / 14.47 | +2.3 / +2.1 | -7.1 / -7.3 ↓ | +4.7 / +4.9 |
| empty lines | 0.42 / 0.42 | -61.1 / -60.0 ↓ | -13.5 / +1.2 | +4.5 / +6.1 |
| gap lines | 0.89 / 0.86 | -61.1 / -61.1 ↓ | -61.0 / -58.7 ↓ | +3.0 / +6.9 |
| breakspaces lines | 23.97 / 23.11 | +0.5 / +0.9 | -7.1 / -6.1 ↓ | +3.1 / +4.7 |
| unbroken lines | 33.31 / 32.31 | -20.9 / -20.6 ↓ | -8.0 / -8.5 ↓ | -1.1 / +1.5 |
| label job | 3.42 / 3.05 | -0.9 / -0.6 | -1.6 / -3.6 | +1.0 / -3.1 |
| compact job | 322.52 / 305.91 | -2.3 / -3.8 | -0.5 / +0.5 | +0.5 / +0.0 |
| indexed job | 313.93 / 304.38 | -2.0 / -3.0 | -1.0 / +0.4 | -0.1 / +0.7 |
| long job | 912.21 / 866.01 | -5.8 / -3.4 | -1.5 / +0.4 | -1.4 / +0.4 |
| churn job | 211.84 / 192.68 | +1.0 / -0.1 | +1.6 / -1.3 | +3.1 / +0.8 |
| forced job | 39.35 / 37.91 | -2.5 / -2.2 | -1.7 / -1.6 | +1.7 / +0.4 |
| hidden job | 55.00 / 52.83 | -1.1 / -2.0 | -0.0 / -1.9 | -1.2 / -0.5 |
| latin job | 180.54 / 171.91 | -5.1 / -3.3 | -2.5 / -2.4 | +1.4 / +0.8 |
| sparse job | 129.24 / 125.13 | -5.0 / -4.0 | -3.5 / -2.6 | +1.8 / +2.8 |
| spaces job | 183.83 / 171.93 | +0.6 / +0.4 | -1.9 / -2.5 | +0.8 / +0.7 |
| empty job | 67.38 / 65.32 | -1.0 / -0.9 | -1.5 / -0.4 | -1.4 / -1.4 |
| gap job | 95.28 / 90.71 | -1.4 / -1.2 | -0.4 / -1.1 | +1.5 / -0.1 |
| breakspaces job | 202.13 / 182.89 | +1.4 / +0.7 | -0.1 / -1.2 | +0.5 / -0.6 |
| unbroken job | 105.94 / 102.50 | -8.5 / -8.4 ↓ | -3.4 / -3.4 | +0.9 / +0.2 |

[observed] The long gap cut line time by 61% against shipping in both layouts. The bands were −62.2 to −60.3% and −62.4 to −60.7%. Matched Rust cut 63% and 64% versus shipping. Gap preparation saved only 1.4% and 1.2% at the median, unresolved. On preserved spaces, the changes cut line time versus prior K by 7.1% and 7.3% (bands −9.0 to −4.8% and −8.1 to −4.2%). The same Rust changes cut 6.6% and 7.8% versus the prior Rust control. K still took 2.3% and 2.1% more time than shipping here. The only clear preparation improvement against shipping was on the unbroken run. No preparation comparison cleared the screen against matched Rust.

[observed] The matched control replaces the K computations with optimized Rust inside the adapter. This measures the combined cost of code generation and the language boundary. With the Rust linker plugin and K bitcode, the median gap-line difference versus the corresponding Rust control went from +3.0 / +6.9% to −1.1 / −1.7%. The preserved-space difference went from +4.7 / +4.9% to +3.3 / +1.5%. Cross-build comparisons also change the linker and surrounding code. They cannot attribute the difference solely to calls.

[observed] There were no extra allocations. The suspended line future grew from 1,528 to 1,536 bytes. Peak extra requested heap bytes for the line call were unchanged versus prior K. Preparation peak rose eight bytes on every input. Matched Rust had identical measured memory costs. All measured runs returned to the starting live byte count. Native K object text grew from 5,500 to 5,716 bytes. The ordinary build approved 70/70 sites and ten existing postconditions. The forced build retained 25 runtime checks.

[observed] All 122 enabled Exact3 text tests passed with ordinary K, forced checks and matched Rust. Seven tests are ignored by default. The separate Unicode run passed 19,346 cases. Both link orders matched the shipping dumps on every input. Debug and release tests covered the new transitions. The long-gap fixture now checks 1,296 cancellations across all 256 initial budgets. Losing one charge per window fails this test. Dropping the combining-mark exception or miscomputing the mask of later places passed the standard site checks but failed native comparisons. Reusing a single prepayment also failed the token schedule test.

### Review and decision

[observed] [Astra](reviews/0038-restore.astra.md), [Neon](reviews/0038-restore.neon.md) and [Fable](reviews/0038-restore.fable.md) independently reviewed the same code, selected results and proof boundaries. All supported continuing the experiment and leaving shipping Rust in place. The panel correctly distinguished the gains from changing algorithms from the cost of calling across languages. The matched Rust program is a close translation of the K design. Before replacement, include an independently optimized Rust implementation, representative held-out paragraphs and a prespecified parity criterion for each primary comparison.

[observed] Following Astra's request, the [token tests](../examples/line_break/checks.rs.in) now check all 256 starting budgets for four predecessors and six exceptional classes representable by Rust characters. The 6,144 schedules compare completed output, callback order, cancellation behavior, remaining charges and empty release queues. The raw mask test also covers the surrogate class. Preparation checks the one-based mapping, and a compile-time assertion in the tests checks capacity. The gap tests now reject any returned mark outside the place mask. Tests cover the assumption that omitted cells are places or empty boxes. These additions affect tests only.

[observed] Fable asked about 26/29 functions. The Tier-1 report leaves a length postcondition in each of `decide`, `resolve` and `restore_offsets`. Lean discharges all three. Neither new export has a semantic `ensures` clause. The debug tests ran separately. The charge expression inside `assert!` runs in release too, as the undercharge control demonstrates. A future cleanup should keep charging visibly separate from its assertion.

[observed] The panel excerpt omitted some comparisons. All six operations were timed with the plugin. The packet's `results/complete.md` gives all 84 rows. The gap paragraph contains very little visible text. Its isolated token pass still took 25.8 / 26.3% longer than shipping. On long text the plugin K token pass took 5.8 / 7.7% more time than plugin matched Rust. For gap restoration the corresponding differences were −2.8 / −0.9%. The eight-byte increase in job peak was against prior K. Against shipping, the difference ranged from −15,356 to +8 bytes.

[inferred] **Keep the two optimizations in the example. Keep Rust in production.** Prioritize the slow token path. Measure how much of the cost comes from handling Thai classes versus repeated crossings before changing the interface. Keep the current ABI, toolchain defaults and language. The linker experiment supports further measurement. It gives insufficient evidence for changing the default. A pure K function can still have a fallible host boundary. Removing error handling or claiming a verified result from an opaque call would need separate evidence. No new language RFC from this pass.

## Classifying the input

[observed] The previous study left a concrete question. Was mixed text slow because the scheduler crossed into K too often, or because the host looked up a Unicode line class and sometimes a second property for each character? On the long synthetic paragraph, increasing the old buffer from 32 to 128 changed the first token median ratio by just 0.3%. Keeping 32 and changing only the Rust lookup made prior K take 107% longer than that variant. On Thai the corresponding differences were 3% and 144%. These figures come from exploratory screening, with the original as numerator.

[observed] The [generator](../examples/line_break/properties.rs) now deduplicates 4,352 Unicode pages into 166 distinct 256-byte blocks. The directory and blocks cost 46,848 bytes, in addition to the existing 15,104 property bytes. A mark flag matters only for SA. CSS reads the same raw classes. The first prototype put the whole table in a K literal. That left a second lookup in CSS, expanded the generated source and made ordinary ASCII expensive. It stays in the screening record.

[observed] The [K scanner](../examples/line_break/kernel.lsrk.in) borrows the table and a byte window. It decodes UTF-8, classifies and emits actions for up to 64 scalars in the [adapter](../examples/line_break/adapter.rs.in). An ordinary ASCII prefix bypasses it. The scanner has 4n bytes for n outputs unless the input ends sooner. It ignores any partial scalar beyond the requested prefix. A malformed prefix can leave partial writes. The caller discards all of them on zero and requires progress on nonempty, valid input. Rust owns the output and constructs the actual tokens. A zero class updates the previous token even across windows. A callback cannot observe K scratch or suspend with a loan.

[observed] CJ has two resolutions, ordinary ID and strict NS. Both allow the next combining mark to attach. Attachment changes only the joiner flag, so further marks attach the same way. The next new base replaces either prior class. This permits scanning ahead with ID and selecting the actual class in Rust. The caller settles charges through each callback before invoking it and settles the remaining suffix afterward. The first charge can suspend. Subsequent work fits in the remaining allowance. The synchronous path has no charge limit. In a separate counted run the long token probe made 62 scanner calls, down from 123 resolver calls. Thai went from 38 to 19. Each version also asks for the exception mask once.

[observed] K was concise for decoding and the existing resolver was reusable. The hard parts were the packing contract, repeating the strict decoder already used in grapheme work, and explaining the cursor bound. Early variants with a guard on the remaining length left the subsequent addition unproved. The retained version makes the 256-byte input ceiling and four-byte scalar limit explicit. Ordinary Lean verification accepts 89 of 89 sites and 11 postconditions. The new postcondition bounds the result by output capacity. The forced build emits 39 checks, the ordinary build zero. The verifier reports 30 of 33 functions verified. The [Lean replay](../examples/line_break/TokenCheck.lean.in) separately checks both CJ results in the emitted helper for any prior class and oracle. It says nothing about the caller passing the right bit, the table, decoding, the stores, or generated machine code.

[observed] The new [tests](../examples/line_break/checks.rs.in) exercise all 1,112,064 scalars at the raw boundary and both strict settings at token level. [CSS](../examples/line_break/tailor_tests.rs.in) independently checks every raw class. Other checks cover truncated prefixes, invalid tables, callback offsets and unwind accounting, 1,216 callback and suspension comparisons, 6,144 schedules and 3,151 token cancellations. Before the panel revision, all 126 regular tests passed in the experimental release and forced builds, with seven ordinarily ignored. The separate full Unicode run passed 19,346 line-break cases. Two wrong K builds still passed safety verification. One dropped the strict alternative at the call site and one discarded the SA flag. Native tests rejected both, a one-byte callback offset error and a missed work charge.

### Repeating the comparison after the panel

[observed] On Exact3 `c412b1a3` and one M5 Ultra, the revised experiment beat shipping line breaking on 15 of 17 synthetic paragraphs. The two preserved-space rows remain open. Full preparation with budget one improved clearly on six, including long mixed text, Thai and kana. These jobs include a deterministic shaper and queue drain, and exclude subsequent layout. With the older K resolver and the new table in both places, **every line and preparation comparison remains unresolved**. The evidence supports the class table. It does not establish a general speed advantage for the K scanner.

[observed] The first campaign and final rerun each cover 17 inputs and five operations. The token probe uses strict off, visible breaks include grapheme analysis, public CSS uses one style on flow text, and scheduled lines start with the initial clusters available. The same inputs appeared in screening. The local `Laser-Classes.uiZgey` packet records every row, including the weaker results, in `results/confirmed/complete.md`. Exact dumps match across both link orders, at five starting charges where applicable.

[observed] Each entry below shows ordinary / reordered linking. After the K time in µs, entries give K's percentage change in elapsed time against each control, lower is better. For each layout we randomized 36 rounds in reversed adjacent pairs. We took the median of 18 pair means of percentage changes. Arrows require ranks 5 and 14 to clear both 3% and the absolute same-binary repeat endpoints in both layouts in the same direction. These are descriptive screens on reused data. There is no adjustment for multiple comparisons. `results/confirmed/noise.csv` includes the bands and floors, and `paired.csv` in that directory includes six-group ranges. A blank direction does not establish parity.

[observed] “Both lookups” keeps prior K and changes the token and CSS tables. Checked Rust implements the same byte scanner in optimized Rust. Iterator Rust uses `char_indices` and the original push logic with the new tables. “Iterator + ASCII” gives it the same batched ASCII prefix, retaining direct materialization in Rust. “Shipping + table” changes only the class and mark lookups on the shipping graph. “Before shortcut” is the panel candidate. The Rust scanner controls use the corresponding Rust implementations of the earlier ports. The controls other than the final candidate do not receive the new isolated-character shortcut. Rust uses LLVM 23 and ordinary K goes through Clang 22. A separate linker-plugin study of the first candidate changed compiler and linker behavior together.

| Workload | K µs | shipping % | prior K % | both lookups % | checked Rust % | iterator Rust % | iterator + ASCII % | shipping + table % | before shortcut % |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| long tokens | 17.28 / 17.61 | -41.7 / -42.2 ↓ | -55.5 / -53.4 ↓ | -7.2 / -6.5 ↓ | +8.3 / +6.4 ↑ | +50.6 / +52.8 ↑ | +44.8 / +43.9 ↑ | +76.2 / +72.4 ↑ | -1.2 / +0.3 |
| latin tokens | 1.81 / 1.82 | -46.4 / -45.1 ↓ | -19.4 / -17.0 ↓ | -26.9 / -25.0 ↓ | -3.2 / +1.4 | -44.6 / -43.2 ↓ | -8.4 / -6.9 | -42.5 / -41.1 ↓ | +1.7 / +1.4 |
| sparse tokens | 2.07 / 2.09 | -44.1 / -43.5 ↓ | -18.2 / -17.7 ↓ | -28.4 / -26.5 ↓ | +0.1 / +1.6 | -45.0 / -43.5 ↓ | -9.2 / -8.3 ↓ | -43.0 / -41.8 ↓ | +1.9 / -0.2 |
| spaces tokens | 0.84 / 0.84 | -41.4 / -42.4 ↓ | -19.6 / -17.2 ↓ | -24.9 / -26.7 ↓ | +0.4 / +1.5 | -41.1 / -41.3 ↓ | -7.9 / -8.7 | -37.9 / -38.7 ↓ | +0.3 / +0.2 |
| thai tokens | 5.71 / 5.64 | -47.9 / -49.0 ↓ | -55.9 / -55.6 ↓ | +6.5 / +4.0 ↑ | +13.2 / +12.1 ↑ | +61.4 / +61.2 ↑ | +42.1 / +41.2 ↑ | +75.2 / +75.2 ↑ | -1.7 / -0.5 |
| kana tokens | 4.98 / 4.99 | +4.6 / +7.5 ↑ | -30.3 / -26.4 ↓ | -2.8 / +0.0 | +7.4 / +8.2 ↑ | +64.6 / +67.3 ↑ | +44.4 / +43.7 ↑ | +69.9 / +68.8 ↑ | -0.9 / +0.3 |
| marks tokens | 4.64 / 4.58 | -14.2 / -14.4 ↓ | -36.5 / -33.8 ↓ | +4.7 / +4.3 | +9.7 / +9.8 ↑ | +53.2 / +52.9 ↑ | +38.2 / +39.6 ↑ | +62.0 / +69.0 ↑ | -1.9 / -0.9 |
| long public | 156.12 / 156.40 | -31.8 / -31.6 ↓ | -26.7 / -25.9 ↓ | -0.3 / -0.6 | +0.6 / +1.7 | +6.2 / +6.8 ↑ | +5.3 / +4.6 ↑ | -5.0 / -5.0 ↓ | -1.0 / +0.1 |
| latin public | 22.54 / 22.50 | -28.9 / -29.2 ↓ | -5.0 / -7.1 ↓ | -2.4 / -1.8 | -8.3 / -9.8 ↓ | -1.9 / -4.8 | -4.5 / -5.8 | -16.4 / -18.3 ↓ | -12.5 / -11.9 ↓ |
| sparse public | 21.96 / 22.02 | -37.9 / -37.5 ↓ | -1.7 / -1.1 | -2.3 / -3.6 | -12.6 / -11.8 ↓ | -4.7 / -4.4 | -8.4 / -8.1 ↓ | -24.3 / -23.5 ↓ | -14.2 / -13.3 ↓ |
| spaces public | 22.62 / 22.89 | -12.3 / -11.6 ↓ | -4.8 / -4.0 ↓ | +8.3 / +8.4 ↑ | +4.1 / +2.9 | +9.7 / +10.5 ↑ | +7.2 / +7.5 ↑ | +11.3 / +14.5 ↑ | -3.2 / -1.7 |
| thai public | 41.02 / 41.13 | -29.6 / -28.9 ↓ | -24.8 / -24.5 ↓ | +0.2 / +0.1 | +1.7 / +1.9 | +6.0 / +6.5 ↑ | +4.0 / +4.6 | -4.6 / -5.4 ↓ | -2.1 / -0.1 |
| kana public | 29.38 / 29.12 | -43.6 / -44.7 ↓ | -24.1 / -23.9 ↓ | +0.5 / -1.3 | +2.5 / -0.5 | +8.0 / +7.6 ↑ | +4.3 / +3.2 | -15.4 / -16.2 ↓ | -0.2 / -2.4 |
| marks public | 23.89 / 24.24 | -7.7 / -7.5 ↓ | -15.0 / -14.0 ↓ | +0.8 / +0.4 | +2.9 / +3.0 | +9.3 / +10.4 ↑ | +5.9 / +5.7 ↑ | +8.2 / +9.0 ↑ | -1.2 / -0.4 |
| long lines | 204.12 / 202.96 | -30.4 / -29.7 ↓ | -20.3 / -21.6 ↓ | +0.4 / +0.5 | +4.2 / +2.5 | +3.5 / +4.5 | +2.8 / +4.6 | -9.5 / -9.0 ↓ | -0.4 / +0.8 |
| latin lines | 33.69 / 34.09 | -14.9 / -14.1 ↓ | -2.8 / -0.5 | -2.8 / -0.8 | +3.0 / +4.3 | -6.4 / -4.9 | +0.3 / +2.6 | -17.6 / -13.6 ↓ | -0.8 / +1.6 |
| sparse lines | 39.03 / 38.95 | -15.0 / -15.3 ↓ | -2.7 / -2.4 | -1.8 / -2.2 | +2.1 / +2.7 | -6.8 / -6.3 ↓ | +1.6 / -0.3 | -17.2 / -16.0 ↓ | -1.5 / +0.6 |
| spaces lines | 14.07 / 14.33 | -0.0 / -1.2 | -3.0 / -1.3 | -3.2 / -3.2 | +4.4 / +5.2 | -4.8 / -2.3 | +4.3 / +3.7 | -3.5 / -1.8 | -0.4 / +0.3 |
| thai lines | 26.84 / 27.06 | -46.6 / -46.3 ↓ | -32.7 / -34.8 ↓ | +0.6 / -0.9 | +4.5 / +4.1 | +5.3 / +7.5 ↑ | +6.0 / +5.0 ↑ | -17.2 / -18.5 ↓ | +0.0 / -0.3 |
| kana lines | 22.35 / 22.57 | -51.7 / -51.7 ↓ | -28.0 / -28.0 ↓ | -1.5 / -0.2 | +3.1 / +3.5 | +1.9 / +5.0 | +4.7 / +6.2 | -28.2 / -27.6 ↓ | -0.6 / +0.6 |
| marks lines | 17.39 / 17.26 | -27.0 / -27.4 ↓ | -17.1 / -17.5 ↓ | +1.5 / +1.1 | +5.8 / +4.2 | +7.7 / +6.7 ↑ | +10.6 / +8.9 ↑ | -5.5 / -7.3 ↓ | -0.0 / -0.5 |
| long job | 816.92 / 813.92 | -8.6 / -9.0 ↓ | -5.4 / -6.9 ↓ | +0.0 / -0.2 | -0.8 / +0.7 | +0.0 / +0.3 | +2.0 / +0.9 | -0.9 / -2.0 | +0.1 / -0.0 |
| latin job | 175.72 / 175.30 | -2.3 / -3.8 | +0.3 / -1.3 | -1.8 / -2.1 | +1.1 / +1.3 | -2.7 / -4.4 | +0.2 / -0.6 | -3.7 / -4.0 | +0.3 / +0.3 |
| sparse job | 122.96 / 125.66 | -5.0 / -5.4 | -1.0 / -2.0 | -1.2 / -1.4 | -0.2 / +1.4 | -1.9 / -3.4 | +0.3 / +0.6 | -7.2 / -5.5 ↓ | -0.5 / +0.0 |
| spaces job | 175.90 / 173.29 | -1.1 / -0.7 | -0.5 / +0.3 | -0.9 / -1.8 | +2.0 / -1.0 | -0.2 / -0.5 | +3.0 / +0.9 | +1.0 / -1.5 | +0.6 / -0.6 |
| thai job | 138.17 / 138.20 | -15.0 / -14.6 ↓ | -9.0 / -8.5 ↓ | -0.2 / -1.3 | +0.4 / +0.3 | +1.8 / +0.7 | +1.4 / +1.7 | -2.7 / -3.9 | -0.0 / -0.5 |
| kana job | 142.56 / 143.52 | -15.1 / -14.1 ↓ | -5.7 / -5.8 ↓ | +0.2 / +0.8 | -0.3 / +1.6 | +0.7 / +0.2 | +1.1 / +1.9 | -5.8 / -4.6 | -0.3 / +0.2 |
| marks job | 136.36 / 136.53 | -3.6 / -3.4 | -2.8 / -3.1 | -0.1 / +0.7 | +0.3 / +1.3 | +0.6 / +2.8 | +1.5 / +0.1 | +0.1 / +1.0 | +1.1 / +0.1 |

[observed] Across the four mixed inputs, K tokenization takes 38–45% longer than Rust with the same ASCII prefix and a string iterator. Even the checked Rust scanner wins here. The end-to-end line comparison against iterator plus ASCII loses on Thai, marks and style churn. No preparation comparison clears the screen against that control. Against shipping Rust, kana tokenization regresses by 4.6 / 7.5% despite the line improvement. The early empty and hidden token rows also regress. Timed public CSS improves on all 17 against shipping, but loses five rows to the earlier K resolver with both lookups changed. The isolated-character correction reduces public sparse and Latin time by 12–14% against the panel candidate.

[observed] Allocation counts match shipping, and counts and high-water bytes match prior K across all 85 probes in both passes. Requested heap returned to baseline. The table below reports calls and peak requested bytes above baseline separately. The corresponding static data, stack and suspended storage are separate costs.

| Paragraph | Tokens | Lines | Preparation |
|---|---:|---:|---:|
| Long | 26 / 128,480 | 57 / 404,746 | 4,500 / 733,260 |
| Thai | 12 / 31,840 | 26 / 46,070 | 63 / 176,572 |
| Kana | 13 / 37,856 | 24 / 102,720 | 1,307 / 181,884 |
| Marks | 11 / 24,624 | 25 / 44,854 | 741 / 130,472 |

[observed] The non-ASCII scratch array is 512 bytes in a synchronous frame. Total stack usage is unmeasured. The K token, visible and line futures occupy 408, 1,168 and 1,536 bytes, unchanged from prior K. Shipping uses 376, 1,096 and 1,528. The preparation handle is 16 bytes, excluding owned data already counted on the heap. Native K object text grew from 5,716 to 6,448 bytes. The 46,848-byte class table is separate. The ordinary release probe executable grew from 896,576 to 979,152 bytes, which includes changes to code and layout.

### What survived review

[observed] [Astra](reviews/0038-classes.astra.md), [Neon](reviews/0038-classes.neon.md) and [Fable](reviews/0038-classes.fable.md) reviewed the same first draft, diff, uncertainty bands and selected measurements independently. All advised keeping production Rust. The initial isolated token comparison underestimated Rust's ASCII performance. The initial line comparison against a tokenizer-only table also credited the scanner with a change to CSS. The follow-up added a Rust iterator with the same ASCII prefix loop, shipping Rust with the table, and the older K resolver with both lookups changed. The reviewers did not see these supplemental results.

[observed] The public API processes the whitespace-normalized flow text with one style. The scheduled token probe uses projected text. The sparse public input includes 25 object markers in 1,600 scalars. Its projected text has no non-ASCII scalars. K made 25 scanner calls for the public input. Removing only the synchronous 64-byte ASCII limit still made 25 calls. Keeping that limit and directly writing an ordinary non-ASCII scalar followed by ASCII or end of text reduced those calls to zero. There is no code-point special case. The exception mask still routes marks, CJ and other context-dependent inputs to K. This change is synchronous only.

[observed] The revised oracle calls Exact3's original `push_token` independently of the K resolver. It compares all single scalar rows, 50 incoming states, both choices across a 64-row cut and mixed ordinary and special characters. The callback unwind tests now cover scheduled and synchronous calls, varied starting charges and ASCII prefixes. The two mutant kernels and two mutated adapters failed the revised tests. The ordinary and forced builds each pass 127 regular tests and the full line-break corpus. An additional no-std build exercises the ordinary adapter.

[observed] The 30/33 figure belongs to Tier 1. The three residuals concern the return lengths of `decide`, `resolve` and `restore_offsets`. Lean discharges all three. In the new [suffix model](../examples/line_break/TokenCheck.lean.in), induction proves identical future action sequences for ID and NS over an arbitrary suffix. The emitted helper's attachment branch has an opaque condition involving `mandatory`. This prevents transferring the model theorem directly. Native resolver tests separately check both predecessors against one another on all 256 input bytes. The two concrete CJ return lemmas do apply to the emitted helper. None of these proves complete scanner semantics.

[inferred] Keep the table and the bounded scanner as experimental code. Retain the isolated-character correction. Drop the uncapped variant. Keep the previous resolver with shared tables and optimized Rust as controls. Keep shipping Rust. The next performance experiment should separate decoding and row materialization. Try emitting a narrow action stream and consuming the existing Rust string iterator in lockstep, with explicit CJ alternatives, prefix validation and length checks. Check the partial final window and compare integrated work again.

[inferred] The repeated decoder and manual bit packing warrant reuse work. A validated text view needs evidence that decoding dominates and a way to represent a byte window ending inside a character. Retain checked conversions, guards and the existing ABI for now. Zero denotes no usable output and is unambiguous for the nonempty internal call. A public general decoder would need an explicit status. Defer syntax, verifier changes, unchecked paths and linker defaults. No new language RFC or adoption decision follows from this experiment.

## Walking cluster boundaries

[observed] In the previous section Rust chose how to advance through two ordered sequences, grapheme boundaries and resolved tokens. The [K walker](../examples/line_break/kernel.lsrk.in) now performs that merge, advances Unicode history, selects the right token and supplies both checkpoint decisions. The [Rust adapter](../examples/line_break/tailor.rs.in) retains the tokens and reconstructs the exact characters from the consumed prefix. It owns the vectors, calls the style and dictionary providers and can suspend. Shipping Rust still computes grapheme boundaries in this experiment. No production file in Exact3 changes.

[observed] One step charges a boundary or consumes a token strictly before it. At equality the walker peeks with two further descriptors of lookahead. A paid boundary can wait across calls, which matters in emoji sequences. At most 32 steps run between synchronous calls. Steps used equal tokens consumed plus boundaries completed plus the change in waiting state. Rust checks the batch counts and settles charges up to each callback. The shared inputs and the one mutable output loan end before it can call out. The [wire description](../examples/line_break/README.md#walking-cluster-boundaries) documents the separate tags for no lookahead, a valid zero decision and an invalid batch. Sorted, character-aligned offsets and truthful descriptors are caller obligations.

[observed] K now constructs the CSS context for `tailor` from scalar values, a leading byte, previous token character, policy and hints. End uses 0x110000 so that NUL remains data. The [class generator](../examples/line_break/properties.rs) encodes three scripts and the applicable PO widths in the same byte as the raw class and SA mark. All Unicode scalars are checked against Exact3. The new table needs 49,920 bytes, up 3,072. A separate 15,104-byte property table is unchanged.

[observed] The ordinary and forced builds each passed 129 regular tests, then the pinned 19,346-case line-break corpus. The ordinary library also built with `exact_core_no_std`. The [CSS tests](../examples/line_break/tailor_tests.rs.in) include 8,640 style vectors, 1,280 scheduled histories and 7,910 cancellations compared with the earlier loop, a single grapheme with 513 joiners at every starting charge and malformed input shapes. The previous loop shares the tokenizer. Separate token tests and comparisons against unmodified Exact3 limit that dependency.

[observed] Lean approved all 117 safety sites, with 12 proved postconditions including the upper bound on the CSS code. The Tier 1 display alone reports 32/36. The normal build elides 58 checks and the forced build emits all 58. These establish neither the merge invariant nor CSS correctness, scheduling equivalence or final machine code. The K object has 7,484 bytes of text, up from 6,448. The three synchronous scratch arrays total 660 bytes of elements. Total stack cost is unmeasured. The line future occupies 1,456 bytes compared with 1,536 in prior K and 1,528 in shipping Rust. Allocation counts matched all controls. Preparation peak requested heap fell by 80 bytes against prior K and by 72 to 15,436 against shipping across these cases. Net retained bytes were zero.

[inferred] K was pleasant for the transition itself. Reusing `transition` and `tailor` through named arguments avoided duplicating Unicode policy. Translating two cursors, separate tags and callback timing into scalar words consumed much more care. The wrapper has to stage offsets and descriptors and then unpack the result. Before changing syntax or the ABI, measure whether reducing this repeated work helps in the integrated graph. The existing rules for borrowed slices and one mutable prefix were adequate. No new language proposal follows from this section.

### Comparison with the direct loop

[observed] Across 17 synthetic inputs, K beat shipping Rust on 13 line workloads. The two clear losses were spaces and breakspaces. Latin and sparse stayed unresolved. Only three gains remained clear in full preparation. Relative to the previous K adapter, the walk lost on 14 workloads and line breaking lost on 12. Sparse preparation took 4.2% and 5.0% longer in the two layouts. The rest of preparation was open. The same bounded algorithm written in optimized Rust beat K on eight line workloads. The direct Rust loop beat it on 13. No comparison against either optimized control established a K win.

[inferred] Retain the K path as an experimental port and the previous adapter as a performance control. Keep shipping Rust. The differences from earlier K include table size, CSS context construction, dictionary hint probes, staging and transition order. The controls do not isolate these costs. Prioritize the next ownership boundary after tests and review, then profile the connected pipeline before adopting any replacement. Try narrowing the staging work before introducing a new language primitive.

### Review and follow-up on the boundary walk

[observed] The local evidence packet `Laser-Boundaries.Y5cYAt` contains the reviewed sources, final example, methods, compiler results, full paired timings and two-pass allocation records. On one M5 Ultra with Exact3 `c412b1a3`, the 17 synthetic inputs were measured for the scheduled CSS loop including tokenization with a fixed style and no hints, full line breaking with input clusters ready, and paragraph preparation including scheduling and queue drain with a deterministic shaper. Each link layout used 36 randomized rounds, reversed within pairs. A direction required ranks 5 and 14 of the 18 paired time changes to clear 3% and the repeat-process band in both layouts. The timed inputs exercise language and whitespace changes. Other style combinations have correctness tests. These are descriptive results on reused synthetic inputs.

[observed] With the default link, long text took 213.2 µs in the line path, down 24.9% against shipping Rust (band −25.7 to −24.4%) and up 6.6% against previous K (5.8 to 8.1%). The spaces regression against shipping was 12.7% (11.6 to 13.8%). In complete preparation the three clear gains against shipping were long, Thai and kana. The two layouts gave reductions of 8.2–8.7%, 12.6–12.9% and 12.5–13.6% respectively. Unbroken preparation lost to direct Rust by 4.9% and 6.9%. None of the 17 preparation results established parity against matched Rust. See `results/complete.md`, `results/noise.csv` and `results/pairs.csv`.

[observed] [Astra](reviews/0038-sweep.astra.md), [Fable](reviews/0038-sweep.fable.md) and [Neon](reviews/0038-sweep.neon.md) reviewed identical material independently. All kept Rust for production and questioned the work to stage each batch and construct CSS context. Astra supported continuing porting. Fable and Neon wanted further evidence or optimization first. Their reviews precede the following additional tests and measurements.

[observed] A rank-based merge oracle checked 52,576 cases across credits 1–32, subsets of five candidate token and boundary positions, with every valid initial waiting choice. It compares the entire output including the unwritten suffix and the cursor word, reusing the separate block decision API. Two more tests cover a zero decision at a carried boundary and callback panic at 63 combinations of work position and callback ordinal. Regular test counts rose to 132 in both ordinary and forced builds. The fresh example replay also exercised the earlier Lean models. These tests leave the general merge invariant unproved.

[observed] Counting outside timing, long line breaking staged 8,533 descriptors for 3,910 consumed tokens. Spaces staged 1,137 for 528. Of 12,838 dictionary searches across one execution of each of the 51 stage and input combinations, 10,194 met the earlier policy and class filter. No isolated walk supplied hints. The table crosses as a borrow. The relinked Arm64 prologues for `walk_clusters` and `edge_kind` reserve 128 and 48 bytes respectively. These numbers exclude caller and nested frames. See `results/staging.csv` and `results/relink/*-frames.txt`.

[observed] The matched Rust control links no K library. It calls Rust `packed::decide` with a one-row slice and uses Rust bounds checks. Its link retained calls to `decide`. Forcing that helper inline removed those calls but left calls to the enclosing step closure. The subsequent eight-input trial kept separate runs for both. K lost four walks and three line workloads to forced-inline Rust. All eight preparation comparisons were open.

[observed] Restoring the direct loop but retaining the new table and K CSS implementation (`loop`) left the spaces walk 22.8% and 23.9% slower than prior K. Moving from this direct control to the bounded K traversal added 5.1% and 6.0%. Long text instead took 10.1% and 9.8% more for the bounded walk than for `loop`. Direct Rust with the new table and equivalent CSS logic (`straight`) beat K on all eight walks and all eight line inputs. Long line breaking took 8.2% and 9.1% more in K, with bands 6.6–9.4% and 5.8–11.3%. All eight preparation comparisons stayed open. See `results/cross/noise.csv` and `results/cross/pairs.csv`. Every extra build matched all 17 oracle dumps. The supplement used the same timing rule and selected known inputs to investigate the losses.

[inferred] Keep the bounded walk for differential testing. Keep the previous implementation as the speed reference. Do not build a second caller around the packed words. Preserve the assertions, ownership and callbacks. The direct control result makes the per-boundary CSS path a priority alongside repeated staging. Profile ASCII lookups, gate hint probes, test reusing descriptors without forcing an extra full-paragraph allocation, then remeasure on held-out inputs. Subtracting percent changes across controls would misattribute interactions to code generation. Full stack depth, callback semantics in a general proof and a zero-copy path remain open.

[inferred] The existing [typed result discussion](0035.001-owner-value-results.rfc.md) covers a related authoring problem. Retain a single checked adapter here. Consider generated decoding helpers before generalizing multi-value results. An infallible binding needs evidence about malformed inputs as well as the portable kernel. Defer language changes. Continue experimental work at the paragraph boundary with the existing high-level break result. This follows the agreed separation of porting and integrated optimization. Adoption still requires positive parity evidence on each primary workload.

## Paragraph widths and trimming

[observed] In Exact3 `c412b1a3`, `Prepared::prepare_steps` consumes line breaks, shaped advances, box edges and styles. K now performs the width accumulation and trim passes that precede the checks for safe prefix measurement. The [patch](../examples/line_break/paragraph.patch) applies to `text/engine/src/lines/prepare.rs` after the earlier line-breaking change. [K](../examples/line_break/paragraph.lsrk.in) adds spacing in the original order, computes cumulative widths and both edge totals, chooses break-spaces run actions, and computes both trim tables. The actual lookup for short paragraphs with omitted trim tables remains in Rust. Rust still owns the paragraph, shaping, safe-break checks, scheduling and final line selection. No production Exact3 file changes.

[observed] The first [adapter](../examples/line_break/paragraph.rs.in) groups at most 64 cells of one style. It pays for the first cell before any hyphen callback and gets the available credit after that callback. It stops before another soft hyphen or a potential yield. Six disjoint mutable slices carry actions, prefix sums and trim data. Every loan ends before suspension. Empty shapes represent omitted optional tables. The reverse pass replaces markers in place with absolute leading positions. Leading and trailing identity tables are dropped separately.

[observed] The [differential tests](../examples/line_break/paragraph_tests.rs.in) compare exact width bits, ranges, both trim tables, text flags, yield counts, remaining work and cancellation against the earlier Rust loop for 556 input and schedule combinations. Synthetic advances isolate this computation. Both initial builds, ordinary and forced, passed 134 regular tests and the 19,346-case line-break corpus. An independent combination with otherwise shipping text code passed 83 regular tests and that corpus. The combined library built without the standard library. Nineteen fixture dumps matched across five builds and two layouts, including saved restart states for editable paragraphs, complete preparation and final layout. This is finite evidence. It does not cover every font provider, floating-point value or scheduling interaction.

[observed] A first attempt using an absolute start left 11 unproved checks in the K module. The shape checks on optional columns did not carry into every loop branch. End-relative indexing, local guards and checking the exclusive end against the length let Lean discharge all 147 safety sites, up from 117, and all 13 declared postconditions. The Tier 1 display is 33/39. The ordinary build elides 87 checks, and the forced build emits 87. Portable safety and result bounds leave numerical equality, policy decisions, aliasing at foreign call sites and native code outside these proofs.

[observed] The K object grew from 7,484 to 8,456 text bytes. The staging arrays hold 1,280 bytes of elements in the synchronous helper. Total stack depth is unknown. In separate allocator probes all allocation counts and isolated peak requested heap totals matched. The isolated future grew from 400 to 528 bytes. In budget-one preparation the candidate used 112 more peak heap bytes than the prior combination on each input. Editable peak use matched prior. Each pass returned to its starting requested heap size.

[inferred] Expressing the two directional scans in K was straightforward. Six output slices avoided extra full-length copies. The cost in readability is the positional 15-argument call and repeating the relationship between lengths inside a guarded loop. Keeping the scratch on the synchronous side simplifies cancellation. A reusable library wrapper or a checked relationship among slice lengths may help. The current evidence does not require new language syntax or an unchecked foreign interface.

### What changed after review

[observed] [Astra](reviews/0038-paragraph.astra.md), [Fable](reviews/0038-paragraph.fable.md)
and [Neon](reviews/0038-paragraph.neon.md) independently reviewed the first
candidate, controls and measurements. All favored revision and retaining Rust
in production. Astra supported further experimental work. Fable and Neon
wanted the major losses and verification friction resolved before advancing.

[observed] The first candidate took 2.9–3.1 times as long as the prior
combination on the isolated language-change case. It stopped at every
style ID. The revised adapter groups cells by whitespace behavior, letter
spacing and word spacing. “One style” in the K helper means one such
measurement policy. It preserves item identity for run boundaries and
still stops before another possible shaping callback. Relative to the
first candidate the new version took 69.9% and 71.8% less time on that
input in the two link layouts. The comparison to the prior Rust width
loop remains open.

[observed] Four style variants at eight starting credits check equal and
unequal spacing across distinct items. A separate test exercises both
leading-space modes and a case where floating-point regrouping would
change the answer. A clean rebuild reproduced all three native objects.
Both final builds passed 136 regular tests and the full line-break corpus.
With a yielding hyphen shaper, the shipping, prior, K, forced and isolated
K configurations produced identical traces for 56 completions and 2,144
cancellations. These include callback order, work counters, cleanup and
completed output. The adapter lends slices only during synchronous calls.
Early shape rejection is tested. The defensive returns inside the loop
do not promise to undo writes on a mid-loop failure.

[observed] In the alternate Arm64 executable the adapter's append frame
reserves 1,728 bytes and the K measurement routine reserves another 112.
The corresponding batched Rust append frame reserves 1,600. These are
individual prologues. Total stack high-water marks are unknown.

### Where the cost remains

[observed] The local packet `Laser-Paragraph.HZ1Fhf` records the inputs
and rule in `method.md`. Each of 19 synthetic inputs ran for 36
rounds with adjacent reversed arm order in each of two link layouts.
The ranks 5 and 14 of 18 paired means must clear both 3% and the
identical-process repeat band in both layouts. See `results/noise.csv`,
`results/complete.md` and `results/contrasts.csv` for timing bands,
absolute costs and memory. Open results do not establish parity.

| Revised K against | Faster | Open | Slower |
|---|---:|---:|---:|
| Isolated widths vs shipping Rust | 8 | 8 | 3 |
| Isolated widths vs prior K breaks with Rust widths | 6 | 9 | 4 |
| Isolated widths vs matched batched Rust | 0 | 19 | 0 |
| Scheduled preparation vs shipping Rust | 2 | 17 | 0 |
| Editable preparation vs shipping Rust | 1 | 18 | 0 |
| Both preparation modes vs prior K breaks with Rust widths | 0 | 38 | 0 |

[observed] Short text, inline boxes and soft hyphens regress in isolation
against shipping Rust. Combining marks also regress against the prior
combination. Scheduled kana and Thai and editable Thai beat shipping Rust
by 13–16% across the two layouts. Those inputs had already benefited from
the line breaker. No integrated comparison to matched batched Rust or to
the prior combination establishes a win from moving the widths alone.

[observed] The panel asked for a stronger Rust baseline. An additional
one-layout diagnostic uses the original Rust arithmetic with prepaid
work blocks and no staging arrays. In `results/diagnostic/speed.md` K
took 138% more time on short runs with genuinely different policies,
124% more on soft hyphens and 67% more on short text. Against batched
Rust with the same staging, the corresponding differences were 8.5%,
8.1% and 4.8%. This probe uses synthetic advances and omits shaping.

[inferred] Keep the experiment. Preserve the quick Rust path in production.
The two controls implicate preparing and passing small batches. They do
not isolate the cost of any single check or compiler decision. Profile
a path that reads inputs directly and avoids staging small fragments
during integrated optimization. Keep the named `WidthPlan` wrapper and
record the repeated length guards and positional call as authoring costs.
Defer syntax and verifier proposals pending another independent use.

[confirmed] Charlie Cheever, 2026-12-12, permits advancing an experimental
port after correctness and ownership checks and baseline timing and memory
measurements. Parity on each primary workload is required before adoption.

[inferred] Continue from the measured prefix and trim tables into
Exact3's checks for when line fitting may use the prefix alone. Revisit
the small-batch losses before any replacement of Rust.

## Choosing a line break

[observed] The [fit patch](../examples/line_break/fit.patch) moves
the shared candidate decision used by both `LineJob::candidate` and
`scan_summary_from` into [K](../examples/line_break/fit.lsrk.in).
The pinned source is Exact3 `c412b1a3`, `text/engine/src/lines.rs` and
`lines/walk.rs`. A plain candidate uses the difference between two
cumulative advances, added to the line origin and subtracted again.
Dropping those operations can change whether the candidate fits.
For a paragraph with tabs or box edges, Exact3 hands over the already
settled width. K applies the one-unit allowance, distinguishes regular
from emergency opportunities, and decides whether to stop, skip, accept
or wrap before a newline. It also decides whether a single cached
candidate suffices and tests the two numerical margins for the prefix
shortcut. Exact3 still guards that shortcut with shaping, nonempty
range, break filter, cluster safety and capability checks.

[observed] The [Rust adapter](../examples/line_break/fit.rs.in) reads
the shaped tables. It checks a closing edge only for a fitting soft or
emergency candidate on the complex path. The first overflow can need
facts about hanging spaces or a forced pair. The adapter queries them
lazily and calls K with the results. In the plain case there are no
places, so hanging space before a place is impossible (`Flow::push_raw`
tracks `has_place` in `items.rs`). A forced break can still need the
newline query. Rust retains the budget, tab cursor, lists for refitting,
selection among earlier candidates, rendering and shaping callbacks.
No K call owns heap storage, borrows a prepared array or spans a yield.

[observed] The first implementation returned an action and borrowed
a mutable one-element slice for the measured value. The revision uses
an ordinary `Fit` record with named `action` and `used` fields. The
generated Rust binding returns a 16-byte value. This removed the
mutable loan and a bounds check. The K object contained 8,456 text bytes before fitting,
8,844 in the first trial and 8,824 with the record. The Lean
report covers 154 of 154 portable safety sites and all 15 declared
postconditions. These include bounds on two action codes. They leave
the correspondence with Rust and machine-code correctness unproved.
Tier 1 reports 39 of 46 functions. The ordinary and forced builds
respectively elide and emit 87 checks.

[observed] The [tests](../examples/line_break/fit_tests.rs.in) compare
43,264 combinations of break kind, prior choice, origin, width and
advances, including adjacent floating-point values around the offer.
Other cases cover exception priority, invalid kinds and the prefix
margin. Both reviewed builds passed 139 regular tests and all 19,346 pinned
line-break cases. The ordinary build also passed a library build without
the standard library. Unicode conformance alone says little about line
fitting. The separate comparison exercises each API against its Rust
counterpart under the same offer.

[inferred] It is easy to express the branching and the two numerical
conditions in K. Most of the authoring effort is deciding which
information to provide lazily and translating the action back to
the host enum. A record solves the two-result problem here. Revisit
the action representation if more of the selection loop moves over.
Keep the existing syntax for now.

[observed] Nineteen fixtures under eight offers each produced equal
byte dumps across shipping Rust, the prior port, the new port, the
matching Rust control, the earlier output-slot port and the new
fit with otherwise shipping Rust. The measurements compare the
private candidate scan, exact line walking, full rendered layout
and preparation plus an exact walk. The output comparison includes
41,558 scan summaries and 456 scheduled runs. Budget traces
include remaining and spent units and each yielded line number.

### Where time went

[observed] The local packet `Laser-Fitting.ffNQB5` records all 19 inputs,
the methods in `method.md`, both link layouts in `results/layouts.md`,
allocation counts and sizes in `results/complete.md`, and the raw pairs.
For each offer and stage there are 36 rounds per layout. The 5th and 14th
ranked means of 18 reversed-order pairs must both clear the greater of
3% and the observed identical-process repeat band in both layouts.
Open results provide no affirmative evidence of parity.

| K compared with shipping Rust | Faster | Open | Slower |
|---|---:|---:|---:|
| Scan only | 0 | 4 | 15 |
| Exact line walk | 0 | 13 | 6 |
| Rendered layout | 0 | 15 | 4 |
| Preparation and walk | 2 | 17 | 0 |

[observed] Rendered layout took 13–14% longer on Latin text and 17–19%
longer on the unbroken input with emergency breaks. Short and kana
also regressed. Preparing and walking Thai and kana improved by about
11% against shipping Rust. Neither beat the previous K port, which
already moved line breaking and width preparation. The new fit lost
one integrated comparison against that port, the unbroken input.
The scan allocated nothing. Against the prior port, all allocation
counts and peak requested heap sizes matched in all four stages. A
`LineJob` still occupies 1,568 bytes. Stack high-water marks are unknown.

[observed] [Astra](reviews/0038-fit.astra.md), [Fable](reviews/0038-fit.fable.md)
and [Neon](reviews/0038-fit.neon.md) reviewed the same packet independently.
All favored the named result and retaining shipping Rust. Astra supported
advancing. Neon wanted fewer crossings and a typed action interface first.
Fable wanted an explicit invariant for plain paragraphs and a check on
sensitivity to link layout. The review identified the difference between
the direct Rust calculation and Rust using the same adapter.

[observed] Against the initial one-slot K implementation all 76 results
are open. The new record walk took 26% longer on short text with the
default link and 2% less time after reordering symbols. On Thai the
changes were +19% and −0.1%. The workloads and object inputs stayed
fixed within each variant, and the executable text changed. The data
do not distinguish code placement effects from other run differences.
Report both layouts. Do not claim the record improved speed.

[observed] Safe Rust using the adapter with inlining allowed was itself
18–19% slower than shipping Rust on the Latin scan. A separate experiment
linked the Rust arithmetic from another object through the same generated
K bindings. Against the inlinable adapter this added 34–35% on Latin
and 51–54% on unbroken text. Against this separate Rust object K lost
on Latin and style churn, with 17 scan and 19 walk comparisons open.
See `results/boundary/pairs.csv` and `results/boundary/noise.csv`.
Separating the object changes optimization opportunities in addition to
call overhead. This control cannot replace the direct Rust comparison.

### Review changes and disposition

[observed] Both callers exclude `flow.has_place` from the plain path.
The adapter now checks this in debug builds. The numerical test calls
the pinned Rust decision directly under test configuration. A new
mixed-direction example exercises a closing edge after a space before
an atomic inline, with and without an earlier candidate. It checks the
unclipped control and both clipped outcomes. The revised ordinary and
forced builds passed 140 tests each and the full Unicode corpus.
All four fitting tests passed in debug too. In four affected builds
the release benchmark executable text was byte-identical to that used
for timing. All nineteen differential dumps still matched.

[observed] A direct `ensures result.action<=FIT_INSPECT` on `fit_candidate`
returned `Unsupported`. See `results/probes/bound.json`. The proved
range is on the private helper. It cannot exclude an invalid tag at
the native boundary. Keep the generated status check and reject an
unknown action. Retain the named record for readability and ownership.

[inferred] The evidence supports moving the plain scan across as a unit.
It argues against copying this small-call interface to additional sites.
Moving a scheduled scan must respect each budget charge. Only the
synchronous walker has uninterrupted credit. Test against the original
Rust and a Rust version of any new algorithm. Preserve the exceptional
path and test negative spacing before assuming cumulative widths are
monotone. Leave the two small cached-line predicates in the experiment
until that comparison isolates their cost. Defer changing the language
or removing the status channel. Reassess action types and record
postconditions against the larger interface. Continue experimentally
under the `Paragraph widths and trimming` progression rule, with adoption
blocked by regressions and the remaining open comparisons.

## Scanning a line

[observed] The [K loop](../examples/line_break/scan.lsrk.in) now chooses
among all plain break candidates for one line. Exact3 c412b1a3 previously
called the experimental fit once per candidate. The synchronous walker
now lends two read-only slices and uses one summary. The scheduled job
lends up to 32 rows. It commits two masks to the original choice lists
after each call, keeping the earlier alternatives available for refitting.
Rust owns the buffers, shaper, newline inspection, refit and rendering.
See the [integration patch](../examples/line_break/scan.patch).

[observed] Filtering precedes charging. Leading-space and joining
exclusions follow charging. An overflowing candidate with a predecessor
spends credit and ends the search without entering either mask. Later
negative spacing cannot reverse that decision. The scheduled caller
carries the existence of any previous choice into each call. A batch
count or earlier-choice flag describes only that batch. The walker can
use both fields because it scans the entire line in one call.

[observed] The [Rust table](../examples/line_break/scanner.rs.in) holds
one eight-byte word per opportunity. Its high 32 bits store the byte
position. The low two bits store the kind. Plain paragraphs also cache
the minimum-width and joining predicates and a 28-bit trimmed cell.
Preparation selects the encoding once. Above 268,435,455 cells the table
keeps the original byte and kind and the host uses the previous prefix
path. Tabs, inline edges, spaced hyphens, places or inline boxes retain
the settled measurement path. None of these paths borrow enum padding.

### Review and revisions

[observed] [Astra](reviews/0038-scan.astra.md),
[Fable](reviews/0038-scan.fable.md) and
[Neon](reviews/0038-scan.neon.md) independently reviewed the first
implementation and measurements. The input, source, logs and results
are in `Laser-Scan.yw8Tgi` under `panel/scan.txt`, `reviewed` and
`initial/results`. The first version won seven isolated scans and lost
nine against shipping Rust. Against the previous K version it regressed
on preserved spaces, style churn, forced lines and combining marks.
Against Rust using the same packed algorithm with earlier K elsewhere
it lost on forced lines and marks. Only Thai separated in the combined
preparation and walk comparison with shipping Rust.

[observed] The first version recomputed eligibility at both consumers.
A disagreement could have silently read a missing index as zero.
The revised table records general, wide or packed at construction.
Both callers consult it. Balancing now asks for a range of points.
The prepared core is immutable by Exact3's contract, with shared
ownership through `Rc`. Several fields remain public. A client replacing
one part of the snapshot can invalidate it. The table also changes the
public `breaks` field from a vector to value accessors. Resolve both
issues before adopting this interface.

[observed] A hanging-space exception requires a following place.
Closing-edge inspection requires an atomic item. Plain eligibility
excludes both. Optional opportunities through the leading trim are
skipped. Starting trim cannot cross a forced newline or run beyond the
paragraph end. Thus the original upper clamp to the end remains
redundant for the eligible cases tested. The atomic test counter still
checks the exceptional path, including its duplicate-work control.
The plain loop makes no atomic inspection to count.

[observed] The [tests](../examples/line_break/scanner_tests.rs.in) now
compare actual prepared and editable rows with the original filter,
joining and trim operations. They exercise the wide encoding decision
and round trip its raw rows without allocating a huge paragraph.
A 97-row test crosses mask boundaries under five credits and six offers.
The independent list model checks 24,480 input combinations. Another
[60 edits](../examples/line_break/edits.rs.in) compare incremental lines
with fresh layout after changes to spacing, joining, tabs or newlines.

[observed] Both ordinary and forced builds passed 145 regular tests,
with seven ignored by the default suite. The separate Unicode line-break
run passed all 19,346 cases. The ordinary example also built without
the standard library. The same K source passed 161 portable safety sites
and 15 postconditions. The ordinary build elided 93 checks. The forced
build emitted all 93. These results leave packed contents, equivalence
of break selection and native assembly unproved.

### What changed for the author

[inferred] A named `LineScan` and named arguments made two callers
manageable. Row, mode and result bits still look interchangeable at the
call site. The [shared constants](../examples/line_break/scan_words.rs.in)
reduce duplication. The two wrapping counters increment at most once
per input row and start at zero. Both fit within a slice length. This
bound and the packed index meaning still require human reasoning.
Retain the status checks and the row oracle. This case gives too little
evidence for new mask syntax or a different arithmetic default. No
language change is proposed.

### Measuring the revised port

[observed] The packet includes the pinned source patches, release flags,
raw elapsed times, all three reviews and output oracles. With the final
encoding, each build matched shipping Rust on 152 synthetic offers and
813 offers across 271 captured paragraphs, including 52,866 scan
summaries and 2,895 scheduled runs. Checks cover selected widths by
bits, cursor output, walked lines, rendered lines and the work charged
at budgets 1, 7 and 255. The workload uses a deterministic shaper.

[observed] Scanning allocated nothing. The job remained 1,568 bytes.
The encoding field raised the retained heap across 271 paragraphs from
2,457,061 to 2,459,229 bytes, eight bytes per paragraph. K object text
grew from 8,824 to 9,400 bytes. The forced build used 12,260 bytes.
These figures exclude the Rust adapter from K text size.

[observed] On Apple M5 Ultra the 19 synthetic workloads ran in 36
shuffled rounds per link layout. Adjacent rounds reverse arm order.
Report the median of 18 paired means and ranks 5 and 14. Both endpoints
must clear 3% and both absolute endpoints of the identical repeat, in
the same direction under both layouts. One alternate control failed
to start during calibration. Rebuilding it reproduced identical text
and output. The restarted run completed all rounds. See
`results/complete.md`, `results/layouts.md` and `results/noise.csv`.

| Revised K build against | Scan wins / open / losses | Walk | Prepared layout | Preparation plus walk |
| --- | ---: | ---: | ---: | ---: |
| Shipping Rust | 7 / 4 / 8 | 0 / 19 / 0 | 0 / 19 / 0 | 0 / 19 / 0 |
| Prior K fit per candidate | 7 / 7 / 5 | 4 / 15 / 0 | 2 / 17 / 0 | 0 / 19 / 0 |
| Same scan in Rust with earlier K | 0 / 17 / 2 | 0 / 19 / 0 | 0 / 19 / 0 | 0 / 19 / 0 |
| All Rust with the packed scan | 0 / 12 / 7 | 0 / 19 / 0 | 0 / 19 / 0 | 2 / 17 / 0 |

[observed] Latin scans saved 24.7–26.3% against shipping Rust and
56.6–57.6% against prior K. Forced lines took 48.7–58.9% longer than
shipping Rust. The two losses against a Rust scan with earlier K were
forced lines and combining marks. Against prior K the other regressions
were preserved spaces, style churn and sparse hidden cells. The two
combined wins over all Rust with the same table were kana and Thai.
The two builds also differ in preparation.

[observed] A supplementary run processed the entire 271-paragraph set
at each width with one link layout. Values below are paired median
changes in elapsed time. Negative means faster. The full intervals
are in `results/corpus/speed.md` and `results/paid/speed.md`.

| Width | Scan vs shipping | Scan vs packed Rust | Prepared layout vs shipping | Prepared layout vs packed Rust | Preparation plus walk vs shipping |
| --- | ---: | ---: | ---: | ---: | ---: |
| 96 px | +5.4% | +6.9% | −4.5% | −0.7% | −8.5% |
| 320 px | −33.2% | +4.2% | −8.4% | +0.8% | −10.6% |
| 768 px | −48.8% | +5.0% | −8.7% | 0.0% | −10.8% |

[observed] At 320 px, prepared layout against shipping Rust measured
−8.4% [−9.3%, −7.2%]. Against all Rust with the same table it measured
+0.8% [−0.4%, +2.7%]. The combined change against prior K rounded to
zero. With 1, 7 and 255 credits per poll, scheduled layout took 2.5%,
9.1% and 8.4% less time respectively than shipping Rust at this width.
Poll counts, allocation counts and peak live heap matched across all
five budgeted builds. These numbers cover one shaper and one link
layout. They do not establish application performance or parity.

### Disposition

[inferred] Keep the revised experimental port. Leave shipping Rust in
place. The larger call pays off on dense candidate lists, with much
of the benefit available to Rust too. The next integration target is
the exceptional measurement loop, especially repeated calls around
tabs, inline edges and hidden items. Preserve pause and resume behavior.
In the integrated optimization pass, profile short lines and separate
the summary and mask entry points if their shared return costs time.
Keep the bounds check until a proof links actual table contents to
prefix length. Do not assume monotonic widths. Unresolved comparisons
give no permission to replace Rust. Adoption still needs affirmative
evidence on every primary workload against both Rust controls.

## Measuring mixed lines

[observed] The [K scanner](../examples/line_break/scan.lsrk.in) now
handles ordinary stretches of paragraphs that contain tabs, inline
edges, hidden objects or discretionary hyphens. The [fit code](../examples/line_break/fit.lsrk.in)
computes the width for a detailed candidate, including a possible
discretionary ending. Both the exact walker and scheduled layout use
these operations. The [integration](../examples/line_break/mixed.patch)
targets Exact3 `c412b1a3`. Rust still owns the paragraph and job state.
It rounds each tab advance, collects edge and hyphen facts, applies
exceptional vetoes and handles shaping, refits and painting.

### Pausing inside a measurement

[observed] The [break table](../examples/line_break/scanner.rs.in) reserves
the largest 28-bit cell index for a detail request only in mixed text.
Mixed paragraphs of 268,435,455 cells or more use scalar measurement.
The marker covers a potential hyphen, a trimmed edge, a following atomic
cell or a terminal break with out-of-flow positions. The latter two
cases preserve the hanging-space and closing-edge checks. K borrows the
table and prefix widths until the call returns. Neither pointer survives
a yield. The edit path rebuilds the table with the rest of the paragraph.

[observed] A paid call visits up to 32 raw rows. Filtering is free.
Leading and joining exclusions cost one credit each. A row needing
details returns to Rust before K charges it. Rust commits both choice
masks using the original row numbers, charges the outstanding row once
and advances as many tabs as the budget allows. On resumption it skips
the span call and continues the same measurement. The unbounded walker
merges summaries, remembering whether an emergency choice preceded the
first regular one. Widths need not increase between opportunities.

### Review and revisions

[observed] [Astra](reviews/0038-measure.astra.md),
[Fable](reviews/0038-measure.fable.md) and
[Neon](reviews/0038-measure.neon.md) independently reviewed the same
code, proposed first-row check and measurements. See
`Laser-Measure.OEas9T/panel/measure.txt`, `reviewed` and `initial/results`.
All three requested revisions. The first build won 11 scans against
shipping Rust and lost nine. It won none against Rust using the packed
table and lost 16. On the inline-edge input all 242 mixed calls returned
immediately for detail. The initial guard helped seven scans and showed
no clear loss across both links.

[observed] All three reviewers questioned whether the atomic check
covers out-of-flow positions. In Exact3 `text/engine/src/items.rs`,
`is_place` accepts only `AtomicPlace` and `is_atomic` includes that tag.
A new [test](../examples/line_break/fit_mixed_tests.rs.in) creates an
out-of-flow position after a hanging space, checks its marker and
exercises the first-overflow veto. Another checks raw mask bits 30 and
31, an uncharged marker at the next boundary, filtering, exclusions and
overflow after a previous choice.

[observed] Neon identified a signed-zero difference. On the pinned
Arm64 Rust toolchain the larger of −0 and +0 was +0. K kept the first
zero. A direct call reproduced the difference even though the paragraph
dumps had all agreed. K adds the two values only when both are zero.
This preserves two negative zeros. All four sign pairs now agree. See
`src/zero.rs` and `results/zero-{before,after}.txt`. We have no evidence
that an actual Exact3 paragraph reached the failing input.

[observed] The revised guard checks the budget before looking up the
first uncharged row. A checked read of the marker or a prefix extending
strictly past the next tab selects the existing scalar path. That path
still applies the filter, charge and exclusions. The choice can waste
an opportunity to batch a skipped row. It cannot grant a charge or
declare a fit. The guard is also in both matched Rust controls. The
inlinable Rust fit now rejects invalid kinds like K. The plain loop is
again the previous direct implementation. Mixed rows have a separate
helper behind the validating wrapper.

### Authoring and assurance

[observed] The named K result makes the separate masks, selected index
and width easy to check at a return. The detailed fit requires fourteen
arguments across the native interface. The [Rust adapter](../examples/line_break/fit.rs.in)
groups the data and unpacks the fields at one call site. A shared source
defines the numeric flags. Keeping their meanings aligned across both
loops and the host remains manual. Earlier versions left Lean residuals
on calls and a loop bound. Ordering the helpers and separating argument
checks from the loop restored certification. The first three verification
reports are in `results`.

[inferred] Keep the written-out plain loop for this comparison, at the
cost of maintaining two loops. Compare their common behavior before
changing the protocol. Consider typed record arguments when another
caller establishes the required layout and cost. This port alone does
not justify changing K syntax or the public ABI. A change to either
would require its own RFC.

[observed] Lean approved 170 of 170 portable safety sites. The verifier
reported 15 proved postconditions and 43 of 50 functions at its first
tier. The release build elided 99 checks. The forced build emitted all
99. These checks do not establish host table contents, floating-point
equivalence, scheduler behavior or correctness of generated assembly.
Both builds passed 151 ordinary tests and the separate 19,346-case
Unicode line-break run. The new tests compare 10,560 measurements with
the original Rust loop, including 1,920 pauses and 640 discretionary
offers, and check 13,824 width and action combinations.

### Rechecking the revised implementation

[observed] In the same packet, `results` contains the revised comparisons.
There are 23 synthetic inputs at eight offers and 271 captured paragraphs
at widths 96, 320 and 768 pixels. Each main implementation matched the
shipping dumps on all 59,314 line scan summaries and 2,991 scheduled
runs. The additional synthetic control without the first-row guard
covers just the 184 synthetic offers. The budget comparison drained
jobs with fresh allowances of 1, 7 and 255. Poll counts and tab
advances matched prior K in separate instrumented builds. With one
credit, the dense-tab input completed 300 tab advances in 521 polls.

[observed] The inline-edge input now makes zero mixed span calls and
still measures 242 individual candidates. For the long mixed-language
input, 1,977 individual classifications became 735 span calls and
48 individual classifications. The guard cannot eliminate all short
calls. With alternating styles, 239 span calls handled 351 charges
and requested detail 223 times. Across all synthetic scans, the count
of individual classifications fell from 6,901 to 1,930. The new path
also made 2,269 mixed span calls. These counts exclude plain scans.

[observed] Scanning allocated nothing. The job remained 1,568 bytes.
The retained heap for the captured set stayed at 2,459,229 bytes,
eight more bytes per paragraph than shipping Rust. The K object text
grew from 9,400 to 10,252 bytes. Forcing all checks raised that to
13,172 bytes. These figures exclude the Rust adapter, linker effects
and stack use. The paid runs matched shipping on job size, polls,
allocation counts and incremental peak requested bytes.

[observed] On Apple M5 Ultra each of two link layouts ran 36 shuffled
rounds per synthetic input. Adjacent rounds reversed execution order.
Compare the median and ranks 5 and 14 of 18 paired changes in elapsed
time. Both endpoints must clear 3% and the two absolute identical
repeat endpoints in the same direction in both layouts. An open result
does not establish parity. The packet includes the method, raw times,
all pairwise comparisons and memory costs.

| Revised K against | Scan wins / open / losses | Walk | Prepared layout | Preparation plus walk |
| --- | ---: | ---: | ---: | ---: |
| Shipping Rust | 10 / 7 / 6 | 1 / 22 / 0 | 0 / 23 / 0 | 0 / 23 / 0 |
| Prior K with plain scan | 7 / 13 / 3 | 0 / 23 / 0 | 0 / 23 / 0 | 0 / 23 / 0 |
| Same two operations in Rust with earlier K | 0 / 20 / 3 | 0 / 23 / 0 | 0 / 23 / 0 | 0 / 23 / 0 |
| All Rust with packed rows | 0 / 17 / 6 | 0 / 23 / 0 | 0 / 23 / 0 | 0 / 23 / 0 |
| K without the first-row check | 2 / 21 / 0 | 0 / 23 / 0 | 0 / 23 / 0 | 0 / 23 / 0 |

[observed] On the captured set each sample processes all 271 paragraphs.
Each value is the median paired change in elapsed time relative to
the named control. Negative values mean faster. The supplementary
runs used only the default link. See `results/corpus/speed.md` and
`results/paid/speed.md` for ranks 5 and 14.

| Width | Scan vs shipping | Scan vs packed Rust | Prepared layout vs shipping | Preparation plus walk vs shipping | Preparation plus walk vs prior K |
| --- | ---: | ---: | ---: | ---: | ---: |
| 96 px | +2.9% | +2.8% | -2.4% | -7.6% | +0.6% |
| 320 px | -33.3% | -0.2% | -8.6% | -10.8% | +1.3% |
| 768 px | -50.2% | -4.3% | -8.8% | -11.2% | -1.2% |

[observed] Across both links, scanning mixed text took 33.2–38.9%
less time than shipping Rust. The long mixed-language input saved
21.2–23.1% against shipping and 43.0–47.4% against previous K, yet
lost 12.8–17.8% to the same new operations in inlinable Rust. Latin
saved 23.1–23.9% against shipping with no clear change against prior K.
The first-row check saved 28.1–28.8% on inline edges against the
unguarded build. That case still took 75.5–87.0% longer than shipping.
Preserved spaces with hidden objects took 135.1–149.0% longer in the
scan and 6.3% longer [4.0%, 11.1%] in the seven-credit scheduled run.

[observed] At 320 px, preparing and walking the captured set took
10.8% less time than shipping [−14.2%, −8.3%] and 1.3% more than the
previous K build [−0.2%, +3.0%]. The shaper was deterministic.
The result applies to this text operation. There was no application
frame measurement.

### Decision on mixed measurement

[inferred] Keep the revised port in the experiment. The combined
improvement against shipping was already present before this step.
The current evidence does not isolate the cost of crossing into K
from lost inlining, register use, code layout and arithmetic. In
particular, the packed Rust build also changes preparation. The
separate plain loop removes the earlier pattern of regressions against
prior K. Many comparisons still have wide intervals.

[inferred] Next, port the choice of which earlier break to try when
the shaped line overflows. Preserve the cached winning line and test
that no probe gets shaped twice. Leave the shaper and its buffers
with Rust. During integrated optimization, measure the cost of the
detail handoff and try batching edge and hyphen facts before adding
more storage. Keep the tab rounding, order of operations, budget
checks and bounds validation. Leave shipping Rust in place until the
port demonstrates at least parity on each primary workload against
both shipping and equivalent optimized Rust.

## Refitting a shaped line

[observed] At Exact3 `c412b1a3`, a break can look good during the
scan and turn out too wide after shaping. [K](../examples/line_break/refit.lsrk.in)
now chooses which break to paint next and when a previous winner can
be reused. This runs inside the [real render loop](../examples/line_break/refit.patch)
in a disposable copy of Exact3. The production tree still runs Rust.

[observed] The host retains both candidate lists, the paint job, any
saved line, the cursor and the budget. A suspension leaves the index
in place. Once paint completes, K receives two counts, two bounds and
two widths. It applies the same 1/64 px allowance. On a failed last
choice, the remaining range excludes that index. A positive lower
bound names a saved fit. K can request a retry, save and continue,
switch lists, emit directly, use the current winning probe or reuse
the saved one. The last two always advance the cursor. Direct emission
advances it only outside `wrap_newline`. As in shipping Rust, a
non-monotone fit pattern need not yield the longest fitting line.

### Refit evidence and limits

[observed] The local packet `Laser-Refit.nYLaVh` includes the
sources, controls, exact commands, checks and raw measurements. The
[direct tests](../examples/line_break/refit_tests.rs.in) matched Rust
on 259,842 fit tables, including non-monotone outcomes for 1–10 choices
with 0–6 earlier alternatives. Other tests cover invalid bounds,
`u64::MAX`, adjacent floats, infinity and NaN. With ordinary and
forced checks, 153 tests passed, seven were ignored in the normal run,
and the separate Unicode run passed 19,346 cases. The release example
also built without the Rust standard library.

[observed] Seven configurations agreed on the output, shape requests
and budgets for 12 inputs at five widths and four budgets, plus
271 captured paragraphs at three widths. See `results/dumps`,
`results/followup` and `results/corpus`. With a budget of one,
shipping, previous K, new K and forced checks agreed on all 523
completed paints and 184 emitted lines on the trace inputs. No raw
candidate repeated before emission. K saved 70 times, switched lists
10 times and consumed a previous winner 18 times. Tabs and hyphens in
this trace took only the direct emission path.

[observed] After review, cancellation tests covered every suspension
on all lines of those traces. All 3,207 cancellations returned the
measured live heap to its baseline and the prepared paragraphs could
be laid out again. Of these, 400 held a cached line, 52 followed a
replacement and 29 followed a switch within the same line. The debug
build checked the painted index against the bounds and saved owner at
every entry including resumption. It checked the returned winner too.
Its trace matched release (`results/coverage.csv`, `results/trace`,
`results/resume.log`). This cancellation sweep uses one budget.

[observed] The [Lean model](../examples/line_break/Refit.lean)
establishes fresh probes, strict interval shrinkage and the saved
index invariant on one list of natural numbers. A switch assumes a
fresh list. The K module passed 171/171 portable safety sites and
15 declared postconditions. There is no machine-checked link between
the model and this implementation, its wrapping arithmetic, floats,
cursor, host ownership or native assembly. A missing or mismatched
saved owner on reuse would still panic in the experimental host.
Shipping Rust has a defensive repaint. The K `no_trap` claim stops at
the export boundary. See `results/proof.log` and `results/k-verify.json`.

### Cost of the refit decision

[observed] On Apple M5 Ultra the primary study used two link layouts,
36 shuffled rounds each, reversing order in adjacent rounds. We report
the median and ranks 5 and 14 of 18 paired changes in elapsed time.
Both endpoints must clear 3% and both absolute repeat endpoints in
both layouts. Positive means slower. See `method.md`, `results/noise.csv`
and `results/complete.md`. The section uses synthetic fit sequences
and a scalar reconstruction of the shipping search. The other columns
run the actual engine with a deterministic contextual shaper. Each
cell gives faster / open / slower counts across 12 inputs.

| New K against | Decision | Prepared layout | One credit per poll | Preparation and layout |
| --- | ---: | ---: | ---: | ---: |
| Shipping Rust | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Previous K with Rust refit | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Inlinable Rust with the same protocol | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Same Rust with inlining disabled | 0 / 12 / 0 | 0 / 11 / 1 | 0 / 11 / 1 | 0 / 12 / 0 |
| Only refit in K | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |

[observed] The open counts hide a concern on `single`. Prepared
layout took 9.7% longer than shipping [+4.1, +15.6] and 9.6% longer
after relinking [−0.2, +11.8]. Against the inlinable Rust version the
changes were +14.4% and +9.7%. The no-inline control beat K in both
layouts for prepared and scheduled work. In a focused rerun with
longer samples K took 181 and 176 ns per prepared layout, +13.0%
[+3.5, +17.3] and +12.6% [+5.6, +15.3] against shipping. The
difference from putting only refit in K was +2.3% and +0.6%.
See the `single` directories under `results/followup` and
`results/relink`. The original classifications stand.

[observed] A separate replay fed all 523 observed inputs to the
three decisions and consumed each full record. K took 2.048 ns per
call, separately compiled Rust with the same C calling convention
1.814 ns and inlinable Rust 1.125 ns. K cost 14.3% more than the C
call [+10.5, +16.5]. The gap persisted when shuffled and with 2,615
independent inputs on either side of the fit decision. This measures
throughput in one link layout. It cannot explain the whole short-line
gap or isolate the cost of the calling convention (`results/stream`).

[observed] For 271 paragraphs at 320 px, prepared layout changed
by −0.9% [−9.2, +2.5] against shipping. Preparation plus walking
changed by −8.1% [−13.8, −2.3] against shipping and +2.0% [−9.0,
+8.7] against prior K. This supplementary comparison uses one layout
(`results/corpus/speed.md`). There is no demonstrated gain from
refitting in K here.

[observed] The decision made no allocations. The inline job stayed
1,568 bytes. Allocation counts and peak requested heap matched prior
K throughout. Preparation plus layout still peaked eight bytes above
shipping. This excludes allocator overhead and stack. K object text
grew from 10,252 to 10,644 bytes before linking (`results/native`).

### Decision after the refit review

[observed] [Astra](reviews/0038-refit.astra.md),
[Fable](reviews/0038-refit.fable.md) and [Neon](reviews/0038-refit.neon.md)
independently reviewed the same draft and source. They identified
the index invariant, limited cancellation coverage, short-line slowdown
and the weakness of a same-crate no-inline control. The additional
assertions, expanded trace, focused timings and separate Rust library
above address those questions. The reviewers saw the original packet
before these revisions.

[inferred] Keep the port experimental. Named records and forwarding
are convenient. Four interchangeable integers, `high` values of zero
and one, numeric action tags and repeated wrapping operators are
less clear than the Rust enum. Try named states and a shared midpoint
helper before considering syntax changes. No new language RFC follows
from this caller. For optimization, profile the first fit and the
record handoff together. Trying the penultimate break first can
change probes, budget behavior and non-monotone results. It would
need its own comparison against the same change in Rust.

[inferred] Keep shipping Rust. For a future replacement test require
the upper bound on paired elapsed-time change to be at or below zero
on every primary workload against both optimized equivalent and
shipping Rust, with repeat noise controlled and both link layouts
tested. The descriptive intervals above do not establish parity.
Next examine cached line metrics for simple left-to-right text in
`lines/paint/fast.rs` while Rust retains shaping and buffer ownership.

## Line geometry

[observed] At Exact3 `c412b1a3`, the walker, cached paint and full
paint each converted the same measurements to 1/64 px units. [K now
owns those decisions](../examples/line_break/geometry.lsrk.in), plus
alignment, retained hanging space and the initial expansion share
for justified lines. The [Rust integration](../examples/line_break/geometry.patch)
passes scalars through a [small adapter](../examples/line_break/geometry.rs.in).
Rust still chooses fonts and runs, accumulates glyph advances, handles
shaping and bidirectional order, emits glyphs, owns all buffers and
controls scheduling. The experiment uses a copy of the real engine.
Shipping Exact3 remains on Rust.

[observed] Fit still allows one unit of excess. A fitting width rounds
up and then clamps to the truncated nonnegative offer. The painted
offer itself rounds to nearest with ties away from zero. Heights round
up. Baselines and origins truncate. K clamps before using the JS
integer conversion and compares the residual with half a unit to
avoid rounding a predecessor to a tie. It rejects undefined lengths
at conversion. A NaN width used only for a range fit comparison
remains distinct from a NaN width required in a painted box.

### Review and revision of the geometry port

[observed] [Astra](reviews/0038-geometry.astra.md),
[Fable](reviews/0038-geometry.fable.md) and
[Neon](reviews/0038-geometry.neon.md) independently reviewed the
same initial source, research and results. All recommended revision
and continued experimentation. Their numbers refer to `initial/` in
the local packet `Laser-Geometry.wEzm6w`. They did not review the
revised measurements below.

[observed] The first version used wrapping adjustments to round
the last unit. Ordinary checked addition and subtraction now certify
after separating integer guards from float comparisons and spelling
the lower bound as `n > -2147483648`. Negating the next integer
and comparing inclusively left an obligation open. The [guard
issue](../issues/20261214-geometry-guard-facts.md) includes four small
reproductions. See `results/guards` for the actual verifier responses.

[observed] The revised walker again converts uniform height and
baseline once, even if the prefix shortcut is never used. K returns
the integer width with the prefix decision. Rust still checks both
shaping edges before accepting it. Cached aligned lines now get the
unrounded pen and rounded geometry in one call. Left-aligned lines
that can accumulate width during emission still avoid premeasuring
glyphs. An exhaustive Rust match ties the terminal flag to the four
break kinds. See `results/relink/k-symbols.txt` for the linked calls.
The cached export still calls the paint export internally.

[inferred] Keep these local changes. The checked spelling is easier
to audit. Named return fields help, but the Rust side loses K argument
labels and can swap adjacent floats. It also handles both ABI status
and a geometry validity field. No new language RFC follows from this
port. Isolate the cost of integer conversion before proposing a
primitive. The proof examples identify a separate verifier limitation.

### Geometry tests and ownership

[observed] [Six direct tests](../examples/line_break/geometry_tests.rs.in)
exercise exact ties and adjacent doubles, saturation, undefined and
unused fields, all alignment modes, prefix exclusions and the raw
aligned pen. One test draws 65,536 bit tuples, skipping undefined
conversions. Another uses 8,192 independent sets of operands at each
half-unit and its two neighbors. Both K modes passed 159 active
release tests, with seven ignored in the ordinary run, plus 19,346
Unicode line-break cases separately. The example builds without the
Rust standard library. See `results/followup` and `results/expanded-example.log`.

[observed] Shipping, prior K, revised K, two matched Rust controls,
geometry alone in K and forced checks agreed on all 60 synthetic
offers and 240 scheduled runs, including glyphs, ranges and per-poll
budgets. They also agreed on 813 captured paragraph offers at three
widths. The debug run checked glyph baselines during emission.
`results/paths.csv` includes one-credit and shaper-free walks, unlike
the call replay. The main coverage run used uniform vertical metrics.
With two extra samples using different font metrics, the walker
also took the one-run branch once and the many-run branch ten times.
Heights, baselines and used widths agreed with paint on all 18 lines.
The complete ranges and block metrics matched shipping Rust in
both K modes. See `results/k-vertical-sites.txt` and `src/vertical.py`.

[observed] K takes no references here. No heap allocation occurred in
the isolated replay. Dropping jobs at selected poll counts returned
live requested bytes to baseline. The inline job stayed 1,568 bytes.
Allocation counts and peak requested heap matched prior K throughout.
Full preparation and layout retained the existing eight-byte peak
increase over shipping. The meter excludes stack and allocator overhead.
K object text grew from 10,644 to 12,476 bytes before linking.

[observed] All 191 portable safety sites passed. The ordinary build
elided 102 checks and the forced build emitted them. The module's
15 proved postconditions predate geometry. Floating-point equivalence,
the Rust adapter and native assembly remain outside those proofs.
See `results/k-verify.json` and `results/forced-build.json`.

### Timings for geometry

[observed] On Apple M5 Ultra each link layout ran 36 shuffled rounds
with adjacent rounds in reverse order. For the 18 paired means of
percentage change in elapsed time, report the median and ranks 5 and
14. Both endpoints must clear 3% and both absolute K repeat endpoints
in the same direction. The primary comparison used two layouts.
After review, a third link permuted symbols by hash. See `method.md`,
`results/noise.csv` for the primary results and `results/triples.csv`
for all three. Same-binary repeats do not capture link sensitivity.

[observed] Counts below are faster / open / slower over 12 inputs,
requiring separation in all three layouts. Walking reports shaped
ranges. Layout starts from prepared text. The last column includes
preparation and rendering. All use deterministic shapers.

| Subject against control | Walk | Layout | One credit per poll | Preparation and layout |
| --- | ---: | ---: | ---: | ---: |
| Integrated K against shipping | 5 / 7 / 0 | 0 / 10 / 2 | 0 / 6 / 6 | 1 / 10 / 1 |
| Integrated K against prior K | 0 / 12 / 0 | 0 / 10 / 2 | 0 / 9 / 3 | 0 / 12 / 0 |
| Integrated K against matched inline Rust | 0 / 11 / 1 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Integrated K against matched no-inline Rust | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Geometry alone in K against shipping | 0 / 11 / 1 | 0 / 10 / 2 | 0 / 10 / 2 | 0 / 11 / 1 |

[observed] The initial replay recorded 571 calls. The revised one
recorded 548, including 35 combined cached calls and 44 prefix
decisions. The two versions perform different work. In the revised
replay K took 31.8–51.1% longer than equivalent inline Rust across
the 12 inputs and three links. It lost three cases to no-inline Rust.
Shipping and prior replay columns repeat the inlinable reconstruction.
Count that comparison once. Only the integrated operations exercise
the original Rust call sites. The no-inline control can charge nested
Rust calls and does not isolate C calling overhead.

[observed] Against prior K, the original two-link walker regressions
on ordinary, centered and end-aligned text disappeared after revision.
Centered walking now took 33.4–34.7% less time than shipping across
links. Its change against prior K was +1.2% [−1.3, +2.3] on the
default link. Centered layout still took 4.1–5.2% longer than prior K.
One-credit single-character layout took 17.0–17.9% longer than
shipping. With only geometry in K, that gap was 4.9–5.8%. The third
link left the centered layout comparison with shipping open after
the first two showed a loss.

[observed] At 320 px on the 271-paragraph capture, prepared layout
changed by −5.1% [−8.2, −3.9] against shipping and +0.6% [−1.2, +2.3]
against prior K. Preparation plus walking changed by −10.6%
[−11.7, −9.8] and +0.1% [−1.5, +1.3] respectively. This supplementary
comparison used one link (`results/corpus/speed.md`).

[inferred] Keep the revised experiment and production Rust. The wins
over shipping appear inherited. Open comparisons do not establish
parity. For the next section examine cluster advances for cached
lines, preserving logical summation order in both directions. Measure
the cost of accessing glyph data before choosing its representation.
For the integrated optimization pass, prioritize repeated crossings
on short lines and the conversion code in the linked image.

## Cached glyphs

[observed] On Exact3 c412b1a3 the [K port](../examples/line_break/glyphs.lsrk.in)
computes the logical width of cached runs and places each glyph horizontally.
The [patch](../examples/line_break/glyphs.patch) uses both operations for
plain left-to-right and pure right-to-left lines. It also uses the first for
eligible walks that produce no glyphs. The shaper constructs the generated
20-byte row directly. Its field names remain the same, but the Rust type
now belongs to the generated crate. This experiment uses an isolated build.

[observed] Rust still proves eligibility, selects runs, maps clusters to
source ranges, owns storage, appends placed glyphs, schedules work and
runs the general painter. Runs over the u32 ABI limit fall back to that
painter. No test allocated a run of that size. The [adapter](../examples/line_break/glyphs.rs.in)
borrows immutable input and exclusive position scratch for one call.
No cast from a Rust-only struct is needed. No loans cross a yield.

### Summation and failure

[observed] Logical width visits RTL clusters in reverse storage order and
each cluster's advances in storage order. Placement walks in visual order.
Starting at 3.125, adding 2^60 and then subtracting it can leave a glyph
pen of zero. The next cluster starts at 3.125 because the cluster subtotal
is zero. The [tests](../examples/line_break/glyph_tests.rs.in) require this
distinction across 64-position cuts and reset the state at a run boundary
even for equal keys.

[observed] The first draft guarded the RTL loop with an unreachable exit.
Extracting the forward sum as `advance_group` lets Lean accept the shrinking
bound without that exit. The [original failure](../issues/20261214-preserve-a-shrinking-upper-bound-across.md)
remains open. The proof covers access bounds under the entry assumptions.
There is no proof of termination, numeric equivalence or machine code.

[observed] The position valid bit covers the requested output. A trailing
NaN can leave an undefined next pen. Converting it fails, as it does in
Rust. On failure the scratch prefix is unspecified and discarded. The
adapter panics on invalid output or an unexpected ABI error. Its length
checks exclude wrapper overflow. The generated error type also covers
bounds, arithmetic, division, contract, fuel, explicit failure and unknown
status. Neither export consumes a native fuel counter. The existing shaper
contract and disjoint input and output remain assumptions. The returned
cursor is internal state, unsafe to trust as an external checkpoint.

### Independent review and corrections

[observed] [Astra](reviews/0038-glyphs.astra.md), [Fable](reviews/0038-glyphs.fable.md)
and [Neon](reviews/0038-glyphs.neon.md) reviewed the same initial port,
two proposals, controls and results. All three supported continued
experimentation with revisions and retaining shipping Rust. The initial
measurements and exact input are in `initial` and `panel/glyphs.txt` in
`Laser-Glyphs.NwX8n8`. They precede the changes below.

[observed] The adapter now rejects exhaustion and incomplete consumption
in release. The two compiler trials cover [float widening](0038.002-float-widening.rfc.md)
and [record loans](0038.003-record-loans.rfc.md). Explicit widening reads
well. `SlabView` suggests an IBSL stride even on ordinary records and
`valid` plus a Rust `Result` splits error handling. The new diagnostics
name the unsupported parameter or field. A shared row eliminated the
need for a conversion buffer. We kept the existing type spelling and
an initialized scratch buffer. Exposing uninitialized output or promising
alias properties in generated C would require its own evidence.

[observed] Both K modes passed 167 active release tests plus 19,346
Unicode cases separately. The example built without the Rust standard
library. All seven configurations agreed on 60 synthetic offers, 240
schedules, and 813 offers over 271 captured paragraphs. A debug shaper
expanded clusters to as many as 131 glyphs. There were 666 calls
continuing a cluster and 18 RTL logical measurements across six inputs.
Layout and one-credit jobs agreed with Rust. After preparation another
test injected nonfinite advances into 45 cases. All three builds returned
identical lines on 23 and panicked on the same remaining 22. It compares
outcomes, not panic strings. See `results/long.log`, `results/nonfinite.log`,
`results/example.log` and `results/followup`.

[observed] Lean approved 202 of 202 portable safety sites. Ordinary and
forced builds elided and emitted 111 checks respectively. The 15 proved
postconditions predate this section. The isolated loops allocated no
heap. Job size stayed 1,568 bytes. Allocation counts and peak requested
bytes matched prior K. Full preparation and layout retained the previous
eight-byte peak increase over shipping. Selected cancellations returned
to baseline. Scratch includes 256 bytes plus cursor and slice state. The
meter excludes stack and allocator overhead. K object text on Arm64 grew
from 12,476 to 13,012 bytes. See `results/native` and `results/complete.md`.

### Cached glyph measurements

[observed] On Apple M5 Ultra the revised comparison crossed 8 and 129
glyphs, both directions, and distinct, triple and single-cluster groupings.
It times both logical and visual work on preexisting input and output.
The initial sample confounded all three factors. Only integrated
operations time the original shipping code. The section now also uses
a separate Rust control with the original indexed logical loop. Relative
to that reconstruction K lost nine cases and won all three long RTL
cases by 7.1–24.6% over the two links. Against the inline Rust control
using `chunk_by` it won two and lost six. Full table in `results/noise.csv`.
The mapping from row names to inputs is in `method.md`.

[observed] Counts are faster / open / slower across 12 text inputs.
The previous two-link rule applies. Both ranks 5 and 14 of 18 paired
means of elapsed percentage changes must clear 3% and both absolute
K repeat endpoints in the same direction on each link. Each link used
36 shuffled rounds with adjacent orders reversed. These descriptive
ranges have no multiple-comparison adjustment.

| Integrated K against | Walk | Prepared layout | One credit per poll | Prepare and lay out |
| --- | ---: | ---: | ---: | ---: |
| Shipping Rust | 5 / 7 / 0 | 0 / 6 / 6 | 0 / 5 / 7 | 1 / 7 / 4 |
| Prior K | 0 / 12 / 0 | 0 / 6 / 6 | 0 / 6 / 6 | 0 / 11 / 1 |
| Matched inline Rust | 0 / 12 / 0 | 0 / 7 / 5 | 0 / 10 / 2 | 0 / 12 / 0 |
| Matched no-inline Rust | 0 / 12 / 0 | 0 / 10 / 2 | 0 / 12 / 0 | 0 / 12 / 0 |

[observed] Centered layout took 15.8–16.2% longer than prior K. Using
inline Rust inside the new adapter also cost 6.7–7.1% against prior K.
K cost another 8.9–9.5% against that inline version. See `results/pairs.csv`.
On the single-link capture at 320 px, prepared layout changed by +0.6%
[−1.2, +3.2] against shipping and +5.9% [+4.3, +6.8] against prior K.
At 96 px the changes were +8.0% [+7.0, +9.1] and +6.7% [+4.2, +7.2].
See `results/corpus/speed.md`. The shared host was not isolated.

[inferred] Keep the revised experiments. Keep Rust in production.
The prior port accounts for the visible walk gains. The adapter and
the kernel both contribute to layout losses. Open comparisons cannot
establish parity. For the next port, bring the source ranges together
with cluster grouping so that Rust need not rediscover boundaries.
Measure short-run overhead, stack usage and cross-language inlining
in the integrated optimization pass. Decide compatibility of the
generated Rust type before considering adoption.

## Cached source ranges

[observed] In the isolated port of Exact3 c412b1a3, the
[replacement](../examples/line_break/ranges.patch) removes both
cluster walks from the host's cached painter. The
[K pass](../examples/line_break/glyphs.lsrk.in) returns each visual
position and the original source byte range of its group. This applies
to plain LTR and pure RTL cached lines. Rust still selects runs, prepares
metrics, schedules work, appends the final records and handles the
general painter. Exact3 still ships Rust.

### Source contract

[observed] In Exact3, `ShapeRequest::accepts_glyph` in
`layout/api/src/shaper.rs` requires ordered keys on character boundaries.
`CachedRun::glyph_range` in `text/engine/src/shaping.rs` clips that order
to the selected interval. `check_simple_ltr` establishes a single
direction and complete run coverage. A cluster runs from its key to
the next greater key or the clipped end. In RTL the higher key is the
previous visual group. Leading scalars before the first logical key
belong to no group. Within a group all glyphs share one pair.

[observed] The empty map asserts identity. K can then use byte boundaries
directly. Otherwise `Flow` lends one generated eight-byte row per scalar
in the segment. The first call counts UTF-8 leading bytes before trusting
the row count. An ASCII map uses byte offsets, a multibyte map advances
a scalar index. The first row's start and the last row's end are
independent. They can be discontinuous or reversed. The low and high
halves of one u64 carry them back unchanged. There is no table copy.

[observed] The [adapter](../examples/line_break/glyphs.rs.in) holds
a private cursor for the duration of one append. Every call borrows
unchanged rows, text and sources and two exclusive initialized arrays.
Rust validates the returned status and consumed count before reading
a window. Failure can leave a scratch prefix. A failure panics with
the vector still local to the unpublished line. No loan crosses a yield.
A paragraph or run outside the u32 size limit goes to the general
painter. These limits were inspected and were not exercised by allocating
a paragraph of that size.

### Independent review and corrections

[observed] [Astra](reviews/0038-ranges.astra.md),
[Fable](reviews/0038-ranges.fable.md) and [Neon](reviews/0038-ranges.neon.md)
independently reviewed the draft, code and first measurements in
`Laser-Ranges.8Acny9/panel/ranges.txt`. All three opposed adoption.
Their comments and the `initial` results predate the following changes.

[observed] The initial export could accept a forged first cursor and
an oversized source table for `éa`. The first window now rejects an
initial stop or cell boundary other than zero, and a nonempty table
whose length differs from the scalar count. Both counterexamples and
a short table are in the [tests](../examples/line_break/glyph_tests.rs.in).
The Rust control applies the same checks. This adds a scan only when
a map exists. A cursor with positive progress remains forgeable over
the raw ABI. The public fields cannot establish which inputs it came
from. Only the adapter's own unmodified continuation on the same run
is supported. Valid UTF-8, character-aligned endpoints and shaper
validation remain host responsibilities.

[observed] Lean approved 224 of 224 portable sites under the entry
assumptions. The native builds omitted or forced 128 checks. The 15
proved postconditions predate this section. These results do not prove
source semantics, cursor provenance, termination, floating equivalence
or native behavior. The host keeps its consumption checks.

[observed] Both K configurations passed 167 active release tests plus
19,346 Unicode cases. The example built without the Rust standard
library. All seven configurations agreed on 60 synthetic offers, 240
schedules and three widths of 271 captured paragraphs. The independent
oracle finds the next greater key across the entire run for each glyph.
It checks all 256 subsets of eight cells in clipped ASCII and multibyte
runs, with identity and explicit sources in both directions.

[observed] Further debug comparisons used up to 131 copies per key,
nonuniform source shifts, collapsed whitespace, skipped keys, reordered
endpoints and alternating fallback faces. All 82 jobs matched Rust on
every line and the sequence of 24,688 pending, 2,560 line and 82 end
events including one-credit budget accounting. The alternating-face
case included 4,466 empty RTL and 15,524 empty LTR run visits. These
are visits across layouts and schedules. In 45 additional tests with
nonfinite advances injected after preparation all builds under test
matched Rust's output or panic, including 22 panics. See `results/trace.log`,
`results/*-trace.gz` and `results/nonfinite.log`.

### Authoring and scope

[observed] Sharing the existing generated record layout removed the
need for a cast or conversion buffer. A helper that advances an index
bounded by the current byte offset certified more easily than adding
two independently counted lengths. Nine positional arguments, packing
two endpoints by hand and interpreting an undifferentiated invalid bit
remain awkward. The run object gives the Rust caller named fields.

[inferred] Keep this section experimental. An opaque continuation is
a prerequisite for exposing resumption to arbitrary callers. Within
this adapter it stays local. Before extending the language, compare
separate u32 columns and reuse scratch per line. Defer an RFC for
direct writes into uninitialized record storage. It would need a
checked initialized prefix and a clear rule for failure and cleanup.
The existing record loans suffice for the input tables.

### Scheduling and memory

[observed] A window bounds output to 64 glyphs. Looking for the next
cluster and counting mapped scalars can each exceed that many input
steps. In the separate release stress probe, four polls sufficed for
one character at every size tried. Adding 65,535 zero-advance glyphs
raised the K median slowest poll from 125 ns to 179 µs. The largest
measured K poll at that size took 184 µs. See `results/*-latency.txt`.
This sequential probe leaves worst-case latency and relative speed open.

[observed] The section used no heap. Job size remained 1,568 bytes.
Allocation counts and peak requested bytes matched prior K, including
an eight-byte increase over shipping on full preparation and layout.
The allocator probe returned to baseline on the tested cancellations.
Stack scratch grew from 256 to 768 source-level bytes plus state.
On the second Arm64 link, the render function reserved 2,144 bytes
in shipping Rust, 2,560 in prior K and 2,624 here. The new K function
reserves another 144 bytes. These are individual prologues from
`results/frames.txt`. Peak usage of the full call chain is unknown. K object text grew from 13,012 to 16,044 bytes.

### Comparison after revision

[observed] The original study and post-review rerun used the same
Apple M5 Ultra and paired protocol. For the synthetic cases, each of
two links used 36 shuffled rounds with adjacent orders reversed.
Ranks 5 and 14 of 18 paired means must clear 3% and both absolute
same-binary repeat endpoints on both links in the same direction.
These are descriptive ranges without multiplicity adjustment.
The table counts faster / open / slower across twelve workloads.
The equivalent Rust controls replace only the visual operation.
They share the adapter, K logical measurement and integrated K stages.

| Compared with K | Visual section | Walk | Layout | One credit | Prepare and lay out |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shipping Rust | — | 5 / 7 / 0 | 0 / 7 / 5 | 0 / 6 / 6 | 1 / 10 / 1 |
| Prior K | — | 0 / 12 / 0 | 1 / 11 / 0 | 2 / 9 / 1 | 0 / 12 / 0 |
| Matched inline Rust | 2 / 3 / 7 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Matched out-of-line Rust | 4 / 2 / 6 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |

[observed] In the first study four prepared layouts improved against
prior K. Only end alignment cleared the rule in the revised run
(4.7–5.3% less time). The one-credit single-character case regressed
4.4–5.7% against prior K. Single-character prepared layout took
28.1–29.2% longer than shipping. Walk gains predate this pass. The
section entries for ship and prior in the raw files are reconstructions
with the same algorithm as matched inline Rust. The differences among
them illustrate sensitivity to the surrounding binary.

[observed] On one link the additional Rust control wrote the entire
output columns without windowing. K took 55–61% longer on short
identity inputs and 11–13% less time on long mapped multibyte inputs.
Those multibyte cases have an unusually long final cluster. The same
supplement measured forced checks. Omitting checks saved 47–62% on
explicit maps but the long identity comparisons were unresolved.
The section omits initialization and final vector construction.
See `results/direct/speed.md` and `method.md` in the packet.

[observed] Prepared layout on the 271-paragraph capture used one
link. These are paired changes in elapsed time. Negative means faster.

| Width | K time | Against shipping | Against prior K | Against inline Rust |
| --- | ---: | ---: | ---: | ---: |
| 96 px | 2.335 ms | +5.3% [+4.1, +6.5] | −2.6% [−3.8, −1.0] | +2.8% [+1.6, +3.6] |
| 320 px | 1.297 ms | −2.9% [−3.7, −2.0] | −5.1% [−7.2, −3.5] | +3.8% [+2.2, +5.2] |
| 768 px | 0.914 ms | −5.9% [−7.5, −3.5] | −7.0% [−9.0, −3.1] | +4.6% [+1.9, +7.5] |

[inferred] Keep Rust in production. These were shared-host trials.
The integrated comparison includes earlier improvements and cannot
attribute the wider-line wins to K code generation. The inline Rust
version of the same algorithm had a lower median at all three widths.
For adoption require an upper paired estimate at or below zero against
both optimized Rust and shipping for each primary workload across
links with stable repeats and confirmation on isolated hardware.
An open result is insufficient. During integrated optimization,
measure reusing line scratch, moving source validation to preparation
with an immutable table and specializing the identity case. Include
cache memory and apply equivalent improvements to Rust. The next
port can tackle general glyph emission, including justification,
discretionary hyphens and the budget per step.

## General glyph emission

[observed] In Exact3 `c412b1a3`, `text/engine/src/lines/paint.rs` has a
general painter alongside the cached one. The [K functions](../examples/line_break/emission.lsrk.in)
now position glyphs within a shaped cell, correct the final advance,
compute the gap, snap the two justification widths separately and clip
the preceding source at a displayed soft hyphen. Rust still selects
the cells, runs the shaper, lays out boxes, decides which edges to
correct, owns the vectors and publishes the line. This port runs in
a separate copy of the engine. Shipping Exact3 is unchanged.

[observed] The [adapter](../examples/line_break/emission.rs.in) lends
K at most 16 glyphs from one owning iterator and a disjoint initialized
array of positions. Both loans expire before the adapter consumes
the prefix. Each glyph costs one step within a 128-step charge,
including the first step already taken by the [caller](../examples/line_break/emission.patch).
Exhaustion costs another step, even after the last glyph. The pen
advances by original widths. The gap uses the rounded origin and
the advance actually stored as f32. A corrected width of 16,777,217
fixed units exposes a one-unit difference. This led to the
[explicit narrowing operation](0038.004-float-narrowing.rfc.md).

### Review of placement and rounding

[observed] [Astra](reviews/0038-emission.astra.md),
[Fable](reviews/0038-emission.fable.md) and
[Neon](reviews/0038-emission.neon.md) independently recommended
revisions before keeping this experiment. Their shared draft and
the following reruns are in `Laser-Emission.2x3evF`. The initial
description of walk coverage was wrong.

- [observed] The sole constructor of `Phase::EmitGlyphs` branches
  directly to `Phase::Emit` for an empty slot. The new gap starts at
  zero and is overwritten on the last glyph of every nonempty slot.
  In `src/tail.sh`, inserting a glyphless cell after a correction,
  including pauses between those cells, gave identical outputs.
- [observed] An invalid result makes the private positions unusable.
  The caller checks it before publishing any of that prefix. A lone
  NaN advance can still be stored if no conversion of its end is
  required. The flag describes the required coordinate conversions.
  In a scratch build we injected bad widths after measuring, including
  NaN then one more glyph in the same cell. Across 2,048 runs, shipping,
  normal and forced agreed on poll counts, spent credits, complete lines
  and failures. All 256 trailing NaN cases without a next range finished.
  All 512 followed by a tab and text failed, as did 512 with a second
  glyph in the same slot. One credit can fund many steps. At a credit
  boundary K cannot inspect the next glyph early. Private partial state
  during a panic can differ. Resuming a panicked job is untested.
- [observed] `src/cuts.sh` cancelled 144 jobs per build inside a
  17-glyph cell. Eight paused after glyph 16 and eight after glyph 17
  before exhaustion. Credit accounting and release of requested heap
  bytes agreed with shipping. Separate traces on 102 jobs agreed on
  27,892 pending events, 2,756 lines and 102 ends. A shaper emitting
  up to 129 glyphs per key exercised 26,118 calls for 350,544 glyphs,
  including 2,454 nonfinal batches cut short by the remaining charge.
- [observed] With leading width −1, share 0.1 and count 10, fusing
  multiply and add could change the ceiling by 1/64 px. The new
  [test](../examples/line_break/emission_tests.rs.in) passes in both
  directions. Both AArch64 objects have separate `fmul` and `fadd`.
  The compiler tests also reproduced and fixed a discrepancy in
  Pilot arithmetic reported by Fable. See RFC 0038.004.
- [observed] Normal K and forced K passed 173 active release tests
  each, plus 19,346 Unicode line break cases. Seven implementations
  agreed on 60 synthetic offers at four schedules each and 271
  captured paragraphs at three widths. The normal build also passed
  without the Rust standard library. Lean approved 234 of 234
  portable sites. The two native configurations omitted or emitted
  all 133 checks. The 15 existing proved postconditions cover none
  of the three new functions. Neither floating equivalence nor
  the machine code is proved.

### Measured general painter costs

[observed] `results/coverage.csv` counts calls on an instrumented
replay. Six of twelve synthetic workloads invoked general placement
even on walk. Preserved spaces invoked it 96 times, with 46 expansions
and 12 snapped endings. At 96, 320 and 768 px the captured layouts
used 2,252, 2,384 and 2,535 general calls alongside 34,793, 37,015 and
37,698 cached glyphs. Walk and the capture's prepare-and-walk operation
made the same general calls. **Every general call on these inputs
had just one glyph.** This is a count for these shapers and texts.
It does not establish a production distribution.

[observed] The table counts faster / unresolved / slower workloads
for K on a shared M5 Ultra. Each link has 36 rounds grouped as 18
adjacent pairs with reversed order. For a separation both ranks
5 and 14 of the paired time changes must clear 3% and the absolute
repeat bounds in the same direction at both links. See `method.md`,
`results/complete.md` and `results/noise.csv`. The section covers
positions and final arithmetic at 1, 8, 17 and 129 glyphs with three
correction modes. It excludes record construction and uses reconstructed
Rust for shipping and prior, so only matched comparisons are shown.
The other columns use the named text inputs.

| Compared with K | Visual section | Walk | Layout | One credit | Prepare and lay out |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shipping Rust | — | 5 / 4 / 3 | 0 / 2 / 10 | 0 / 3 / 9 | 1 / 7 / 4 |
| Prior K | — | 0 / 11 / 1 | 0 / 11 / 1 | 0 / 12 / 0 | 0 / 12 / 0 |
| Matched inline Rust | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Matched out-of-line Rust | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |

[observed] Against prior K, preserved spaces slowed down by 6.6% and
5.4% on prepared layout at the two links. Walk slowed by 6.2% and 6.9%
on the same text. Replacing the new K functions with Rust inside the
same adapter did not separate any integrated comparison. In isolation,
even the out-of-line Rust loop beat K on every case. K took 53% to 222%
more time than a separate single-link Rust loop over the whole slot.
Link order alone
changed comparisons between controls with identical section source.
These results do not isolate the cost of the ABI.

[observed] Prepared layout of 271 paragraphs, single link. Brackets
show paired ranks 5 and 14 of 18. Negative means faster.

| Width | K time | Against shipping | Against prior K | Against inline Rust |
| --- | ---: | ---: | ---: | ---: |
| 96 px | 2.330 ms | +6.6% [+5.1, +7.2] | +0.7% [−0.3, +1.6] | +0.4% [−0.2, +1.4] |
| 320 px | 1.291 ms | −1.9% [−2.9, −0.6] | +0.6% [−1.0, +1.3] | +0.2% [−1.7, +1.3] |
| 768 px | 0.905 ms | −4.9% [−6.8, −1.6] | +1.6% [−0.9, +2.3] | +0.2% [−1.5, +2.4] |

[observed] Job size remained 1,568 bytes. Allocation counts and
requested heap peaks matched prior K. Preparing and laying out used
eight more peak bytes than shipping. The K section used no heap. The
adapter uses 64 bytes of position scratch. At the alternate link,
the render prologues reserved 2,144 bytes in shipping, 2,624 in prior K
and 2,704 here. The separate step function reserved 736 bytes. These
individual frames do not measure peak stack use. K object text grew
from 16,044 to 16,792 bytes. A spaced 65,536-glyph cell took 1,028
polls in all three versions. Sequential timings in `results/*-latency.txt`
are a stress check only.

[inferred] **Keep this as a correctness baseline. Keep shipping Rust.**
The wider captured lines are faster than shipping, but there is no
evidence the new section produced those gains. Require the upper paired
estimate at or below zero against both equivalent optimized Rust and
shipping on each primary workload, across links with stable repeats
and confirmation on isolated hardware.

[inferred] The next port should cover the surrounding `start_emit`
calculations for text ranges, hanging spaces and pen transitions.
That would let us measure one K call over several cells instead of
repeated crossings for one glyph. Keep the original order of additions
and expiry of each loan before a yield. Compare a single-glyph path,
saturating conversion costs and direct record construction with the
same improvements in Rust during integrated optimization. The positional
doubles and flags are easy to swap, and the result mixes continuation
and completion. Prefer named correction fields and one fixed-unit
conversion at the wider boundary. Defer new language syntax and
changes to ownership or the ABI until we test that boundary.

## Visual cells

[observed] The previous port called K once per glyph on the general
painting path of the captured layouts. Exact3 c412b1a3 still computed
each cell's geometry in `PaintJob::start_emit`. The [caller patch](../examples/line_break/cells.patch)
now passes up to eight cells in visual order to [K](../examples/line_break/cells.lsrk.in).
K places the baseline and horizontal origin, tracks hanging bounds,
computes text ranges and advances the pen. It also places single
glyphs when the same credit can pay for the cell, glyph and iterator
exhaustion. More complex cells and short budgets end the batch after
one cell step. The [Rust adapter](../examples/line_break/cells.rs.in)
supplies alignment, visual order, edges, expansion and shape data.
It owns the vectors, publishes the records, traverses boxes and
schedules the remaining glyphs. The cached painter bypasses this loop.

### Review and revisions

[observed] [Astra](reviews/0038-cells.astra.md),
[Fable](reviews/0038-cells.fable.md) and [Neon](reviews/0038-cells.neon.md)
independently reviewed the first implementation, its measurements
and a proposed change to clipping. All three requested revisions.
Their timings apply to the first version. The results below follow
the changes and a new run on the same shared M5 Ultra.

* The original blanket exclusion for a displayed soft hyphen increased
  layout time. Both paths now clip a merged cluster with the same
  source operation. The chosen end comes from `flow.byte(i + 1)`,
  so there is a predecessor. The hyphen layout went from 124 batches
  and 111 separate glyph calls to 30 and six. It still makes 111
  clipping calls. Time fell 7.5% and 5.7% against the previous K port
  in the two links. The shipping comparison remains open.
* Gathering uses a local cursor for justification lookahead. The
  adapter checks validity before committing that cursor, spending
  additional steps or removing a glyph. A rejected window may leave
  a partial scratch prefix. Three exclusive output loans and one
  read-only input loan end before publication. A forced-check probe
  rejected all six overlaps and accepted the disjoint control.
  Discard a job after a panic. This is no general rollback guarantee.
* Both paths share `corrected_advance`. The gap uses the stored
  single-precision advance and the next pen uses the measured width.
  Keep default IEEE rounding and separate operations. Equal hanging
  bounds can differ internally in the sign of zero. Their only output,
  `Line`'s truncated layout units, maps either zero to the same value.
  No claim of bitwise identity for internal scratch follows.

### Evidence

[observed] The [tests](../examples/line_break/cells_tests.rs.in)
cover 480 budget cuts at 7, 8 and 9 cells before plain, tab, empty,
two-glyph and boxed tails. The one-step reference checks that
`find_ends` stays inactive during emission. Comparisons include
cursor, phase, remaining work, pen, pending glyphs and published
records. Another test rejects a bad second row before consuming the
first. Artificial shaped clusters cover both visual directions,
discontinuous sources, visible and hidden discretionary breaks and
a justification edge at cell eight. One-credit traces matched on
102 jobs. The cancellation probe stopped 144 jobs. Across 2,048
injections after shaping the three builds agreed, including 1,024
panics. These probes do not exhaust floating-point inputs or allocator
event orders.

[observed] Seven release builds agreed on 60 synthetic offers with
240 schedules, 271 captured paragraphs at each of three widths and
12 extra spaced layouts including nested boxes and atomic inlines.
Normal and forced K each passed 181 tests plus 19,346 Unicode cases.
Lean approved 247 portable safety sites across 63 K functions.
Native builds omitted or forced all 138 checks. The 15 existing
postconditions do not prove this placement algorithm. Generated
machine code remains outside certification.

### Cost of visual placement

[observed] The counts are faster / unresolved / slower for K across
12 cases. For each link, use ranks 5 and 14 of 18 paired block means
from 36 rounds. Both links must clear 3% and the repeat bounds in the
same direction. Repeats run the same binary. Build variation, shared
host noise and multiple comparisons limit interpretation.

[observed] The section measures pregathered batches of 1, 2, 4 or
8 cells. Input advances are fixed, correcting the original method
description. Origins vary. Cases include a final snap or text range,
and exclude gathering, clipping and publication. The shipping and
prior section entries use the inline reconstruction, so count that
comparison only once. Integrated rows run the actual engines. The
matched Rust versions replace only `place_cells` in the new adapter.

| Compared with K | Visual section | Walk | Layout | One credit | Prepare and lay out |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shipping Rust | — | 8 / 4 / 0 | 1 / 5 / 6 | 0 / 6 / 6 | 1 / 8 / 3 |
| Prior K | — | 6 / 6 / 0 | 6 / 6 / 0 | 5 / 7 / 0 | 3 / 9 / 0 |
| Matched inline Rust | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Matched out-of-line Rust | 0 / 3 / 9 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |

[observed] All six layouts that enter the new path improved over
prior K by 7.5–15.4% on the default link and 5.7–13.9% on the other.
The same six improved over the single-cell K control. Justified layout
beat shipping by 5.2% and 7.5%. The other five were unresolved against
shipping. All six losses use the cached painter. K lost every section
comparison with inline Rust even though no integrated comparison
with that control separated.

[observed] Captured layouts at 96, 320 and 768 pixels replaced
2,252, 2,384 and 2,535 general glyph calls with 641, 611 and 617
placement batches plus 1, 26 and 34 glyph calls. This excludes
clipping, snapping and cached calls. Paired layout medians against
shipping were +7.3%, −2.2% and −7.7%, respectively. Against prior K
they were about 0%, −1.2% and −3.1%. These and the extra spaced
layouts have one link only. The latter ranged from −9.5% to +9.1%
against shipping. Fewer calls explain only part of total time.

[observed] No section heap traffic. Job size stayed at 1,568 bytes.
Measured heap calls and peak requested bytes matched prior K.
Peak during preparation plus layout remained eight bytes above
shipping. Native text grew from 16,792 to 18,000 bytes. In the
alternate link `step_batch` grew from a 736 to a 1,472 byte frame.
The K entry has a separate 96 byte frame. These are individual
frames. Peak stack remains unmeasured.

### Authoring and disposition

[observed] The record loan and float narrowing from the previous
two trials worked. A 96 byte row still carries six integer flags.
Three output lengths must agree and the caller initializes eight
rows for even one cell. K again rejected `else if`, as in
[the release queue](0035-exact3-release-port.research.md#what-to-change).
Here validation makes the text, ordinary empty and completed glyph
updates exclusive. The text test must precede the empty case when
a text range has no glyphs.

[inferred] Keep the revised port experimental. All three reviewers
suggested a conditional chain. Defer new syntax here. A single
ordered mode for the three outcomes could remove the overlapping
predicates in either language. Check that representation first.
Likewise, measure gathering, fixed-unit conversion and publication
separately before proposing a new intrinsic or slice contract.
A smaller common row, batching plain empty cells, and computing
hyphen metadata once per line are candidates for the integrated
optimization pass. Retain the bounds, ownership and rounding checks.

[inferred] Continue the port into the remaining box and piece work.
Keep Rust in production. The parity rule still requires the upper
paired estimate at or below zero on each primary workload against
shipping and optimized matched Rust at both links, with stable
repeats and confirmation on isolated hardware. The local evidence
packet `Laser-Cells.bFeIfa` includes the source, tests, measurements,
review input and rebuild commands.

## Inline boxes

[observed] At Exact3 c412b1a3, `PaintJob::step` visited a nested
inline's ancestors one at a time. The [patched painter](../examples/line_break/boxes.patch)
now asks [K](../examples/line_break/boxes.lsrk.in) for the rectangles,
fragment operations and outer interval of up to eight ancestors.
The [adapter](../examples/line_break/boxes.rs.in) reads one piece
key per ancestor when gathering the path. It reuses those keys to
place the borders and retrieve descendants. Rust retains the tree,
alignment, per-piece vectors, leaf handling, sorting and publication.
Culled leaf updates can still perform another lookup.

[observed] The border includes a descendant's margins but excludes
its own. Rounding the decoration and margin together changes answers.
The tests include a left coordinate of 2⁵³ with decoration −1 and
margin +1. The border rounds to 2⁵³ and the parent sees 2⁵³ − 1.
An opening placeholder splits a left-to-right fragment before the
cell. In reverse order a fragment can extend through the cell and
close immediately after it. Culled and hidden rows still contribute
to the outer interval.

### Ownership and scheduling

[observed] `itemize.rs` pushes a box with the previously active box as
parent. Indices decrease on ascent. `Pieces::observe` gives each box a
distinct member. Thus gathering an ancestor's previous visual position
before applying a child's fragment update reads the same value.
Visual indices start at one. Zero means no contiguous successor.
Debug checks cover these assumptions, positive budget and completion
of the end scan. The adapter lends immutable rows and three separate
mutable columns. After the loans expire, it commits the returned
interval and applies each row in order, without yielding or reading
that final interval as an intermediate state. The caller already
charged one step. Debit one more for each additional ancestor. A
longer path resumes at the next parent.

[observed] [Arithmetic tests](../examples/line_break/boxes_tests.rs.in)
cover all 32 fact combinations, both directions, visible and hidden
cells, all split sizes through 32, extreme coordinates and invalid
lengths. The forced C entry rejected six overlapping slice pairs and
accepted a disjoint call. The generated Rust wrapper creates independent
return storage. Raw callers must keep every mutable range disjoint,
including the return record. The forced checks cover slice pairs only.
The ordinary build omits those checks.

[observed] [A scheduler test](../examples/line_break/boxes_steps.rs.in)
varies the first credit at depth 25. A separate comparison ran the
original Rust, previous K, new K and forced K with depths 1, 2, 7–9,
15–17, 25 and 32. Both directions, alternating culled boxes, per-cell
and per-piece alignment lookups and cuts after each possible initial
ancestor count produced identical traces over 1,136 trials. These
include 1,472 interruptions inside the traversal, with bitwise interval
endpoints, next box, pending leaf and work counters. Completed lines
also matched. Dropping a job at each of 49 observed one-credit stops
inside box traversal recovered the requested Rust heap on all four
builds. This does not cover every intermediate field or allocator.

[observed] Nine builds matched over 60 offers, 240 schedules and
6,613 published inline rectangles. The revised example passed 185
release tests plus 19,346 Unicode cases. Both normal and forced
builds passed the final 136 library tests and rebuilt the timed
executable text identically after the test and debug additions.
Lean approved 251 portable safety sites. The two builds omitted or
retained 142 checks respectively. The 15 existing postconditions
do not prove the fold or the generated machine code.

### Review and comparisons

[observed] [Astra](reviews/0038-boxes.astra.md),
[Fable](reviews/0038-boxes.fable.md) and
[Neon](reviews/0038-boxes.neon.md) reviewed the same draft and
preliminary data independently. All recommended retaining Rust.
The first comparison used predictable synthetic flags and ran
during compilation. Discard its performance conclusions. In response,
add the independent traces, forced cut tests, debug assertions,
rounding counterexample and cancellation checks above. Replace the
synthetic section with a replay of actual path inputs and add two
optimized Rust controls.

[observed] The primary layouts exercised 5,894 ancestor visits in
1,176 calls. Of these, 161 calls contained one row and 338 contained
eight. The section replays all calls for each input including the
actual visibility, direction, margins and adjacency. It excludes
gathering and publication. The 271 captured paragraphs at three
widths never entered this loop. They are regression controls only.

[observed] Counts are faster / unresolved / slower for K out of 12
boxed workloads on a shared M5 Ultra. For each link use ranks 5 and
14 of 18 paired block means over 36 rounds. Both bounds must clear
3% and both absolute repeat bounds in the same direction at both
symbol orders. Repeats use the same executable. This does not remove
build variation or adjust for multiple comparisons.

| Compared with K | Section | Walk | Layout | One credit | Prepare and lay out |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shipping Rust | — | 0 / 4 / 8 | 0 / 1 / 11 | 0 / 1 / 11 | 0 / 3 / 9 |
| Prior K | — | 0 / 11 / 1 | 0 / 10 / 2 | 0 / 10 / 2 | 0 / 12 / 0 |
| Prior with one Rust lookup | — | 0 / 8 / 4 | 0 / 7 / 5 | 0 / 8 / 4 | 0 / 10 / 2 |
| Inline Rust | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Out-of-line Rust | 0 / 0 / 12 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Rust with the same C ABI | 0 / 5 / 7 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| K with one ancestor per call | 11 / 1 / 0 | 1 / 11 / 0 | 1 / 10 / 1 | 0 / 12 / 0 | 0 / 12 / 0 |

[observed] Prior with one lookup changes only Rust's repeated piece
lookup in the old loop. The three matched implementations use the
new gather and publication code. The ABI control uses a separately
compiled Rust object and the generated wrapper with the entry symbol
changed. K took 15–94% longer than inline Rust in the default-link
section. The single-box and nested layouts regressed against prior K
by 11.6% and 5.1% at the first link and 11.0% and 9.5% at the second.
Batching beat one-at-a-time K on the eight-deep layout but lost on
the single-box case.

[observed] The replay made no heap allocations. Across the primary
cases K matched prior job size (1,568 bytes), allocation counts and
peak requested bytes. Full preparation plus layout still peaked
eight bytes above shipping. Native object text grew from 18,000 to
18,880 bytes. The alternate-link `step_batch` frame grew from 1,472
to 1,792 bytes. These are individual frames, not peak stack usage.

### Authoring and decision

[inferred] Keep this as an experiment and retain Rust in production.
ABI overhead alone cannot explain the losses. Check the code for the
short common path and the cost of packing, then measure more of the
box walk in K with one dense set of members per line. Keep the stable
keys, separate rounding, exclusive edits and exact budget charges.
Require the existing parity rule before adoption on every primary
workload, including isolated confirmation.

[inferred] Natural record inputs worked well. Copying bit assignments
between languages and coordinating three output lengths remain awkward.
The two masks reuse values with different meanings. Exhaustive action
tests help detect drift. Defer new syntax, write-only memory and new
ABI types until a larger port tells us which of these temporary columns
survive. The local `Laser-Boxes.x36hn8` packet includes the review,
raw comparisons, source, disassembly and rebuild commands.

## Line-local box paths

[observed] The [previous loop](#inline-boxes) asked Rust to gather
the same ancestors on every cell. In Exact3 c412b1a3 the new
[patch](../examples/line_break/paths.patch) caches each cell's
innermost member when observing the line. The attachment pass
resolves parent links once discovery finishes. The map remains
for those two passes. [K](../examples/line_break/boxes.lsrk.in)
follows the links, applies decorations and margins in order, decides
which rectangles to extend, and edits their adjacency directly.
Rust retains allocation, alignment, culled runs, glyphs and final
publication. This runs in the experimental text engine only.

[observed] In the pinned itemizer
(`text/engine/src/itemize.rs`, lines 384–387), the active parent
already exists when the child is pushed. On the line, a child can
be discovered first. Check strict descent in paragraph indices,
never in discovery order. At most 2³²−1 members fit per line. One
more fails on observation before inserting that member. A real table
that large was not allocated. The [tests](../examples/line_break/boxes_tests.rs.in)
cover the key limit directly. An instrumented observer exercised a
reduced limit. No equivalent bound on stock Rust was established.

### Publication and review

[observed] [Astra](reviews/0038-paths.astra.md),
[Fable](reviews/0038-paths.fable.md) and
[Neon](reviews/0038-paths.neon.md) independently reviewed the
same draft, source and preliminary measurements. All retained Rust
and flagged partial mutation across unwinding. The first adapter
relied on callers discarding the job. The revised adapter invalidates
the cursor before K edits adjacency and restores it only after all
returned rows have been applied or the phase advances. The next
paid step on an interrupted path fails. Always discard a failed job.

[observed] The [adapter](../examples/line_break/boxes.rs.in) limits
a call to eight steps, checks the returned count, and charges one
per visited member. Each step may inspect its parent's index even
across a window boundary. This lookahead does not advance the cursor
past the charged rows. No slice survives a suspension. Debug builds
also check the cached context and returned key chain.

[observed] In ordinary and forced builds, tests injected a bad link after
each prefix of length zero through seven, then separately panicked after
each of eight placements. Zero credit made no progress and two paid
retries refused every failed job. All 49 cancellation points returned
tracked live bytes to entry on drop. The forced entry rejected all
15 pairs of overlapping slices and accepted abutting and empty
slices. The walk rejects zero output capacity. The raw caller still
owes distinct return storage. The generated safe wrapper supplies it.

[observed] The K build passed 186 release tests with seven ignored.
The separate full Unicode line-break test passed 19,346
cases. Shipping Rust, prior K and both current builds matched on
1,136 interrupted walks including 1,472 pauses inside boxes. Another
32 branching inputs exercised shared ancestors, continuations,
mixed directions, empty boxes and irregular budgets. Ten builds
agreed on the primary dumps over 60 width settings and 240 schedules.
Lean approved 256 portable safety sites. The ordinary and forced
builds respectively omitted and retained 147 checks. The existing
15 proved postconditions do not establish traversal, adjacency,
budget equivalence or machine-code correctness.

### Dense table costs

[observed] The section replays 5,894 visits in 1,176 calls over
twelve layouts. This includes resetting adjacency from captured
input on each call, excludes building the table and applying the
results, and allocates nothing. The 271 captured paragraphs bypass
this path. They serve only as regression controls. Discard the
preliminary timings taken during compilation.

[observed] Counts below are faster / unresolved / slower for K.
Use 36 rounds per link on a shared M5 Ultra, reversing arm order
on alternate rounds. Require ranks 5 and 14 of 18 paired means to
clear 3% and both absolute repeat bounds in the same direction
at both default and reverse symbol order. Same-binary repeats miss
build variation. These short samples target about 1.8 ms. No
multiple-comparison adjustment or isolated confirmation.

| Compared with K | Section | Walk | Layout | One credit | Prepare and lay out |
| --- | ---: | ---: | ---: | ---: | ---: |
| Shipping Rust | — | 0 / 3 / 9 | 0 / 4 / 8 | 0 / 4 / 8 | 0 / 8 / 4 |
| Prior K | — | 1 / 11 / 0 | 1 / 11 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Earlier Rust loop with one lookup | — | 0 / 11 / 1 | 0 / 11 / 1 | 0 / 10 / 2 | 0 / 12 / 0 |
| Inline Rust | 0 / 4 / 8 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Out-of-line Rust | 0 / 5 / 7 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Rust through the same ABI | 0 / 7 / 5 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 12 / 0 |
| Rust publishing directly | — | 0 / 12 / 0 | 0 / 12 / 0 | 0 / 11 / 1 | 0 / 12 / 0 |
| K with one ancestor per call | 11 / 1 / 0 | 9 / 3 / 0 | 8 / 4 / 0 | 8 / 4 / 0 | 4 / 8 / 0 |

[observed] All but shipping Rust retain earlier K stages. The
direct publication control walks the same table in optimized Rust
without the four output arrays. It still uses the observation map.
K lost to it on the nested one-credit case by 4.6% and 4.9%.
Unresolved comparisons do not establish parity.

[observed] Only the culled layout clearly improved over prior K.
Elapsed time fell 6.3% (paired bounds 5.2–8.8%) and 8.5% (5.7–11.4%).
It still took 9.7% and 8.9% longer than shipping. The single-box
case took 19.8% and 18.3% longer than shipping. The preliminary
hyphen regression against prior K did not resolve on retest.

[observed] LineJob grew from 1,568 to 1,616 bytes. The two new
vectors added 2–192 allocation calls per layout. Peak requested
heap changed by −48 to +416 bytes against prior K. Including
preparation it was −40 to +424 bytes against shipping. Object text
shrank from 18,880 to 18,572 bytes. The alternate-link step_batch
frame shrank from 1,792 to 1,776 bytes. This measures one frame.

### Authoring and next step

[inferred] Keep the port experimental and Rust in production.
A record per box and explicit edits worked well. Fourteen positional
arguments make it too easy to transpose a cell and a visual position.
Five mutable slices, three missing-value encodings and duplicated
action bits complicate review. The split tests exercise every action
against Rust constants. Prefer the existing shared word generator
for stable flags. Keep writable record rows outside the current
[read-only trial](0038.003-record-loans.rfc.md). Defer changes to
syntax, key types and ABI until we know which outputs survive.

[inferred] Move the remaining box work in coherent units. When
optimizing the subsystem, reuse the two tables across lines, compare
with Rust using the same storage, and test validating links on
attachment. Removing per-hop guards needs evidence that links
remain valid for the entire borrow. A better isolated loop alone
cannot justify replacement. Require parity on every primary input.
The local packet `Laser-Paths.TmLhQ4` includes the review, patch,
paired measurements, disassembly, traces and reproduction steps.

## Publishing inline rectangles

[observed] In Exact3 `c412b1a3` the paint job emits at most one
`PlacedInline` per `EmitPieces` step. [K](../examples/line_break/rectangles.lsrk.in)
now computes the next position, physical edges, style, baseline,
truncated coordinates and saturating width. It handles child extents,
atomic overrides, missing atomics and suppression of removed empty
members. The [Rust adapter](../examples/line_break/boxes_rect.rs.in)
owns the vectors and classifies the candidate. It stable-sorts runs,
looks up the first matching atomic by full node key and restores the
identities in the output. Child references in the set and sort now
use line-local indices. The indices and cursor survive suspension
between steps. The single borrowed row expires within the call.

### Review and corrections

[observed] [Astra](reviews/0038-rectangles.astra.md),
[Fable](reviews/0038-rectangles.fable.md) and
[Neon](reviews/0038-rectangles.neon.md) independently reviewed
the same proposal and preliminary measurements. All recommended
keeping shipping Rust. The following checks and timings supersede
the preview. The local packet `Laser-Rectangles.7g4x0W` includes
the shared input, generated harness, traces and scripts.

* [observed] The parent position selects the next run. The child's
  fragment number selects the edges. They never differed in the
  primary layouts. A further 64 branching inputs exercised 122 visits
  where they differed and 24 empty visits, counting both synchronous
  and scheduled calls. Output and credits matched. The
  [adapter tests](../examples/line_break/boxes_rect_tests.rs.in)
  also force different final ordinals, duplicate children, stable
  ties, vector growth, missing atomic generations, invalid NaNs and
  adjacent representable values at unit and saturation thresholds.
* [observed] Prior Rust skips a removed, culled member with no runs
  unconditionally. K rejects such a member with multiple fragments.
  In the reachable state, [walk_boxes](../examples/line_break/boxes.lsrk.in)
  sets PAINT only for a non-culled member. [Placement](../examples/line_break/boxes.rs.in)
  returns before updating fragments if that bit is clear. The new
  debug assertion and test check this invariant. The argument assumes
  stable box metadata. The malformed state still differs.
* [observed] Removing recursion preserves the charge for skipping.
  One credit can still include arbitrarily many skips, a sort and an
  atomic scan. For 32,768 synthetic skips before, between, after or
  without outputs, the four medians of 35 calls to `Pieces::next`
  were 172–176 µs for K and 358–371 µs for prior publication.
  These stress tests ran alongside builds. They expose latency risk
  and give no worst-case bound.
* [observed] In 1,408 differential trials, 47,546 publication steps
  including terminal checks matched on the last output, length and
  credits. Each step appends at most one rectangle. Nine cancellation
  points matched. Nine builds agreed on dumps for 60 width choices
  and 240 schedules. The revised release suite passed 193 tests with
  seven ignored, plus all 19,346 pinned line-break rows separately.
  Ordinary and forced builds each passed 144 library tests. The
  compiler approved 261 of 261 portable Lean safety sites, with 149
  runtime checks in forced mode. This leaves the ABI, the host
  invariant and equivalence to Rust outside the proof.

### Cost of publication

[observed] The final benchmark consumes every returned record and
replays only the 1,137 recorded layout calls (733 own, 211 text,
184 child, nine atomic). Timings exclude host preparation for that
isolated section. The range walk can also publish through the shaped
fallback in `text/engine/src/lines/walk.rs`. None of the 271 captured
paragraphs exercised publication. They serve as regression controls.

[observed] On the shared M5 Ultra, 36 rounds per link order formed
18 reversed-order pairs. Ranks five and fourteen had to clear both
3% and the same-binary repeat spread in the same direction for both
links. The full table in `results/complete.md` and `results/noise.csv`
gives paired uncertainty. The rule cannot resolve small changes.
There is no multiple-comparison correction.

| Comparison | Slower | Unresolved | Faster |
| --- | ---: | ---: | ---: |
| Rectangle replay vs inline Rust | 12 | 0 | 0 |
| Rectangle replay vs Rust behind the same ABI | 12 | 0 | 0 |
| Layout vs previous mixed engine | 0 | 12 | 0 |
| Layout vs shipping Rust | 9 | 3 | 0 |
| One-credit layout vs shipping Rust | 9 | 3 | 0 |
| Preparation plus layout vs shipping Rust | 2 | 10 | 0 |

[observed] Default-link medians for the isolated operation took
33–74% longer than inline Rust and 17–44% longer than Rust behind
the same ABI. On the nine slower layouts the cumulative gap to
shipping Rust was 8.8–20.4%. Neither the dense-key-only control nor
restoring map lookups established a layout difference from K.
The measurements cannot attribute the overall gap to this step.

[observed] The new port adds no measured allocations or peak heap
over the prior engine. `LineJob` remains 1,616 bytes against 1,568
in shipping Rust. Layout still makes 2–192 additional allocations
with a peak requested-byte change of −48 to +416. The K object text
grew from 18,572 to 19,164 bytes. The alternate-link `step_batch`
frame fell from 1,776 to 1,728 bytes. This is one frame only.

### Authoring and decision

[observed] Named fields and a shared tag list made the two ordinals
easier to distinguish. The original wrapping successor obscured the
ordering guard. Lean failed on `position + as_u64(1)` and succeeded
with ordinary `position + 1`. Both final linked text sections match
the timed versions byte for byte. The matched Rust control still
uses numeric tags. The packet checks the list it assumes.

[inferred] Keep this as an experimental port. Defer new syntax and
ABI changes. Profile the 104-byte input and 48-byte return alongside
the host's classification and sorting. Test moving repeated work
out of the per-rectangle call or batching it while preserving credits.
Give optimized Rust the same treatment. Retain shipping Rust until
each primary comparison establishes at least parity.

## Observing inline boxes

[observed] At Exact3 `c412b1a3` the line visits each cell's enclosing
boxes in visual order. [K](../examples/line_break/observe.lsrk.in)
now chooses the first and last cells with content, whether all the
observed space was removed, the physical sides of surviving edges
and which box opens here. It handles clipped lines, bidirectional
text, a forced break with cancelling end decoration and margin,
and the exception for a collapsed single space.

[observed] The [adapter](../examples/line_break/boxes_observe.rs.in)
gathers up to eight ancestors, innermost first. Rust owns the storage,
looks up paragraph indices and installs the results. On first visiting
a parent it records the parent's line key on its child. Later visits
can follow that link. The attachment pass still applies advances in
member order. Across a yield the suspended cursor holds the last child
key and next paragraph index. The slot keeps the innermost member and
the outermost opening seen so far. The [scheduler patch](../examples/line_break/observation.patch)
charges one step per ancestor. The wrapper returns both loans before
any vector can grow. A failed check can leave scratch partially written.
A panic installing updates poisons the cursor. Drop the job. This does
not roll back the insertions.

[observed] The source of strict parent order is `itemize_steps` in
`text/engine/src/itemize.rs`. Starts, including continuations, take
the current length as their key and push with the existing active
parent. Ends restore that earlier parent. Rust checks the link even
at a window boundary. K checks decreasing indices within the window.
The proof of safety assumes the host supplies valid, stable box data.

### Findings after review

[observed] [Astra](reviews/0038-observe.astra.md),
[Fable](reviews/0038-observe.fable.md) and [Neon](reviews/0038-observe.neon.md)
reviewed the same draft and preview independently. All advised against
adoption. `Laser-Observation.SF0vIK` preserves that input and the
following evidence collected before and after review.

* [observed] Across 1,408 trials, shipping Rust, prior mixed, K and
  forced K matched at 9,848 observation and 1,760 attachment stops,
  including normalized opening indices, member state and advances.
  The original trace omitted cached links. New [window tests](../examples/line_break/boxes_steps.rs.in)
  check completed links, pending child, innermost slot, shared parent,
  outermost opening followed by nine culled ancestors, credit totals
  and replay of an entire eight-row window. The [decision tests](../examples/line_break/boxes_observe_tests.rs.in)
  compare 32,768 rows to a separate Rust model and exercise invalid
  order, lengths and cell bounds.
* [observed] Dropping 59 paused jobs restored requested heap. In scratch
  builds, failures after the map insertion, after each vector push,
  at each installation position and at each bad internal link prevented
  resumption. Dropping the interrupted jobs restored measured heap.
  The forced ABI rejected two input/output overlaps and accepted
  adjacent storage. Raw return storage must be separate in both modes.
* [observed] The full debug suite caught the same assertion failure
  on the preceding port. A test-only helper skipped `find_ends`.
  It now mirrors the scheduler. The assertion remains. Final ordinary
  and forced library runs passed 149 tests. The release suite passed
  198, with seven ignored and the 19,346 pinned line-break rows run
  separately. Ten builds matched dumps at 60 widths and 240 schedules.
  Lean approved all 264 portable safety sites. Forced mode retained
  152 runtime checks. These results leave native equivalence and the
  host's ownership obligations outside the proof.

### Where the time goes

[observed] The 12 primary layouts made 1,180 calls for 5,894 visits.
4,411 visits followed a cached link. 736 visits created members.
The primary inputs never triggered removal. Another 64 branching
cases exercised 480 removed visits. Eight further timed layouts
cover 276 removed visits. The one- and three-space variants in each
pair reached the same observation counts after text processing.
The 271 captured paragraphs made no observation calls.

[observed] On a shared M5 Ultra, each link order used 36 rounds in
18 reversed-order pairs. Ranks five and fourteen of paired percent
changes had to clear both 3% and the same-binary repeat spread in
both links. The first run resolved only two layout regressions
against shipping. A second layout-only run used longer samples
(about 6 ms instead of 1.8 ms) and fewer variants. The table gives
the first run for isolated replay and the second for layout.
`results/noise.csv` and `results/focus/noise.csv` give both sets of
intervals. No multiple-comparison adjustment. Treat unresolved as
unknown. For parity require the upper time-change bound at or below
zero on every primary workload and confirmation in isolation.

| K vs control | Faster | Unresolved | Slower |
| --- | ---: | ---: | ---: |
| Replay vs inline Rust on the same rows | 0 | 0 | 12 |
| Replay vs Rust behind the same ABI | 0 | 0 | 12 |
| Layout vs shipping Rust | 0 | 1 | 11 |
| Layout vs previous mixed engine | 0 | 12 | 0 |
| Layout vs K visiting one row at a time | 9 | 3 | 0 |
| Layout vs K looking up every parent | 0 | 12 | 0 |
| Layout vs direct Rust with cached links | 0 | 7 | 5 |

[observed] The packet contains the generated harness for each build,
the shared captures and the linked call targets. The isolated replay
excludes gathering and installing rows. On the deep layout K took
12.2% longer than direct Rust with the same links (paired ranks
+7.7% to +15.3%), and 12.8% less time than one-row K (−14.5% to
−11.0%). The alternate link agreed on direction. The cache alone
did not establish a win. The full mixed engine took 8.4–24.5%
longer on the 11 slower layouts under default linking. Neither run
isolates this new step as the cause of the cumulative gap.

[observed] Job size, allocation counts and peak requested heap matched
the preceding port. Against shipping Rust, the job is still 1,616 vs
1,568 bytes. Layout makes 2–192 additional allocations. Peak requested
heap changes by −48 to +416 bytes. Native object text grew from 19,164
to 19,940 bytes. The alternate-link `step_batch` frame fell from 1,728
to 1,712 bytes. K's callee saves another 64 bytes. These are individual
frames. The eight input rows alone occupy 320 bytes before optimization.

### Authoring and disposition

[observed] Binding `stop` before testing and subtracting one allowed
Lean to prove the predecessor safe. Naming `index` and `begin` as
well left both native objects and both timed executable text sections
unchanged. The shared [constants](../examples/line_break/boxes_observe_words.rs.in)
generate both languages' flags. The typed row is readable, though the
packed flags and four positional booleans still require cross-checking.
Checked addition after explicit widening to i64 failed certification.
The existing exact floating-point sum test already compiles to signed
widening and integer comparison on this Arm64 build.

[inferred] Keep the port experimental and shipping Rust in place.
No new syntax or ABI proposal. For integrated optimization, give K
stable box data and writable member columns so it can follow parents
and apply state changes directly. Measure the extra storage and setup
against direct Rust. The current tests make both within-window and
cross-window behavior observable.

## Revisiting inline boxes

[observed] In the [preceding port](#observing-inline-boxes), Rust
assembled 40 bytes for every ancestor on every cell before K could
decide what changed. The [new loop](../examples/line_break/revisit.lsrk.in)
borrows the existing line table directly. Of 5,894 visits on twelve
layouts, 4,973 took this path in 766 calls. Total observation calls
fell from 1,180 to 951. First visits, forced breaks and members without
content still use the full rules. The 271 captured plain paragraphs
made no observation calls and provide no evidence for this optimization.

### State across pauses

[observed] Once content is present it stays present, removal stays
false and the first cell is fixed. For an ordinary cell only the visual
end and the outermost opening can change. Opening means the box begins
at this cell or began before the line and this is the line's first cell.
Culled boxes never open. During observation the [adapter](../examples/line_break/boxes_observe.rs.in)
stores that opening position in `last` or MAX while inactive. Valid
content lies in a nonempty cell range below MAX. The future adjacency
column holds the actual visual end. [Attachment](../examples/line_break/boxes.rs.in)
moves each end back once and clears the corresponding adjacency entry
before painting. No new storage or reduced index width.

[observed] Only the exact paragraph parent is installed, including
when a child and its parent fall in different calls. Debug builds
check that relationship on the traversed links. K checks range and
descending paragraph indices, including the last paid link. That check
alone cannot identify a skipped ancestor. A missing link or an inactive
parent ends the prefix. The scheduler retains the paragraph continuation
and charges one step per visited member. A zero count is always a
failure for this caller. No mutable borrow survives suspension.
Interrupted observation or attachment invalidates the job. Partial
updates stay private and must be discarded.

### What the review changed

[observed] [Astra](reviews/0038-revisit.astra.md),
[Fable](reviews/0038-revisit.fable.md) and
[Neon](reviews/0038-revisit.neon.md) independently reviewed the same
draft, implementation and preliminary timings. All advised holding
adoption. The `Laser-Revisit.9Ruh3G` packet includes that input,
the initial run and the revised measurements.

* [observed] Added the attachment cursor guard and tested interruptions
  after either edge update. Injected bad links after zero through seven
  direct visits. Retries failed and dropping the jobs restored measured
  heap. Compared 59 cancellation points. Added [tests](../examples/line_break/boxes_observe_tests.rs.in)
  for skipped ancestors, the partial write before refusal, missing
  links, inactive parents and openings at the 128-step boundary.
* [observed] Extended the differential run to depths 127, 128, 129,
  255 and 257 with selected cuts, retaining every cut at the original
  depths. Shipping Rust, the previous mixed engine, K and forced K
  agreed on 1,616 trials with 11,800 observation stops, 2,080
  attachment stops and 732,704 normalized member records. Another 64
  branching cases covered 480 removed visits. Nine builds matched
  output at 60 width offers and 240 schedules.
* [observed] Both K modes passed 153 debug library tests and 201
  release tests. Seven ignored in the ordinary run. The 19,346
  line-break cases passed separately. Forced K refused two overlaps
  between nodes and ends and accepted adjacent storage. A raw caller
  still owes valid, aligned slices and a separate result slot.
* [observed] Lean already used equal slice lengths. Removing the
  duplicate bound check left all 268 portable sites approved and the
  normal object byte-identical. Forced code shrank by 104 text bytes
  and retains 156 runtime checks. No proof of native equivalence,
  parent identity, mutable contents or host ownership.

### Comparing the same amount of work

[observed] The revised run added direct Rust with the same 128-step
ceiling, retained direct Rust capped at eight and calibrated against
the median across implementations. The two matched Rust loops use
the same columns as K, either inline or behind the generated ABI.
Only those two are controls for isolated replay. Replay uses the 766
captured direct calls with preallocated outputs. The empty layout has
none. Integrated timings include cold visits, allocation and Rust work.

[observed] Shared M5 Ultra, two link orders, 36 rounds per link in
18 reversed-order pairs. Layout samples targeted 6 ms. Replay,
one-unit scheduling and preparation plus layout targeted 2 ms.
Ranks five and fourteen of paired time changes must clear both 3%
and the same-binary repeat spread in both links for a direction.
No multiple-comparison correction. See `results/noise.csv` for
both links and `results/complete.md` for memory and timings.

| K vs control | Faster | Unresolved | Slower |
| --- | ---: | ---: | ---: |
| Direct replay vs inline Rust | 0 | 2 | 9 |
| Direct replay vs Rust through the same ABI | 0 | 10 | 1 |
| Layout vs preceding mixed engine | 5 | 7 | 0 |
| Layout vs shipping Rust | 1 | 3 | 8 |
| Layout vs matched inline Rust | 0 | 12 | 0 |
| Layout vs direct Rust with up to 128 visits | 0 | 12 | 0 |
| One-unit scheduling vs shipping Rust | 1 | 5 | 6 |
| Preparation plus layout vs shipping Rust | 0 | 9 | 3 |

[observed] With deeply nested boxes, layout took 11.1% less time than
shipping Rust (paired ranks −11.9% to −9.0%). The alternate link gave
−10.6% (−14.1% to −8.6%). Against direct Rust with the same ceiling
the medians were +0.8% and −0.5%. The comparison including preparation
was unresolved. The eight slower layouts took 6.4–20.5% more time
than shipping Rust under default linking. Empty took 7.6% more even
though it never enters the new loop. It was unresolved against the
previous mixed version. Neither limiting K to eight visits nor changing
the Rust control's window established a difference in layout.

[observed] The job stayed at 1,616 bytes. Allocation counts and peak
requested heap matched the previous port. Shipping Rust uses 1,568
bytes per job and made 2–192 fewer allocations. Peak requested heap
changed by −48 to +416 bytes. Native object text grew by 436 bytes
to 20,376. The alternate-link scheduler frame grew from 1,712 to
1,728 bytes. The isolated replay allocated nothing.

### Decision after revisiting

[inferred] Keep direct traversal in the experimental engine. The
strongest result supports changing how the data moves. Matching Rust
can use that idea too. These comparisons cannot isolate the benefit
of adding cached links alone to shipping Rust. Keep Rust in production.
Adoption requires an upper time-change bound at or below zero on each
primary workload and confirmation in isolation.

[inferred] The short K loop and named result were straightforward.
Tracking one column across two phases in the host took more care.
A dedicated mutable record column would add another ownership problem.
There is one caller and no recovery from a failed prefix, so retain
one failure result. Defer new syntax, proof machinery, storage and
ABI changes. The next useful comparisons are the fixed costs common
to short layouts and letting K process several cells per borrow when
all their members are already known. Keep the suspension tests and
the direct Rust controls for either change.

## Ordering bidirectional lines

[observed] The [port](../examples/line_break/order.lsrk.in) now does
the per-line level reset and visual reordering for the painter and
public paragraph query at Exact3 c412b1a3. Rust resolves the paragraph,
owns the job, stages class predicates, shapes glyphs and publishes the
result. The [adapter](../examples/line_break/order.rs.in) keeps the
original walker for lengths above u32::MAX and uses relative offsets
for shorter lines even when the line starts beyond that limit.

[observed] One u64 per cell holds a level plus one in the high half,
in reverse logical order. Zero denotes removal. The low halves first
hold the raw input and then hold the permutation in visual order.
Uniform LTR without a hyphen needs no table. Rust lends a state row
and exclusive words for at most 128 steps. No loan spans a pause.
A refused call can leave partial writes. The caller poisons the
continuation before borrowing and panics on refusal. Discard the
unpublished job. A corrupted state is outside the supported interface.

### A shared ordering error

[observed] [Astra](reviews/0038-order.astra.md) and
[Fable](reviews/0038-order.fable.md) found a case the shipping oracle
also got wrong. Surround `AB` with 63 right-to-left embeddings and
their closing controls. Resolve at base zero, then take just the two
letters. [UAX #9 I2](https://www.unicode.org/reports/tr9/#I2) raises
their levels from 125 to 126. Neither is odd, so
[L2](https://www.unicode.org/reports/tr9/#L2) should leave the order
alone. Both initial walkers used 126 for the absence of any odd level.
They reversed the pair. ICU 79.1 returned positions 63 and 64.

[observed] Reserve 127 instead in both experimental walkers. K, forced,
matched Rust, the separate Rust object and the single-step variant
now agree with ICU. This is an intentional departure from shipping
Rust. The standalone `exact3-level-126.patch` in `Laser-Order.s0KUqf`
applies to the pinned Rust source alone. It passed the engine suite
and both full bidi suites separately. Shipping sources are unchanged.

### Tests and verification

[observed] In the same packet, `results/followup/{k,forced}-tests.log`,
`results/max.log`, `results/budget.gz` and `results/dumps` record the
corrected tests. Both builds passed 208 release tests with seven
ignored, 160 debug library tests and separate Unicode 18 runs covering
19,346 line breaks, 91,707 character cases and 490,846 class rows
under 770,241 paragraph modes. The [order tests](../examples/line_break/order_tests.rs.in)
compare intermediate phases and work at 371,512 original transitions
per schedule across 1,024 cases. After review one schedule always
allows one step and the other varies the cuts. A first-cell regression
pins the earlier seek-state discrepancy. The wide fallback is also
exercised at a small length. No multi-billion-cell allocation was tested.

[observed] The seven builds matched complete recorded outputs at
60 width offers and 240 schedules on the twelve primary inputs.
The 1,616 box trials compare the restored logical endpoints across
representations. The host refusal test injects an inconsistent gather
cursor, observes a partial write and rejects a retry. Forced checks
reject ten overlapping state and word windows. The generated safe
Rust wrapper creates a fresh return slot. Raw C callers must supply
disjoint output storage themselves. Neither forced entry checks that
slot. Normal entries rely on the host for input separation too.

[observed] Lean approved 309/309 sites in the assembled K module,
up from 268. The normal build elided 197 checks and the forced build
retained all 197. These are safety results. The 15 existing proved
postconditions do not establish the visual permutation, host behavior
or native-code correctness.

### Measurements after correction

[observed] See `results/complete.md`, `results/noise.csv` and
`results/consumed.md`. Release builds ran on an M5 Ultra. Each link
uses 18 reversed pairs per input. A direction requires ranks 5 and
14 of the paired time deltas to clear the larger of 3% and the
repeat-K spread at those ranks, on both links. Open results give
no parity evidence. These are related inputs with a deterministic
shaper and repeated text across several box configurations.

| K time against control | Faster | Open | Slower |
|---|---:|---:|---:|
| Build painter table vs shipping Rust | 12 | 0 | 0 |
| Build painter table vs matched Rust | 0 | 9 | 3 |
| Build painter table vs matched Rust across ABI | 11 | 1 | 0 |
| Public vectors vs shipping Rust | 6 | 5 | 1 |
| Prepared layout vs shipping Rust | 1 | 5 | 6 |
| Prepared layout vs previous mixed port | 0 | 12 | 0 |
| One public budget unit per poll vs shipping Rust | 1 | 6 | 5 |
| Preparation and layout vs shipping Rust | 1 | 9 | 2 |

[observed] Table construction and drop took 18–76% less time on
the default link than the shipping two-vector implementation. A
separate single-link replay also consumed the indices and levels.
Its medians were 18–80% lower. Rust using the same storage and
batching beat K on all three identity-only construction cases by
the decision rule. K took 28–33% longer there. The ABI comparison
uses a separate Rust object with its own bounds behavior. Both
objects have out-of-line calls. The normal K entry has no dynamic
overlap check. Those differences prevent isolating a compiler gain.

[observed] Public queries expand the packed table into two vectors.
On the hyphen input that added 49 allocation calls and took 17.6%
and 17.7% longer than shipping across the two links. Public peak
requested heap increased by up to 96 bytes. Prepared layout saved
1–49 allocation calls and 12–120 peak bytes against the previous
port. Against shipping the range was two fewer to 143 extra calls
and 152 fewer to 392 extra peak bytes. The job stayed 1,616 bytes
against 1,568 shipping. Native K object text rose from 20,376 to
21,624 bytes. Prepared deep layout saved 9–12% against shipping.
Six regressions ranged from 8% to 17% across links.

[observed] All three reviewers, including [Neon](reviews/0038-order.neon.md),
questioned the one-unit result. One public paint charge pays for
128 internal steps. In the RTL trace a poll with one unit reaches
ordering with 36 steps left, spends 12 resetting and 24 reordering.
The next poll resumes with 128. All three integrated schedules
use 264 calls for 3,207 order steps across 129 lines. Limiting each
K call to one step instead lost all twelve table comparisons to
batched K. Neither measurement establishes worst-case poll latency.
No primary case used the eager compact-hyphen path. Synthetic first
steps including construction and drop grew from 0.033 µs at 64 cells
to 4.14 µs at 65,536. Reading the full synthetic result took K roughly
20% longer than matched Rust. The eager initialization is still linear.

### Decision

[inferred] Keep this port experimental. Leave Rust in production.
The compact representation and batching are portable advantages.
The next performance work should target repeated allocation on public
queries, then identity dispatch and the reset-to-gather crossing.
Measure boxless text and long lines before changing defaults. A job
restart after partial writes would need its own credit and ownership
accounting. Retain explicit failure for now.

[inferred] Named fields and explicit borrowed storage made resumes
readable. Keeping loop proofs alive through different exits was the
hardest authoring issue. The [continue trial](0038.005-continue-bounds.rfc.md)
did not justify changing the compiler. Preserve the nested solution
and separate K functions for now. Continue porting with these gaps
recorded.

## Isolating run sequences

[observed] The [K resolver](../examples/line_break/sequence.lsrk.in)
now runs inside Exact3's paragraph resolver, before the earlier line
ordering port. It resolves weak classes, bracket pairs, neutrals and
implicit level increments (W1–W7, N0–N2 and I1–I2). The
[host](../examples/line_break/sequence.rs.in) still decodes text, owns
paragraph arrays and gathers and scatters the sequence. Explicit
embedding levels, isolate matching, construction of the run lists and
publication of restart checkpoints remain Rust. This is a partial
experimental port of `text/engine/src/bidi.rs` and its `sequence.rs`
at Exact3 c412b1a3.

### Storage and suspension

[observed] Each list has unique scalar indices in sequence order.
The caller removes explicit formatting and BN cells, preserves the
original class or overrides it with L/R, and computes the ending
direction from a level. A K call borrows one state record and a
separate mutable array. The result slot must be disjoint too.
A word holds class, original mark, bracket flags, canonical scalar
and level parity. The high half initially links unmatched openers
backward using one-based indices. A match replaces that link with
a strictly forward zero-based closer. The 64th unmatched opener
cancels all pairs and ends the scan. A run of terminators or
neutrals records its decision at its head. A later charged pass
expands it. The output pass reuses the words for class and increment.

[observed] The four exports share one cursor. Synchronous batches
allow 4,096 transitions. Scheduled work yields just before each
256th charge, with no K borrow across a suspension. Rust charges
the pair before visiting preceding cells. K visits those cells
first. The tests establish equal total charge, polls and remaining
credit on the inputs below. Intermediate cursor states can differ.
Only resume a successful call with the same array. Cancellation or
failure discards the entire unfinished paragraph. The private
class and level arrays can already contain a scattered prefix.

### What review changed

[observed] [Astra](reviews/0038-sequence.astra.md),
[Fable](reviews/0038-sequence.fable.md) and
[Neon](reviews/0038-sequence.neon.md) independently reviewed the
initial implementation, timings, draft and candidate rewrite. They
all deferred replacement and asked for stronger boundary tests.
The adapter now falls back to the old resolver for synthetic end
classes outside L/R as well as invalid initial strong classes and
lists above u32 length. The private interface still requires valid
indices and classes. A forged bracket with an arbitrary terminator
class violates that contract. All 130 bracket characters in the
pinned tables have class ON. The generator checks all 23 numeric
class values before emitting the constants.

[observed] The [differential tests](../examples/line_break/sequence_tests.rs.in)
match 2,048 generated sparse sequences including overrides and
1,020,504 individual transitions. Directed cases disable overrides
at depths 62, 63 and 64 and inspect the surviving pair, charge and
closing class. They cover canonical brackets, combining marks after
both endpoints, isolate starts, both edges with every class, long
runs and all 256 initial credits. The targeted cancellation case
checks 22 cuts, including two with partial writes. An injected host
failure after scattering started left no published result. Public
resolution returned to its starting requested heap after every
drop point on all twelve measured inputs. Twenty malformed calls
per build returned a failed step, including a partially written
output. All four forced exports rejected six overlaps each and
accepted adjacent storage. These are sampled misuse tests. The raw
return pointer remains a caller obligation.

[observed] Both ordinary and forced builds passed 214 release tests
each, with seven ignored in the regular run, then the three full
conformance tests (19,346 line rows, 91,707 bidi character cases
and 490,846 bidi rows across 770,241 paragraph modes). Both passed
166 debug tests. The ordinary no_std library built. The assembled
module has 76 verified functions, 398 of 398 Lean-approved sites
and 15 proved postconditions, unchanged in count from the previous
port for postconditions. The ordinary build elided all 249 checks
and the forced build emitted all 249. These checks do not prove
the Unicode algorithm, adapter, FFI or machine code.

[observed] The hardest K authoring problems were tracking the
resume state, packing unrelated fields and certifying a bounded
depth increment. The helper `seq_push` kept the proof local.
The [conditional chain trial](0038.006-conditional-chains.rfc.md)
removed six nested alternatives and two levels of maximum source
indentation. Keep the tested spelling. Generated objects match
the nested version byte for byte in both modes.

### Measuring the resolver

[observed] The local packet `Laser-Sequence.hRdBA3` contains
the reviewed input, first results and revised implementation.
`results/complete.md` and `results/noise.csv` give paired timings
and uncertainty for every input. The second run includes forced
checks and the revised edge fallback. Section restores preallocated
arrays and replays the actual sequences from the shipping resolver,
including gathering and scattering. Public resolution includes
checkpoints. Scheduled resolution runs through all pauses. Full
includes preparation and layout with the deterministic shaper.
All seven implementations agree on the saved output dumps including
60 widths and 240 paint schedules.

[observed] On Apple M5 Ultra each of two link orders uses 18
randomized pairs with reversed order. Compare the median paired
percentage time change and ranks 5 and 14. Both intervals must
clear the larger of 3% and the absolute endpoints of the same-binary
control on their own link. Open results leave parity unresolved.

| K compared with | Faster | Open | Slower |
|---|---:|---:|---:|
| Section vs shipping Rust | 9 | 0 | 3 |
| Section vs packed Rust in the same adapter | 0 | 0 | 12 |
| Section vs packed Rust via the same ABI | 0 | 1 | 11 |
| Section vs forced-check K | 0 | 12 | 0 |
| Public resolution vs shipping | 8 | 2 | 2 |
| Scheduled resolution vs shipping | 9 | 1 | 2 |
| Preparation vs shipping | 1 | 10 | 1 |
| Preparation and layout vs shipping | 7 | 5 | 0 |
| Preparation and layout vs previous port | 0 | 12 | 0 |

[observed] The initial comparison had eight section wins, one
open and the same three regressions. On the default link in the
rerun, short text took 56% longer, isolates 29% longer and chain
32% longer than shipping Rust. The article took 19% less time.
The default-link section medians took 21–41% longer than packed
Rust with inlining available. The Rust controls use the same data
layout and charging but omit some defensive checks on forged states.
They measure a practical alternative for valid inputs. A comparison
with precisely matched defensive branches remains open. Forcing
checks in K did not resolve any timing difference on either side
of the final decision rule. Separate test runs may have overlapped
early default-link samples.

[observed] The resolution future grew from 1,056 to 1,432 bytes.
Section allocations changed by −7 to zero. Peak requested heap
changed by −264 to +12,992 bytes. The eight-byte words replace a
byte per class plus a variable stack and map. The section peak can
grow eightfold for bracket-free input. These are requested bytes
above entry, excluding prebuilt inputs, stack and allocator overhead.

### Decision on sequences

[inferred] Keep the experiment and continue porting. Leave Rust in
production. The two full-layout comparisons give no reason to credit
the latest change for gains from earlier ports. The packed algorithm
helps, but the equivalent Rust results rule out a general speed claim.

[observed] A separate instrumented build counted 388 K calls for
97 sequences across 480 scalars in the chain, with a median of one
paid transition per call. The 2,016-scalar article used six calls.
Forcing just one transition per call lost all twelve section cases.
The long spaces case still lost to the external Rust object by 45%
on the default link despite making just four calls.

[inferred] In the integrated optimization pass, test a single
entry across phases and reuse paragraph scratch. For long spans,
profile repeated dispatch, writes and checks in each generated loop.
Retain the ownership, cancellation and work tests. Require parity
on every primary workload before replacing Rust.

## Explicit embedding levels

[observed] Exact3 c412b1a3 runs the new [isolate and level
scans](../examples/line_break/embedding.lsrk.in) in the mixed
paragraph path, before run construction and the K sequence resolver.
They choose the first strong direction outside isolates and inside
each isolate, match PDI, apply explicit levels and direction overrides,
and determine which strong characters can serve as restart points.
The [adapter](../examples/line_break/embedding.rs.in) still decodes
packed results, selects a requested base if present and handles byte
offsets. Rust owns decoding, pure LTR fast paths, run construction,
final checkpoint publication and the full-width fallback. This is
an experimental patch in the K example.

### Storage and overflow

[observed] The low half of each word starts with the input class,
first-strong flags and optional canonical bracket information.
The output replaces them with the class, checkpoint flag and level.
All 130 pinned bracket characters have class ON. Looking them up
only for that class preserves the earlier checkpoint predicate.
Each isolate links through the high half to its preceding unmatched
isolate. Matching PDI replaces this with a forward link. The host
recognizes only a strictly forward link as a mate. Links are one-based.

[observed] Stack slots 0–125 hold the base and explicit levels.
A valid isolate stores the prior anchor, allowing one jump on PDI.
Slots 126–188 are the separate checkpoint bracket stack. The 64th
unmatched opening bracket disables all subsequent checkpoints.
The forward mate scan operates even when the explicit level would
overflow. The implementation maintains distinct counts for excess
isolates and embeddings.

[observed] The original local counters inferred i32. A paragraph
containing 62 LRE characters from base zero followed by 2³¹ further
LRE characters would exceed that signed counter before PDF. The
public resolver accepts a string and has no small length cap at
this boundary. K uses u32 for inputs up to u32::MAX scalars. Each
increment consumes a scalar. The experiment widened the Rust fallback
and test reference counters to usize. A seeded test exercises both
decrements at 2³¹. No multi-gigabyte paragraph was constructed.
Shipping Rust was left alone. The measurements keep its actual
counter types.

[observed] The host owns the state, arrays and result storage across
polls. A successful native call must advance within both bounds.
The scan also has to consume exactly the appended prefix. A refusal
can follow writes and requires discarding the job. The C interface
requires a separate writable return slot. The generated Rust wrappers
provide it. Inspecting the forced C shows overlap guards on input
slices, with no dynamic guard on the result pointer. Seven attempted
input overlaps failed before mutation, and two adjacent layouts
succeeded. The probe used valid, separate output storage. Both builds
also rejected or failed to advance in 15 malformed cases and a case
after a partial write. None of this validates arbitrary raw callers.

### Bounded work and cancellation

[observed] The reviewed implementation charged one step per part
of 256 cells when packing and scattering. It could do up to 65,536
bracket lookups or output operations per poll. A stress probe measures
each poll from the same decoded inputs, excluding destruction.
The median longest poll on 131,072 scalars with frequent closers,
checkpoints enabled and zero initial credit was 179.9 µs versus
14.3 µs for the extracted Rust reference. The revised implementation
limits that work to the actual paid scalar prefix. A scheduled call
also stops at the next part boundary. Both traversals still consume
one credit per scalar plus four per 256-cell part including the final
partial part. Copies and fills remain chunked. Synchronous calls
can process up to 4,096 scalars each.

[observed] After the revision, the same probe measured 1.5 µs
versus 14.1 µs. This is the median of 20 run maxima per arm on
one host, not a latency guarantee. Each run used 1,033 polls.
The probe crosses three sizes, three text patterns, two initial
credit residues and both checkpoint modes. The packet records
the second and ninth ranked differences across ten reversed pairs.
Equal aggregate charges do not imply identical intermediate states.

[observed] The [tests](../examples/line_break/embedding_tests.rs.in)
compare 4,096 mixed paragraphs covering 793,554 scalars. They compare
all intermediate classes, levels, links, checkpoint offsets, base,
poll count and unused credits. Cases include every starting credit,
levels through 125, unmatched and canonical brackets, nested overrides,
direction selection without a requested base, and 11 cancellation
cuts on one partial job. The integrated meter drops public resolution
at every suspension on twelve workloads, checks for no early result
and counts live requested bytes before and after. Public outputs
on the saved corpus agree across seven arms, including 60 widths
and 240 paint schedules. A separate replay matched 3,188 checkpoint
suffixes against shipping Rust on both builds.

[observed] Ordinary and forced builds passed 219 release tests
each, with seven ignored in that run, then all three full Unicode
tests. Both passed 171 debug tests. The ordinary no_std library
built. The assembled module has 453 of 453 sites approved by Lean,
15 proved postconditions and 83 functions reported verified by
Tier 1 out of 91. The ordinary build elided all 284 runtime checks.
The forced build emitted them. No proof of the bidi algorithm,
generated machine code or Rust adapter is claimed.

### Cost of the mixed paragraph path

[observed] The packet `Laser-Embedding.HcGIHW` preserves both the
reviewed measurements and the rerun after changing the work split.
See `results/complete.md`, `results/noise.csv` and `results/polls.csv`
for every comparison, including uncertainty. The twelve inputs
emphasize nested controls and overflow. They differ from the earlier
sequence corpus. The section starts at decoded scalars and classes,
with a requested base and checkpoints enabled. It includes allocation,
packing, scattering, observable results and drop. Public resolution
includes the other paragraph stages. Full preparation and layout
use a deterministic shaper. The previous port includes all K changes
through sequence resolution.

[observed] For each of two link orders on Apple M5 Ultra, the
comparison takes 18 randomized pairs in reversed order, averages
each pair of relative time changes and reports the median and ranks
5 and 14. Both intervals must clear their link's larger of 3% or
the absolute endpoints of the same-binary control. An open result
cannot establish parity.

| Revised K compared with | Faster | Open | Slower |
|---|---:|---:|---:|
| Section vs shipping Rust | 11 | 1 | 0 |
| Section vs previous port | 11 | 1 | 0 |
| Section vs packed Rust with inlining available | 0 | 12 | 0 |
| Section vs packed Rust across the same ABI | 0 | 12 | 0 |
| Section vs forced checks | 0 | 12 | 0 |
| Public resolver vs shipping | 1 | 3 | 8 |
| Public resolver vs previous port | 3 | 9 | 0 |
| Scheduled resolver vs shipping | 4 | 3 | 5 |
| Scheduled resolver vs previous port | 6 | 6 | 0 |
| Preparation vs shipping | 0 | 8 | 4 |
| Preparation and layout vs shipping | 3 | 9 | 0 |
| Preparation and layout vs previous port | 0 | 12 | 0 |

[observed] On the default link the article section took 56% less
time than shipping Rust. Overflow remained unresolved. In contrast
the complete public query took 47% longer on direction overrides.
The two packed Rust controls retain defensive state checks in the
same adapter. The external object assumes disjoint raw buffers.
The default-link unmatched case took K 5.9% longer than packed
Rust with inlining. The second link interval crossed zero. The
corresponding medians before revising scheduling were +11.2% and
+0.6%. There is no demonstrated language-specific win.

[observed] The section used four allocations per input versus
6–18 for shipping Rust. Requested peak heap above entry fell
by 48–18,163 bytes. The complete resolution future grew to
1,864 bytes versus 1,816 in the first trial, 1,432 in the previous
port and 1,056 in shipping Rust. This includes the 756-byte status
and bracket scratch. Stack outside the future was not measured.

### Decision after review

[observed] [Astra](reviews/0038-embedding.astra.md),
[Fable](reviews/0038-embedding.fable.md) and
[Neon](reviews/0038-embedding.neon.md) reviewed the same initial
port, measurements, research and RFC. The revisions address
suspension latency, fallback width, UTF-8 checkpoint suffixes,
publication tests and generated source gaps. The first review
packet showed the summary, omitting per-link noise floors and the
earlier adapter's work-room calculation. The replay includes both.
The unchanged bracket-class test in the preceding sequence section
also ran in the revised suites. The immutable-input check alone
does not establish cancellation safety. The integrated meter and
absence of a public result before completion provide additional
evidence. A panic still discards the job instead of retrying on
possibly mutated storage.

[observed] Conditional chains made the explicit control cases easier
to follow. The stack format and overlapping meanings of bit values
still take manual coordination. Three helpers for slot arithmetic
and checked reads avoid three residuals in the direct version.
Missing argument names also produced a misleading failure in the
unchanged rectangle function. The [diagnostic trial](0038.007-entry-diagnostics.rfc.md)
explains the dependency and exposes the actionable errors in JSON.

[inferred] Keep the experiment and continue toward active index
and run construction. Leave Rust in production. The controls support
the value of the representation. They cannot isolate the best
possible native Rust design, which could fuse passes or eliminate
marshalling. Profile a fused Rust baseline, direct output columns,
the 756-byte stack and transitions between tiny runs in the
integrated pass. Keep the poll probe, ownership checks and public
comparisons. Require per-workload parity before replacement.

## Constructing directional runs

[observed] In the patched Exact3 c412b1a3 mixed paragraph path [K](../examples/line_break/grouping.lsrk.in) connects
explicit embeddings to the sequence resolver. It skips the six X9
classes, breaks active scalar indices at level changes, follows
matched isolates across runs and determines the start and end directions
and whether the restart value applies. Rust owns all arrays. Rust
assembles the selected ranges, supplies a saved strong class if
eligible, invokes the following resolver and publishes the result.
The wide fallback, pure left-to-right path, Unicode decoding and
checkpoint materialization still run in Rust.

### Storage and traversal

[observed] The embedding output retains the original class in bits
16–20. Isolates and PDI can have L or R overrides. The grouping
pass reuses the high half of each PDI word for its run ordinal.
Only isolate openers have forward links to PDI. The
level pass visits every active PDI and overwrites that slot before
the order pass reads it. A PDI cannot open an isolate.

[observed] Each run stores an exclusive end in the active list.
Bit 32 marks a visit. The preceding end gives the start.
A matched target after the last scalar must lie in a later run.
During a visit the ordinal cursor is one past the latest root.
Its root lies below the cursor. Every continuation lies at or
above the cursor. A one-based link can reach u32::MAX. A zero-based
run ordinal stays below that sentinel. This distinguishes the first run from a continuation
without a second cursor flag. A visit emits the run ordinal, the
start direction and restart eligibility if first, and the end
direction if last. The end context uses the paragraph base for
a trailing isolate, including an unmatched one.

[observed] The [host](../examples/line_break/grouping.rs.in) gives the scheduled path one charge per original
scalar, active scalar, root attempt and run visit. It pays one
per 256 entries or final partial part of active buffer initialization,
order allocation and each run copy. The full-length fill replaces
the original run mapping fill. The order fill replaces visited.
The level pass initializes at most one additional end slot for
each paid scalar. A scheduled native call takes up to 256 credits,
a synchronous call up to 4096. The new path visits all runs before
resolving any sequence. Equal total credits do not imply identical
intermediate work on cancellation. A failed call can have written
a prefix. The entire private job must be discarded.

### Checks and costs

[observed] The [tests](../examples/line_break/grouping_tests.rs.in) compare every scalar index, end direction and
initial strong class per sequence, in order, under synchronous
and scheduled execution. They compare total polls and remaining
credit. The 4,096 generated paragraphs contain 789,016 scalars,
with all 256 initial credit residues. Other tests cover removed-only
input, level overflow, long sequences, overrides and repeated
isolate chains. Two builds matched 3,188 restart suffixes against
shipping Rust. Both passed 224 release tests with seven ignored,
then the full Unicode break and both bidi tests, and 176 debug
tests. The default build also built without std. The assembled
module had 508 of 508 approved Lean sites and 15 proved postconditions.
The default build elided 317 checks and the forced build emitted them.
Proof of the algorithm, Rust code and generated object remains open.

[observed] The section needs four allocations compared with five
in shipping Rust. Its resulting public paragraph future occupies
2,048 bytes, up from 1,864 in the previous port and 1,056 in shipping
Rust. The K section saved 93–40,313 bytes of peak requested heap
above entry. The public query saved 205–78,444 bytes over shipping
and 157–60,281 over the previous port. The complete layout used
one fewer allocation than the preceding port with the same peak.
Stack outside the future was unmeasured.

### Authoring

[observed] The first spelling used 1 plus a masked parity bit twice
and counted paid steps with a separate increment. The checker could
not bound either addition after a mask or prove that the counter
stayed below the budget. Using explicit direction branches and
returning the loop ordinal plus one removed all three residuals.
The latter also makes the relationship to the budget clearer.
The bit layout and transitions still require coordination across
three routines and the host.

### Measuring the change

[observed] The packet `Laser-Runs.wb963i` includes the transcript
dumps, per-workload results in `results/complete.md` and both sets
of intervals and noise floors in `results/noise.csv`. The twelve
inputs are the preceding embedding study's controls, including
heavy use of isolates and overrides. On Apple M5 Ultra each of two
link orders has 18 randomized pairs in reversed order. Average
the two relative changes, take their median across pairs and
require ranks 5 and 14 to clear the larger of 3% and the magnitudes
of those ranks for a repeated copy of K. Both layouts must agree.
Open cases cannot establish parity.

[observed] The standalone section starts with each implementation's
embedding output. It includes grouping, materializing every sequence
and observing its slice and edges through a compiler barrier before
releasing scratch. The common implicit level copy and work to
preserve original classes in the preceding pass are outside this
timer. The public resolver includes them. Preparation and layout
use a deterministic shaper. Seven arms agreed on the twelve dumps,
including 60 widths and 240 paint schedules. Canceling at every
public resolver suspension returned no early result and retained
no measured heap above entry.

| Workload and comparison | Faster | Open | Slower |
|---|---:|---:|---:|
| Grouping vs shipping | 11 | 1 | 0 |
| Grouping vs previous port | 11 | 1 | 0 |
| Grouping vs matched inline Rust | 0 | 8 | 4 |
| Grouping vs matched separate Rust object | 0 | 9 | 3 |
| Public query vs shipping | 4 | 2 | 6 |
| Public query vs previous port | 5 | 7 | 0 |
| Scheduled query vs shipping | 5 | 4 | 3 |
| Scheduled query vs previous port | 5 | 7 | 0 |
| Preparation vs shipping | 0 | 9 | 3 |
| Preparation and layout vs shipping | 5 | 7 | 0 |
| Preparation and layout vs previous port | 0 | 12 | 0 |

[observed] Article grouping took 62% and 64% less time than shipping.
The full public article query took 11% less in both layouts.
The public override case took 37% and 43% longer. The Rust controls
use the compact representation and the same adapter. Rust inside
the adapter crate beat K on Arabic, editor, overflow and paired
brackets. The separate Rust object beat K on Arabic, isolates and
paired brackets. Its raw shims trust disjoint arguments. The
controls cannot separate the cost of checking arguments, inlining
and code generation. For article grouping both medians favored
the in-crate Rust control by about 9–10% of Rust time. Neither
interval cleared its noise floor.

[observed] A separate untimed run counted calls during the public
query. All twelve used three grouping calls each. The six slower
queries had 25–97 sequences and 100–388 native calls in the following
sequence stage. Each of the other six had a single sequence and
four to six calls. The 480-scalar chain had 96 one-scalar sequences.
The 2,016-scalar article had one sequence. These are correlated
differences in text, work and call count.

### Suspension latency

[observed] At 2,048 scalars mixing isolates and overrides the first
probe measured 55–60% longer maximum polls than the previous Rust
grouping loop across four settings. Other builds ran during this
probe. A second run without those builds measured each arm in a
separate process with a fresh embedding. It used the same three
patterns, three sizes, two restart modes and two credit residues.
It compared 20 per-run maxima per arm after warmup. The second and
ninth ranked relative changes from ten reversed pairs must clear a
repeat-binary floor or 3%, whichever is larger.

[observed] At 2,048 scalars on that pattern the medians remained
higher, 1.21–1.25 µs for K against 1.04–1.10 for shipping and
1.04–1.15 for the previous loop. All four differences were open.
Across 36 settings K had lower maxima in 25 against shipping
and 23 against the previous loop. All other comparisons, including
all 36 against matched inline Rust, were unresolved. This gives
neither a latency guarantee nor evidence that the small-input
gap has disappeared.

### Revisions and decision

[observed] [Astra](reviews/0038-grouping.astra.md),
[Fable](reviews/0038-grouping.fable.md) and
[Neon](reviews/0038-grouping.neon.md) independently reviewed the
same source, tests, research and initial results. The packet
included the three pre-fix residuals, omitted the restart mask
definition and preceded the separate call count and second
latency probe. The [mask](../examples/line_break/embedding_words.rs.in)
is 128. A compile-time assertion checks separation from the
stored original class. Directed tests now exercise both overrides
with LRI, RLI and FSI and verify the original classes of both
opener and PDI.

[observed] Two matched PDIs can occupy one run. At base zero,
63 RLEs reach level 125. In the suffix RLI B RLI B PDI PDI both
isolates overflow and each B takes the base level. The first
opener reaches the final run. The second must stop at its already
visited destination. A new test checks the four exact sequences
and replays all 256 starting residues. Further tests cancel just
after selecting a root and between jumps, discard the private
words and start over. The one-step control ran all transcript tests.
Forcing wide embedding through the actual fallback reproduced
all 3,188 suffixes on small inputs. No multi-gigabyte input ran.

[observed] The safe host controls the state, including assignment
of every PDI before use. An arbitrary caller can supply stale
but in-range state. Range checks alone cannot authenticate these
links. The host treats zero progress as a failure even with a
successful ABI return and never retries a failed job. Both builds
refused or failed to advance in 22 malformed or non-progressing
cases, including partial writes. The forced C interface rejected
seven overlapping inputs before writes and accepted adjacent
columns. The result was always a separate slot. The ordinary
and forced benchmark text segments reproduced after the test
and compile-time assertion changes.

[observed] The larger generated module crossed Lean's recursion
limit during the separate paint and token replay. Limiting a
16,384 recursion setting to the generated declaration let the
existing proofs run without changing the statements or proofs.

[inferred] Keep this port in the experiment. Leave Rust in
production. The measured benefit is consistent with the compact
layout. No K-specific advantage is established. The full layout
comparison includes all earlier stages. The benchmark has no
idiomatic fused Rust control and its longest input has only 2,016
scalars. Larger inputs were covered by correctness and poll
probes. The paired throughput study leaves that question open.

[inferred] Retain the direct direction branches and positive
progress contract. Defer language changes. Prefer shared names
for the bit fields if the layout survives fusion. The next
integrated performance trial should batch short sequences and
measure against equally batched Rust. Passing a single range
only covers contiguous sequences. Multiple runs can be separated
by nested text. Keep the disjoint range order, override cases
and cancellation checks. For the scalar loops, try fusing the
filter and level passes, charging each action and flushing ends
only at boundaries or suspension. Compare the same change in Rust
before crediting code generation.

## Batching short sequences

[observed] After run grouping, six paragraphs with many short
sequences still made at least 100 native calls each. The 480-scalar chain crossed the native boundary 388
times in the sequence stage. Each sequence had its own allocation
and at least four calls. The new [K entry](../examples/line_break/batch.lsrk.in)
takes a prefix of complete sequences in one call. It resolves
weak classes, neutrals and level increments. It returns one plus
the count of extra visits for runs of ET and neutral classes.
The host accounts for six full scans and the interior separators
using the admitted lengths. Zero signals invalid input. The adapter asserts success.

### Eligibility and storage

[observed] The [adapter](../examples/line_break/batch.rs.in) accepts
at most 256 cells per call and at most 64 per sequence. It falls
back to the general K path for bracket candidates, mixed parity,
long sequences or a tight credit balance. Synthetic restarts outside
L, R and AL take the existing reference route. The revised adapter also accepts
a short sequence when it is the paragraph's only run. Several discontinuous ranges can contribute
to one sequence. The first word stores its length in bits 8–15,
initial class in 16–20 and end class in 21–25. Level parity remains
in bit 29. Only bracket candidates would use the same bits for a
bracket key. An exhaustive scan of the pinned table finds 130 bracket
characters, all ON. The header parity is authoritative. K ignores
later parity bits and unused padding. Empty input returns one.

[observed] Batching lends one private mutable slice. It leaves the
run plan untouched until validation. A trailing incomplete sequence
is truncated from the two scratch vectors before the call. The
caller decodes outputs into the job's private columns, which have
no reader until resolution finishes. If a later class, progress,
or work check fails, the caller panics. No retry uses dirty data. With the pinned
release profile this aborts the process. In both builds, injecting
class 31 into the last cell after successful return and plan
advancement produced SIGABRT before the client could print a result.
This is a failure of an internal invariant, with no recovery path. The generated wrapper passes a separate result
slot. The single-slice entry cannot itself validate the plan or
the correspondence between a word and an original character.

### Work

[observed] A native batch consumes at most eleven original charges
per scalar. This allows one range copy per scalar, packing, six
full visits, a separator and two extra visits. Each admitted range
is shorter than 256. The real count can be much lower. The caller
limits the candidate prefix by the floor of remaining credits
divided by eleven. A scheduled job therefore batches at most 23
cells at a time. It uses the old resumable path to cross a yield
boundary. An excluded prefix can cost speculative reads and bracket
lookups that carry no separate charge. The bound on candidate
cells limits that extra work. Equal aggregate charges alone cannot
establish equal time to the next yield.

[observed] On the synchronous public query the six earlier problem
cases went from 100–388 sequence calls each to one or five. The chain
made four calls for its long outer sequence and one for 96 singletons.
The five-scalar case fell from four calls to one. The other
five paragraphs used the existing route. These counts
exclude grouping and embedding. Scratch can add 2,048 bytes to
the section peak even with fewer allocation requests.

### Checks and authoring

[observed] The [tests](../examples/line_break/batch_tests.rs.in)
compare the class and level of every scalar, including controls,
under scheduled and synchronous execution. They compare total
polls and final credit against the original Rust sequence resolver
on the same group plan. They cover 4,096 mixed inputs with 792,090
scalars, directed cases for every starting credit, several length
boundaries and a 4,096-repeat chain. A direct check compared 20,736
three-cell cases using twelve classes, three initial states, two
end directions and both parities. Two builds and a forced wide
fallback matched 3,188 restart suffixes. Every public cancellation
cut across the twelve inputs was checked for retained heap and
premature results.

[observed] Normal and forced builds each passed 229 release tests
with seven ignored, then all three full Unicode tests. Both passed
181 debug tests. The ordinary library also built without std. Lean
approved all 551 sites and 15 postconditions in the assembled
module. The ordinary build removed 354 runtime checks and the forced
build kept them. Those postconditions concern earlier line and fit
functions. They do not prove batch output classes, the host charge
formula, the bidi algorithm, native assembly or Rust integration.
Handwritten guards remain in both builds. Twelve malformed inputs and a failure after an
earlier complete sequence were rejected. We also tested maximum
length, maximum batch size and guard words on both sides of the
forced C input.

[observed] Charging six times the length inside K first encountered
a nonlinear proof failure. The host now computes the straight-line
part from lengths it already knows. A guard for a strictly advancing
end resolved the loop proof in the single-function draft. This
version passed its tests but took approximately four seconds to
verify. Splitting the passes into helpers and using the fixed batch
capacity as the outer loop bound reduced the assembled verification
to 586 ms locally, versus 457 ms before batching. These are
medians over six fresh CLI invocations per version in alternating
order, including the complete explicit Lean verification step. The split version with a slice length
as loop bound still failed a cutpoint check. A bounded loop, early
break and final cursor check avoid relying on that inference.

### Revisions after review

[observed] [Astra](reviews/0038-batching.astra.md),
[Fable](reviews/0038-batching.fable.md) and
[Neon](reviews/0038-batching.neon.md) independently reviewed
the initial host and the same K code. All three called for revisions.
The separate public client measured 19.7% more time than shipping
on five scalars in the initial version. That input skipped the batch
path. The revision admits it, reduces scheduled scratch reservation
from up to 256 cells to 23 and avoids a second speculative scan when
a length, parity or bracket rejection follows an accepted prefix.
A credit limit can still split attempts. Added tests cover 256 ET
singletons returning 513, a rejected 22-cell tail, a bracket in a
second linked range and a synthetic ON restart. Direct calls check
empty input and ignored padding. A separate process tests the
late decode failure described above.

[observed] The scheduled diagnostic counts candidate packs and ON
lookups per poll. Across twelve workloads and three additional cases
it saw at most 32 attempts per poll, including completed batches.
On repeated late brackets it saw up to 22 discarded packs per poll.
On bracketed isolates it saw four lookups per poll at most and
accepted no batches. The scheduled chain used nine batches and 39
general calls over 29 polls. Counts in the synchronous case cannot
predict behavior under suspension.

### Measuring the revised port

[observed] The local packet Laser-Batching.VdUY0a contains the
replay scripts, both rounds of measurements and raw review inputs.
The pinned Exact3 revision is c412b1a3. Compare two link orders on
Apple M5 Ultra. Each input has 18 randomized pairs of opposite
execution orders per layout. Use the median paired relative time
change and ranks 5 and 14. Both intervals must clear the larger
of 3% or either absolute endpoint of the duplicate K control in
that layout. An open comparison cannot demonstrate parity.

[observed] The section begins at embedding output and includes a
copy of the class column, run grouping, sequence processing and
scratch destruction. Public and scheduled measure resolution with
a fixed base. Layout includes preparation and a deterministic
shaper. Prior includes earlier K changes through run grouping.
Single keeps the new short path and scratch reuse, with at most
one sequence per native call. Aligned replaces only the batch
function with matched Rust inside Exact3. ABI gives it the same
native boundary. Both retain the rest of the K pipeline. Forced
keeps the generated checks throughout K.

The counts below give faster / open / slower for the experimental
build on the same twelve workloads.

| Stage | Shipping Rust | Prior | Single | Aligned | ABI | Forced |
|---|---|---|---|---|---|---|
| Section | 11/1/0 | 7/5/0 | 2/10/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Public | 11/1/0 | 7/5/0 | 3/9/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Scheduled | 12/0/0 | 7/5/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Preparation | 2/10/0 | 4/8/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Layout | 6/6/0 | 2/10/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] The six sequence-heavy public inputs took 28–53% less
time than Prior on the default link. The chain took 31.3% less
time than shipping Rust, with an interval of 28.9–32.9%. The
alternate link gave 30.3% less, with 28.6–31.0%. The chain layout
comparison stayed open. Only nested and overrides improved over
Prior through layout, by 7.3% and 10.2% on the default link and
8.1% and 9.4% after relinking. Shipping comparisons include all
earlier stages. Both controls using equally batched Rust stayed
open throughout.

[observed] The separate client links a library without internal
timing probes. Its default-link check found nine public improvements
over shipping on the twelve inputs. On five scalars the revised
difference was −1.5% with an interval of −8.0% to +3.4%, still open.
Four repeated inputs ranged from 20,480 to 65,536 scalars. Three
improved by 19.5–35.1%. Bracketed isolates stayed open. In another
probe, all 36 comparisons of maximum poll duration were open against
each control. This leaves latency unresolved.

[observed] Public resolution requested 13–15 allocations against
17–115 for shipping. It used 205–78,444 fewer bytes of peak heap
above entry. Against Prior it could use 1,760 more bytes. Scheduled
and full layout peaks were unchanged from Prior on every input.
Full layout used 42–4,822 fewer peak bytes than shipping. The
scheduled paragraph future still occupies 2,048 bytes against
shipping's 1,056. These sizes exclude native stack and allocator
overhead.

### Decision on batching

[inferred] Keep the revised host and K passes in the experiment.
Keep shipping Rust. The one-at-a-time control retained much of the
gain. Scratch reuse and skipping bracket work deserve separate
measurement against a Rust path that can avoid packing. A faster
K kernel remains unestablished. Before adoption, investigate the
future size, measure tail latency on real text, and isolate remaining
layout work with a real shaper. Preserve exact charges and private
output if reusing rejected scratch in the general resolver.

[inferred] The small helpers were easier to verify and review.
The repeated guards, encoded status and manual bound are still
awkward. Keep the failing cursor examples for a diagnostic study.
Defer syntax and proof-system changes until another port shows
the same need. No language change is proposed here.

## Left-to-right paragraphs

[observed] In Exact3 c412b1a3 the common left-to-right path can
finish without entering the mixed-direction algorithm. In this
experiment K takes over UTF-8 decoding, original bidi class lookup,
the early compact decision, eligibility for the ordinary path, and
checkpoint selection. Rust still owns the input, detects ASCII,
allocates columns, chooses the requested base and restart state,
drives suspension and fills constant output columns. The K mixed
resolver receives the other cases. There is no scripting runtime.

[observed] The input walker reuses the verified decoder and a pinned
35,840-byte table. The first 4,352 bytes select 256-byte pages with
the ASCII page first. Nonbrackets store the class plus one. Entries
32 and above use an even opener and odd closer for each canonical
closing bracket. The 130 characters share 64 identities. The compact
probe accepts NSM. The ordinary path sends NSM to the mixed algorithm.
A second pass produces UTF-8 checkpoint offsets after L when the
stack is empty. At depth 63 another opener permanently disables
later checkpoints. No private arrays escape on cancellation.

[observed] Every native call gets at most 256 scalars and 1,024
bytes. The last scalar of the borrowed suffix can be incomplete
only beyond the requested budget. ASCII prepays a 256-byte chunk
or the tail even on early rejection. Unicode pays through the first
failing scalar. When the next charge yields, the host pays it,
suspends and runs it with the following 255 credits on resumption.
A zero progress result on nonempty input is an internal failure.
The host asserts and the pinned release profile aborts on panic.

[observed] The first proof attempt lost the width of a decoded
scalar. Binding the field to a local alone left two arithmetic
obligations. Separate bounds on the remaining length and the
four-byte maximum discharged them. The initial module has 578
approved sites and 15 earlier postconditions. The checker does
not prove the bidi algorithm, the table contents, the host code
or machine instructions.

### What changed after review

[observed] [Astra](reviews/0038-left.astra.md),
[Fable](reviews/0038-left.fable.md) and
[Neon](reviews/0038-left.neon.md) reviewed the same initial
implementation and exploratory default-link results. All three
recommended revision. In that run the compact prose input took
about five times as long as shipping Rust. The ordinary public
query took over three times as long. That first run overlapped
other checks. The repeat process showed substantial variation.

[observed] The [revised ASCII path](../examples/line_break/left_ascii.lsrk.in)
checks groups of eight bytes in the compact probe. A high bit,
a borrow from subtracting 32 in any byte, or a carry into bit 7
on adding one selects individual checks. A word of printable ASCII
has neither inter-byte borrows nor carries. The first byte below
32 sets a high bit in the subtraction. A high input bit is caught
directly. DEL sets a high bit in the addition if there are no high
input bits. The individual checks accept tab, vertical tab, form
feed and unit separator in addition to printable ASCII.

[observed] Ordinary ASCII uses a byte per class. The Unicode path
retains [word output](../examples/line_break/left.lsrk.in) with
the original scalar. The adapter never treats arbitrary bytes
as Rust enum values. It indexes a typed class array. The Unicode
entry uses empty output to select probe mode. A zero count with
nonempty text and positive budget means failure. Scratch can
already contain a prefix on failure. Only the first caller knows
the original input length and the table identity.

[observed] Lean approved 594 of 594 sites on the revised module.
The normal build elided 383 checks. The forced build retained all
383. The checks cover safety. The ASCII algorithm and pair
identities are tested separately. An inferred bound on the number of groups was lost in the
tail loop even though the failure displayed both relevant facts.
Making the maximum 32 groups explicit and calculating the tail
start before the loop worked. The packet preserves all three
failing versions and their diagnostics.

### Differential checks

[observed] Both builds passed 234 release tests with seven
ignored, then the three full Unicode suites with 19,346 line
break cases, 91,707 character cases and 490,846 class rows.
They passed 186 debug library tests each. The ordinary library
also built without std. The matched Rust control passed the
release and Unicode suites. The K workspace passed 272 tests.

[observed] [Tests](../examples/line_break/left_tests.rs.in) cover
all 1,112,064 Unicode scalars, all bracket identities, every
starting charge on the directed inputs, 2,048 generated inputs,
all byte values at every position of eleven ASCII lengths and
65,536 adjacent pairs. A 63-deep stack crosses windows with
4,096 intervening letters before a close matching the oldest
opener. It also runs with a scheduled fragment arena. A separate
level-126 digit example exercises the previously documented
ordering correction. It is independent of input classification.

[observed] On 8,704 seeded cases the cumulative charge traces
matched at every suspension and completion, including stack
retention and late compact failure. Each build dropped 59,274
unfinished jobs without retaining requested heap bytes. Elapsed
time to the next poll remains a separate measurement.
Shipping, normal, forced and forced wide resolution agreed on
7,532 resumed suffixes. Negative controls covered seven
overlapping loans, guard words, ten malformed UTF-8 tails after
partial writes, four incomplete tails outside budget, four bad
ASCII calls and nine invalid windows. The output slot was always
separate.

### Input and integrated performance

[observed] The local packet Laser-Left.nue2oL contains sources,
reviews, timing blocks and reconstruction instructions. The final
Apple M5 Ultra comparison uses two link orders and 18 reversed
pairs per input in each. Use the median relative time change and
ranks 5 and 14 of pair averages. Require both link orders to clear
the greater of 3% and either absolute endpoint for an identical
K process on that workload. Reused processes and common machine
load limit independence. An open result cannot establish parity.

[observed] Section requests original classes and restart positions.
Compact requests neither for eligible input. Both stop at the
handoff on mixed input. Public and scheduled run through resolution.
Preparation and layout include the earlier ports with a deterministic
shaper. Prior is the K pipeline through short sequence batching.
Matched Rust shares the revised host, table, eight-byte check,
budgets and buffer representation. It uses checked decoding of one
scalar at a time for Unicode. Forced keeps generated checks across
the K module. The entries below count faster / open / slower.

| Stage | Shipping Rust | Prior | Matched Rust | Forced |
|---|---|---|---|---|
| Section | 0/5/7 | 0/6/6 | 3/9/0 | 5/7/0 |
| Compact | 4/6/2 | 4/6/2 | 0/12/0 | 1/11/0 |
| Public | 0/7/5 | 0/5/7 | 4/8/0 | 4/8/0 |
| Scheduled | 3/3/6 | 0/8/4 | 4/8/0 | 5/7/0 |
| Preparation | 0/10/2 | 0/12/0 | 0/12/0 | 0/12/0 |
| Layout | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] Compact prose took 80.9% less time than shipping Rust
on the default link, with ranks spanning 79.2–83.0% less. The
alternate link gave 80.5% less, spanning 79.3–82.7%. Bracketed
ASCII, overflow and editor text also improved. Five scalars and
forced RTL regressed. The compact comparison against equally
specialized Rust remained open on every input.

[observed] The fixed-base public resolver still took 83.5% more
time on prose, with ranks of +74.3% and +108.0%. The other
link gave +79.8% with ranks of +76.4% and +89.6%. Short, bracketed,
overflow and editor paragraphs also regressed. Preparation was
slower on short and bracketed input. Three scheduled results beat
shipping and none beat Prior. The complete layout results do not
establish parity.

[observed] A separate public client, without internal probes,
compared the same eight ordinary inputs with automatic and fixed
base. Automatic base materializes the columns without requesting
checkpoints. Fixed zero also requests checkpoint creation. The
client verified identical paragraphs after clearing checkpoints.
Both modes lost to shipping on all eight inputs in that build.
On prose K took 1.360 versus 0.977 µs without checkpoints, and
4.400 versus 2.392 µs with them. These medians suggest the
checkpoint pass accounts for much of the gap. The subtraction
also includes allocation and destruction. This one-link result
cannot isolate a single instruction or explain the entire cost.

[observed] Relative to Prior, peak heap above entry was unchanged
on every measured input. Public resolution avoided up to four
allocation requests. Its largest saving of 42,025 peak bytes over
shipping was already present in Prior. The scheduled future is
2,008 bytes versus 2,048 in Prior and 1,056 in shipping. The
35,840-byte static table is separate. Ordinary K object text rose
from 28,395 to 30,751 bytes. The linked timing executable grew
by 33,216 bytes over Prior. The 63-byte bracket stack fits inside
the job. The 256-word temporary array in each general classification
and checkpoint call is 1 KiB at source level. Peak native stack
and concurrent live memory remain unmeasured.

### Decision on paragraph input

[inferred] Keep the revised implementation in the experiment.
Leave production on Rust. The compact win did not transfer to
a demonstrated layout win. Next try deriving checkpoint candidates
during classification, avoiding repeated UTF-8 and bracket lookup.
Retain a second accounting pass where necessary to reproduce yields.
Compare against a fused Rust implementation. Measure the extra
temporary bytes on almost-pure input that falls back late.

[inferred] The byte-specific entries made the ASCII fast path
easy to test. For Unicode, empty output as a mode selector and
zero-progress records as errors deserve explicit names at the
next revision. The defensive 64 return in the close helper cannot
be reached from the checked 63-slot call with depth at most 63.
A future change to stack capacity should give malformed state a
distinct failure. The table must be regenerated from the same
Unicode build as the mixed resolver. The construction and tests
check that pairing, while release calls trust the supplied bytes.
Keep the proof failures as diagnostic examples. No language or
default change is proposed.

## Checkpoint selection during classification

[observed] The Exact3 c412b1a3 experiment now uses the
[K reader](../examples/line_break/restarts.lsrk.in) to decide
restart eligibility while reading left-to-right paragraphs. The
[host](../examples/line_break/left.rs.in) still chooses the base,
coordinates work and owns the columns. Previously K decoded each
scalar and looked up its class again before emitting checkpoints.
The new [adapter](../examples/line_break/restarts.rs.in) expands
the class column instead. This preserves the second set of work
charges. The shipping tree is unchanged.

[observed] The assembled line module contains 58 exported entries.
They include default and CSS breaks, line fitting, geometry, glyph
and inline box output, visual order, embedding, directional runs,
sequence resolution and this reader. This count describes the
interface. Rust still owns the job, shaping requests, memory and
fallback paths. It also collects the final level and checkpoint
records after mixed resolution. Whole layout includes changes from
all those earlier sections.

### Restart storage and ownership

[observed] K sets bit 7 only on an L that cannot start a checkpoint
because the bracket stack is nonempty or has overflowed. A close
can pop multiple entries. The 64th simultaneous opener permanently
suppresses later checkpoints. The new sentinel 65 rejects malformed
stack access separately. The host strips flags even if the window
selects mixed fallback. This leaves original classes and Unicode
scalars intact. On successful pure input it expands eligible L
positions after their last byte. An ASCII character occupies one
byte. For Unicode the adapter advances by the stored scalar width.

[observed] The first version reserved one pair of words per 64
input bytes on the first flagged scalar. Only blocks containing
flags were written, indexed by absolute scalar number. The revision
keeps the first block inline. If a second block needs flags, the
job reserves the remaining worst-case capacity to avoid copying an
unbounded log in a later poll. The first overflowing window still
carries flags. Later windows classify only. Expansion stops reading
at the end of the overflowing window and still charges the entire
paragraph. With no pending flags, ASCII expansion uses direct offsets.
The job releases the log on mixed rejection before any later yield.
No native loan survives a call. A rejected call can dirty its outputs.
A zero count on a nonempty window fails an assertion and the pinned
release profile aborts.

[observed] The [tests](../examples/line_break/left_tests.rs.in)
exercise overlapping 64-scalar blocks, all 256 starting charges,
cross-window canonical pairs, sparse gaps, overflow with a valid
prefix, and late rejection. Normal and forced builds each passed
189 debug library tests, 237 release tests and three separately
selected conformance tests. Unicode coverage includes 19,346 break
cases, 91,707 bidi character cases and 770,241 paragraph modes.
Shipping, normal, forced and forced wide resolution agreed on
7,532 resumed suffixes. This comparison concerns the reader. The
earlier visual-order correction for digits at level 126 remains a
separate difference from shipping.

[observed] The same cumulative charges occurred at each pause and
completion on 10,752 jobs. Each of shipping, K and forced K dropped
75,322 partial jobs without retaining requested heap bytes. Negative
controls include 12 overlapping loans, ten malformed UTF-8 tails and
invalid capacities, pages and stack depths. Lean approved 613 safety
sites in the assembled module. The two builds elided or retained 386
checks respectively. These counts do not prove the checkpoint contents,
scheduler latency or final native code.

### Review of the combined reader

[observed] [Astra](reviews/0038-restarts.astra.md),
[Fable](reviews/0038-restarts.fable.md) and
[Neon](reviews/0038-restarts.neon.md) independently recommended
revision. All reviewed the initial code and five reversed timing
pairs on one link, including compilation load. Their findings
motivated the inline mask, cutoff, ASCII loop and immediate heap
release above. The matched Rust control now uses char_indices on
the existing string for the fused entry. The other Unicode control
entries keep per-scalar byte validation. The original ASCII and
Unicode controls, common input and reviews are in the local packet
Laser-Restarts.95kna1.

[observed] The revised probes include ASCII widening after a late
newline, a deep series of unmatched closers, overflow followed by
mixed fallback, and memory comparisons against the prior build.
The suggested pure canonical case is already present. In
restart_exclusions_cross_unaligned_windows, U+2329 opens before
385 four-byte letters and U+3009 closes before Z. The test checks
both the reference and the expected count across windows.

[observed] In a first K signature the author grouped two writable
slices under one edit marker. LSR1003 reported the read-only write
at the output assignment. Repeating edit at the second parameter
fixed the error. The local reproduction is results/trials/mode.lsrk.
Separate markers make both writable loans visible. The Rust and K
sides still have to agree on the class tag, page offset and depth
sentinels. The all-scalar check exercises the generated table.

[inferred] A diagnostic pointing to the parameter would help.
This example alone does not justify changing the syntax. Defer a
different mask ABI, branch-free lookup, wider compact probes and
interval storage until an integrated profile can distinguish them.
Keep the refusal checks. An apparently redundant source guard does
not establish the cost of the generated instruction stream.

### Measured restart costs

[observed] The same 12 inputs ran on an Apple M5 Ultra with two
link orders and 18 reversed pairs per order. A directional result
requires ranks 5 and 14 of paired time changes to clear both 3%
and the duplicate process noise on both links. Each cell gives
faster / unresolved / slower. Prior is the separate K checkpoint
pass. Matched uses Rust for the reader with the revised storage
and the other K stages intact. Forced retains generated checks.

| Stage | Shipping Rust | Prior | Matched Rust | Forced |
|---|---|---|---|---|
| Section | 1/2/9 | 5/4/3 | 0/10/2 | 6/6/0 |
| Compact | 7/3/2 | 0/12/0 | 0/8/4 | 7/5/0 |
| Public | 3/2/7 | 5/7/0 | 0/10/2 | 3/9/0 |
| Scheduled | 4/3/5 | 5/7/0 | 0/10/2 | 3/9/0 |
| Preparation | 3/6/3 | 0/12/0 | 0/12/0 | 0/12/0 |
| Layout | 10/2/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] On the default link public prose took 20.3% less time
than Prior (ranks 18.0–21.3% less) and 49.1% more than shipping
(ranks 44.8–50.6% more). With alternate linking the changes were
14.1% less and 57.8% more. A separate client calling only the public
API measured fixed-base prose at 3.418 µs against 4.369 in Prior
and 2.292 in shipping. It measured overflow at 0.970 against 1.098
and 0.750. Public overflow against Prior was unresolved across
both links. The initial version had lost 12.4% on that default
comparison. Against matched Rust, public CJK took 35.4% longer on
the default link and emoji took 8.3% longer. The merged lookup
and compact word test are also available to Rust.

[observed] Whole layout cleared the comparison with shipping
on ten workloads. In a second run with new random orders and both
links, nine cleared it. The late mixed input became unresolved.
Short input was unresolved despite median increases of 5–9%.
Prose took 10.9% less time on the default link and 12.1% less
on the alternate link in the primary run. Both runs left all
twelve layout comparisons against Prior unresolved. The initial
implementation had only one clear layout win against shipping.
These runs use a deterministic shaper and a shared machine.
The results do not isolate a layout win from checkpoint selection.

[observed] The isolated input section lost to Prior on early
and late mixed paragraphs and combining marks. The late case
cost an extra 50.6% on the default link. The separate poll probe
times a single window after 63 open parentheses with a mixed
character still to come. A window of 256 unmatched square closers
can scan 16,128 stack slots. In 1,001 warmed ASCII samples the
median was 4.583 µs in K, 4.417 in matched Rust, 0.208 in Prior
and 0.166 in shipping. The K 99th percentile was 6.375 µs and
the maximum 24.875 µs. Replacing the closers with periods gave
a K median of 0.375 µs. In the Unicode variant the unmatched
median was 4.791 µs in K and 0.458 in shipping. Matching charges
does not bound time between polls. This single-link diagnostic
includes clock and scheduling effects.

[observed] Public peak requested heap matched Prior on all twelve
inputs. The revision used up to one extra request. The scheduled
future is 2,008 bytes in both K versions and 1,056 in shipping.
The native object code section grew from 29,716 to 30,232 bytes.
The default benchmark executable grew by 16,640 bytes. The
35,840-byte static table is unchanged. Peak native stack remains
unmeasured.

[observed] For 65,536 scalars, the initial log cost an extra
16,400 bytes on sparse and dense late rejection and 65,536 bytes
on the four-byte variant. The revision added zero, 16,384 and
65,520 respectively above Prior during classification. The ASCII
newline case added one request and zero peak bytes after the early
release. No extra peak remained across full resolution for these
cases. A long mostly empty log with two separated flags can still
reserve dense capacity.

### Decision on restart selection

[inferred] Retain the revision in the experimental build. Keep
Rust in production. The integrated results justify continuing the
port, while the public and speculative costs rule out adoption.
In the separate optimization pass, compare a lazy bracket pass
over stored classes with caching failed matches until the stack
changes. Include alternation among different unmatched keys.
Keep the poll, memory, fallback and cancellation probes. The next
port boundary is the final mixed paragraph output, where Rust
still combines resolved levels, original classes and byte offsets.

## Mixed paragraph output

[observed] In Exact3 c412b1a3, after mixed-direction resolution,
Rust collected restart records from pairs of indices and byte
ends. A second collection omitted levels for six classes removed
by X9. The [new K pass](../examples/line_break/publish.lsrk.in)
produces optional levels and restart fields together. The
[integration](../examples/line_break/publish.patch) replaces both
collections. The earlier left-to-right fast path is unchanged.
The public paragraph representation, allocation and suspension
remain in Rust. The implementation lives in the experimental build.

### Ownership and byte positions

[observed] The [packed embedding pass](../examples/line_break/embedding.rs.in)
previously reserved a pair of machine words per scalar when emitting
checkpoints. It now stores one byte per scalar, with the original
class in bits 0–4, UTF-8 length minus one in 5–6 and the restart
flag in bit 7. No marker storage is requested when emission is off.
An override can change the resolved class. It cannot change which
positions X9 removes. The [adapter](../examples/line_break/publish.rs.in)
keeps the original strong class and the resolved class distinct.

[observed] A window of at most 256 scalars spans at most 1,024
bytes. Every output word supplies a visible level or 128 for an
absent level. Restart words also carry the strong class, resolved
class, base and a nonzero relative byte end. The adapter checks
the window end with native-width addition. After the last marker
window it only needs the level function. For paragraphs exceeding
the 32-bit native slice extent, the wide embedding fallback still
retains index pairs. It reconstructs the same markers locally and
the output pass recalculates byte positions from scalar widths.

[observed] The previous collection charged once per checkpoint
and then once per scalar. The adapter now interleaves those charges.
It prepays a single row when fewer than two credits remain and a
checkpoint is possible. Native loans end before another pause.
Only complete paragraphs escape. A rejected call can write a prefix
before returning false or a zero span. The host rejects the whole
job. A failed assertion aborts the pinned release build. That is
an additional failure mode for inconsistent producer inputs.

### Review and revisions to mixed output

[observed] [Astra](reviews/0038-publish.astra.md),
[Fable](reviews/0038-publish.fable.md) and
[Neon](reviews/0038-publish.neon.md) reviewed the first code and
research independently. The initial survey overlapped compilation.
It used five opposite-order pairs and their extremes on one link.
The K median was slower than matched Rust on 23 of 24 isolated
comparisons. Attributing the savings to K alone was unwarranted.
The local packet Laser-ParagraphOutput.j9RjSz includes the common
input, survey script, initial two-link comparison, revised source
and full measurements.

[observed] The revised marker builder derives its count from the
encoded flag at each append. Callers cannot provide a separate
count. A compile-time assertion checks the Rust class array against
its discriminants. The generator already checks them against the
numbers supplied to K. The [additional tests](../examples/line_break/publish_tests.rs.in)
exercise all 23 resolved classes, both bases and all levels 0–126,
including Arabic strong identity, every starting credit balance,
absolute positions ending at usize::MAX, overflow by one, a late
refusal and cancellation across the final sparse checkpoint.
The tests use both plan representations with small inputs. They
do not allocate a paragraph larger than u32::MAX.

[observed] Halving the remaining credits on every call could
repeatedly split a sparse prefix. The revised driver sizes a
window from actual flags when it cannot afford the worst case.
A separate instrumented comparison on 4,096 letters with only
the last eligible took 32 output calls instead of 160 at zero
initial charge. With every letter eligible both took 64. Both
outputs and remaining balances agreed for all 256 seeds at six
densities. The sizing scan has a cost of its own. The call count
cannot establish elapsed-time parity.

[observed] Normal and forced K, matched Rust and the direct Rust
control passed 247 release tests plus three full Unicode tests
per build. Each K mode passed 199 debug library tests. Shipping,
normal, forced and forced wide builds agreed on 7,532 resumed
suffixes from the existing restart corpus. The new mixed inputs
also compare resolved paragraphs, sampled suffixes, five widths
and four layout budgets. In a separate probe 6,144 output jobs
matched shipping on cumulative charges at each poll. Each of three
builds dropped 23,493 partial jobs with balanced requested bytes.
This checks credit and release behavior. It does not establish
identical work within a poll.

[observed] Five overlapping output loans were rejected with the
forced C wrapper. Each generated Rust build refused nine invalid
shapes or bases and eight invalid inputs after partial writes.
Lean approved all 625 safety sites in the assembled K module.
Normal compilation elided 396 checks. Forced compilation retained
them. The initial span expression left two arithmetic checks open.
Naming the two-bit width and bounding it explicitly discharged both.
These are safety results. They do not establish row contents or
machine-code equivalence.

[inferred] The separate marker builder and explicit width bound
are useful with the current language. A new syntax rule would not
solve the duplicated field layouts. Before extending this format,
consider generating its field positions from one declaration.
Keep the short proof reproduction in results/trials/span.lsrk.
No language change or default change is proposed.

### Final comparison of mixed output

[observed] All twelve primary inputs exercise the mixed path at
a fixed base. The M5 Ultra comparison used 18 shuffled pairs in
opposite orders per input and stage on each of two link orders.
For each comparison, ranks 5 and 14 of the paired time changes
must clear the larger of 3% and both absolute endpoints for a
duplicate K run, in the same direction on both links. Entries
count faster / unresolved / slower for K. Shared load and multiple
comparisons limit precision. The packet contains the individual
intervals in results/noise.csv and times in results/complete.md.

| Stage | Shipping Rust | Prior port | Matched Rust | Direct Rust | Forced K |
| --- | --- | --- | --- | --- | --- |
| Output with checkpoints | 5/6/1 | 6/5/1 | 0/6/6 | 0/0/12 | 0/12/0 |
| Levels alone | 11/0/1 | 11/0/1 | 0/10/2 | 0/0/12 | 5/7/0 |
| Public resolver | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Scheduled resolver | 9/3/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Paragraph preparation | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Layout | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] The first two rows use prebuilt inputs. Shipping and
prior borrow the original pairs and levels. The prior port keeps
K through restart selection. Both new Rust controls use the same
preceding K stages, compact storage and scheduler as the new port.
Matched Rust substitutes checked loops at the native boundary.
Direct safe Rust writes typed records without packing results,
copying class arrays or calling across that boundary.

[observed] On mixed prose, checkpoint output took 2.80 µs on the
first link. K took 21.1% and 27.3% less time than shipping across
the two links, 29.4% and 27.2% more than matched Rust and 81.3%
and 73.3% more than direct Rust. The first direct comparison had
rank endpoints of +66.3% and +94.6%. On the shortest input K took
56.6 ns, 62.4% more than shipping on the first link. A separate
client without the benchmark instrumentation also saw a slowdown
on the short fixed-base input, with a median of +10.9% against
shipping. That client used one link. Its fixed-base prose result
remained unresolved.

[observed] Public and scheduled resolution saved 45 to 15,375
peak requested heap bytes relative to the prior port with the
same number of requests. Both new Rust controls shared the saving.
It disappeared in preparation and layout. In six 65,536-scalar
stress cases the resolver saved 960 KiB each. The dense case used
2,424,845 bytes, down from 3,407,885 in the prior port and
6,357,001 in shipping. A pure left-to-right control saved nothing
over the prior port. The resolver future used 1,992 bytes against
2,008 prior and 1,056 shipping. Native object text grew by 500
bytes to 30,732. The timing executable grew by 112 bytes to
912,784. Peak native stack was unmeasured.

[inferred] Keep the compact representation and the experimental
port. The direct Rust result makes copying and converting records
a priority for integrated profiling. Scheduled wins against shipping
also include earlier work. This step has no demonstrated integrated
speed advantage or parity. Keep production on Rust. Continue into
Exact3 itemization, where removed characters inherit the preceding
level and the engine divides text into runs for shaping.

## Shaping run boundaries

[observed] Exact3 c412b1a3 in text/engine/src/itemize.rs first
collected a byte per scalar when levels were explicit. For each
run it then compared the remaining candidates with the first cell
until a difference stopped the scan. The [K loop](../examples/line_break/shaping.lsrk.in)
now computes both effective levels and run starts, before
script and font fallback. The [adapter](../examples/line_break/shaping.rs.in)
asks K for at most 64 cells at a time. The first cell still supplies
the run's script and style. The [patch](../examples/line_break/shaping.patch)
leaves box construction, script resolution, fallback and typed
run storage in Rust. Shipping remains unchanged.

### Inheritance and ownership

[observed] Removed formatting characters inherit the previous
effective level, initially the paragraph base. The carry holds
that level and one bit to force a new start after a special cell.
The first call also sets that bit. The adapter projects special
cells, metric changes and inline splits into the input. The K
loop keeps only starts with their levels. Each output index is
at most the just-read index, so an in-place write preserves all
unread inputs. A long run stays open across windows. Rust owns
the array and consumes all starts before refilling it. No loan
survives a pause or a call into the shaper.

[observed] Adjacent metric equality replaces comparison with
the first cell. For these fields, equality is transitive wherever
it holds. A NaN cannot form an equal pair, even at the same
style index. The adapter checks self-equality once per window on
uniform style-zero flows without splits. An edge cursor advances
past all coincident splits together with a partition search.

[observed] The old level copy and duplicate probe on a run
boundary are gone. The scan charges once per cell, including
lookahead. The first charge can yield and the remaining work
fits before the next yield. A window that encounters an invalid
style or missing level stops before that cell. At that position
the host replays the original short circuit. A special cell
closes a preceding run before looking up the level. A level
change closes it before looking up the style. The shaper can
then refuse that preceding run.

### Review and revision of run boundaries

[observed] [Astra](reviews/0038-shaping.astra.md),
[Fable](reviews/0038-shaping.fable.md) and
[Neon](reviews/0038-shaping.neon.md) independently reviewed
the 128-cell version and the preliminary five-pair survey.
All three raised the order of speculative reads, extra storage
retained over suspension and the cost of packing. The first
comparison also charged the direct Rust scan one cell at a time.
The packet Laser-ShapingRuns.zTaJyt contains the common input,
first build and results, revisions, tests and final comparisons.

[observed] A refusing shaper and an invalid later style exposed
a panic in the first adapter where shipping returned a refusal.
The [regression tests](../examples/line_break/shaping_tests.rs.in)
cover the fix, both failure orders, missing levels and refusals at
positions 1 through 257. They exercise all 256 starting charge
balances with explicit and omitted levels, cancellation at each
pending scan, joined runs, duplicate edges, signed zero and NaN.
The final K version and both Rust controls also passed 255 release
tests and three full Unicode tests each. Both K modes passed
207 debug library tests. These results exercise the integrated
build. Unicode conformance alone cannot establish itemization.

[observed] A separate scheduled probe checked 672 cases per
build across shipping, normal K, forced K and direct Rust.
All returned the same itemizations or refusals, including 112
refusals, and issued the same 34,160 fallback targets in order.
Each poll issued at most one request. K completed the probe
in 36,274 polls against 36,583 shipping. Of those requests,
20,328 arrived one to three polls earlier than shipping.
The forced trace matched K. Against direct Rust, 134 requests
arrived one poll later in K. These are changes in scheduling,
with no bound on elapsed time per poll. Each K build separately
dropped 1,170 unfinished jobs with balanced requested bytes across
the primary itemization inputs.

### What K established

[observed] The loop compiled with `no_alloc` and `no_trap` on
the first attempt. A standalone Lean run approved its three
safety sites. The assembled module had 628 approved sites and
399 elided checks, retained in forced mode. These counts do not
prove the starts, carry, native code or calling convention. A
malformed row can leave a partial prefix. Count 129 refuses the
window before the host consumes that prefix. The generated Rust
binding separately rejects lengths above u32::MAX and maps native
status errors. In the measured Arm64 objects the default function
returned status zero. The forced build also contained a bounds
trap path. Neither contained a fuel exhaustion return. A failed
host assertion or binding error aborts the pinned release build.

[observed] The [shared declaration](../examples/line_break/shaping_words.rs.in)
names the masks on both sides. Renaming them left the normal
and forced objects byte-identical to their respective first
builds. The K loop is 31 lines. It takes 206 lines of Rust
to project inputs, preserve failure order, schedule work and
consume the outputs. The local narrow-row trial rejected
`Slice[u16]` with LSR0101, unknown type.

[inferred] The single exclusive edit and explicit carry were
easy to write. The packed interface and error ordering cost more
to author than the direct Rust loop. A native 16-bit element
would halve this array, but would still require the projection
pass. Defer a language proposal until a comparison can separate
the cost of row width from constructing the rows. The existing
[record loan](0038.003-record-loans.rfc.md#row-contract) requires
a stable numeric layout that these Rust types do not promise.

### Performance of shaping run selection

[observed] The 12 primary inputs include short labels, mixed
prose, decorated boxes, long plain text, style changes, CJK,
emoji, combining marks, a late direction change, alternating
directions and tabs, right-to-left text and editor controls.
All six builds agreed on the spans, fallback targets, itemization,
five layout widths and four layout budgets. On an M5 Ultra the
study used 18 shuffled pairs in opposite orders for each of two
link orders. Ranks 5 and 14 of paired K time changes had to clear
both 3% and the two absolute duplicate K endpoints in the same
direction on both links. Each entry counts faster / unresolved /
slower for K. Shared load, multiple comparisons and deterministic
shaping limit inference. See results/complete.md and results/noise.csv.

| Stage | Shipping | Prior port | Packed Rust | Direct Rust | Forced K |
| --- | --- | --- | --- | --- | --- |
| Scan | 9/2/1 | 9/2/1 | 0/12/0 | 2/8/2 | 0/12/0 |
| Scheduled scan | 9/2/1 | 9/2/1 | 0/12/0 | 1/10/1 | 0/12/0 |
| Public itemizer | 2/10/0 | 2/10/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Scheduled itemizer | 4/8/0 | 2/10/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Preparation | 0/11/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Layout | 1/10/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] The prior port ends at mixed paragraph output. Packed
Rust uses the same adapter and a checked Rust compaction loop.
The revised direct Rust control batches charges, caches isolation
and uniform metric equality and advances the edge cursor without
building input words. It charges through the next boundary. All
three candidates retain earlier K stages.

[observed] On mixed prose the scan took 1.78 µs on the default
link, 66.3% less time than shipping and 24.6% less than direct
Rust. Against direct Rust the two links gave rank intervals of
−29.8% to −14.1% and −30.6% to −17.3%. K also won on combining
marks. It took 19.9% and 25.0% longer on short labels and 50.7%
and 48.7% longer on decorated boxes. Alternating directions with
tabs took 38.8% and 42.1% longer than shipping.

[observed] Public itemization took 38.9% and 38.3% less time
than the prior port on long plain text and 28.8% and 30.6% less
on a late direction change. The full experimental pipeline beat
shipping by 10.7% and 12.0% on long plain text. It lost 18.9%
and 15.3% on decorated boxes. Short-label preparation also lost
16.9% and 22.7% to shipping. None of the preparation or layout
comparisons with the prior port cleared the noise rule.

[observed] On explicit levels K removed one heap request and
saved 2 to 5,400 peak requested bytes in itemization. Both new
Rust controls did too. Preparation can already omit levels.
Its peak and the layout peak matched the prior port. The first
adapter's itemization future used 1,736 bytes. Revised versions
with 32, 64 and 128 cells used 1,360, 1,488 and 1,744 bytes,
against 1,240 shipping and 1,208 direct Rust. The five-pair
window comparison was noisy. Native object text grew from
30,732 to 30,964 bytes and the timing executable from 946,864
to 946,944 bytes relative to the prior port. Native stack peak
was unmeasured.

[inferred] Retain 64 cells as an experimental compromise, with
half the first scratch footprint and room to amortize native calls.
The same packed algorithm in Rust remained unresolved throughout.
The timings support combining the passes on long text. They do
not establish a K code generation advantage. Keep shipping Rust.
Continue into script selection and splitting fallback results.
Revisit the cost of short spans, dense direction changes and
decorated boxes when profiling the integrated subsystem.

## Ordered script selection

[observed] The [new K code](../examples/line_break/scripts.lsrk.in)
chooses the writing system of a run in Exact3 c412b1a3. For example,
the closing parenthesis in `a(א)` takes Latin from the opening
parenthesis. The committed byte offset stays just after the Hebrew
letter. In `a༺א༻` the last bracket takes Tibetan from the opener and
advances the offset to the end. The bracket has a specific primary
script of its own. Unicode's Inherited property is separate from
bracket inheritance. An inherited mark can constrain a run through
its script extensions without advancing the offset.

[observed] A new input filters the current list in place, keeping
the older order. The first survivor wins a tie. If nothing survives,
the previous first choice wins the previous run, and the new list
becomes current. A neutral row does nothing. The output replaces
consumed rows with pairs of exclusive end and winner. Neither
compaction writes ahead of its read position.

[observed] The [Rust adapter](../examples/line_break/scripts.rs.in)
reads Unicode tables, owns the output, choices and bracket stack,
converts cells to bytes and handles scheduling. It sends up to 128
rows and 256 pool bytes per call. A closing bracket can need output
from the current window, so it starts a new window. It inherits only
from a completed run. The first cell and extra bracket pops each
pay a charge. `Work::uninterrupted` gives 255 minus the current
balance on the scheduled path. The adapter can therefore charge
the remaining cells together without crossing a checkpoint.
The mutable loans end before any suspension. As in Rust, filling a
long completed run can still do substantial work in a single poll.

[observed] The [integration](../examples/line_break/scripts.patch)
keeps font fallback and storage in Rust. The [generator](../examples/line_break/prepare.rs)
now derives the maximum list length from all Unicode 18 scalars
and compares it with the [shared limit](../examples/line_break/script_words.rs.in).
A 22-entry control failed before emission. There are 111 distinct
multiple-choice lists among 455 scalars, with 23 entries at U+0965.
The numeric interface reserves 1 through 176, including one value
unused in these lists and singletons. Inherited, Common and Unknown
are outside the range. The trusted producer supplies order, uniqueness
and commitment. Duplicate numeric IDs alone do not cause refusal.
A malformed row can leave both mutable inputs partially changed.
The adapter asserts on `SCR_BAD` before decoding anything. This is
an internal invariant failure, separate from a font refusal.

### Script selection review and checks

[observed] [Astra](reviews/0038-scriptchoice.astra.md),
[Fable](reviews/0038-scriptchoice.fable.md) and
[Neon](reviews/0038-scriptchoice.neon.md) independently reviewed
the same first version and five-pair survey. All advised keeping
Rust in production. The follow-up named the bit fields, made ID
and refusal checks explicit in release mode, moved work accounting
outside the assertion and added an inline-closing Rust comparison.
An inherited ASCII closer immediately before a second closer or
at the end of a budget uses one word and no pool. The general path
keeps initialized scratch. Uninitialized storage would require
a separate safety argument.

[observed] The [tests](../examples/line_break/scripts_tests.rs.in)
compare a sweep of 1,112,064 scalars in chunks against the independent
open-bracket search in Exact3. The ordered transition closure uses
387 states and 288 inputs, or 111,456 pairs. Nonempty inputs also
run between neutral rows with a commitment flag and any list placed
at the end of the pool. The last legal 23-entry offset is 233.
Offsets 234 and 255 fail for a full list and a pair respectively.
Tests also cover a closer in an unfinished run, all 256 starting
balances, 1,184 pending job drops and rejection after partial output.

[observed] With and without check removal K passed 216 debug
library tests, 264 release tests and three full Unicode tests.
The three alternative Rust scans passed the release and Unicode
suites too. The two Rust scans using direct table values exercised
their own scalar sweep and balance tests. Their raw ABI tests
still called K. Seven builds matched complete dumps for 12 inputs,
five widths and four budgets. Six builds including shipping agreed
on poll counts and remaining credit in 768 standalone cases.
In 672 integrated cases they agreed on 34,272 fallback targets,
outcomes and 112 refusals. All request polls matched the prior
port. Relative to shipping, the earlier shaping change still
advances 20,400 requests by up to three polls.

[observed] Expressing the ordered filter in K was straightforward.
Describing three kinds of packed data and repeating loop guards
took more effort. In the original nested loop Lean lost lower
bounds on `i` and `ends`. A separate transition helper restored
20 of 20 safety sites locally and 648 of 648 in the module.
The normal build elided 417 checks. The forced build kept all
417. The selector certifies no allocation and no trap. Those
claims exclude the host and establish neither functional
equivalence nor machine code correctness.

[inferred] No new syntax or verifier rule earned a sub-RFC.
The helper separates a useful operation, and most complexity
comes from projecting Rust data into K. Revisit packing when
the script choices and font runs can share storage.

### Script selection measurements

[observed] The local packet Laser-Scripts.Cts1nv holds the early
and revised versions, common review input, paired timings, memory
measurements, tests and replay scripts. See results/complete.md
and results/noise.csv. On Apple M5 Ultra each input and stage used
18 reversed pairs on each of two link orders. Both rank endpoints
5 and 14 had to clear 3% and both absolute duplicate endpoints
in the same direction on both links. The deterministic shaper,
shared host, overlapping example build on the first link and
multiple comparisons limit inference. Open includes noisy ties.
The prior port ends at shaping boundaries. Packed Rust uses the
same adapter. Batched Rust reads script values directly. Direct
Rust also removes window boundaries and closes brackets inline.

[observed] Counts give faster, open and slower for K out of twelve.

| Stage | Shipping | Prior | Packed Rust | Batched Rust | Direct Rust | Forced checks |
| --- | --- | --- | --- | --- | --- | --- |
| Script selection | 1/2/9 | 1/3/8 | 0/10/2 | 0/1/11 | 0/0/12 | 0/12/0 |
| Selection with charges | 1/4/7 | 1/5/6 | 0/10/2 | 0/2/10 | 0/1/11 | 0/12/0 |
| Public itemization | 4/6/2 | 1/4/7 | 0/12/0 | 0/1/11 | 0/2/10 | 0/12/0 |
| Scheduled itemization | 7/5/0 | 1/5/6 | 0/11/1 | 0/2/10 | 0/4/8 | 0/12/0 |
| Preparation | 4/6/2 | 0/12/0 | 0/12/0 | 0/10/2 | 0/10/2 | 0/12/0 |
| Preparation and layout | 8/2/2 | 0/12/0 | 0/12/0 | 0/11/1 | 0/12/0 | 0/12/0 |

[observed] On combining marks selection took 12.2% and 14.3%
less time than the prior Rust selector, yet took 57.4% and 53.4%
more than Direct Rust. With deeply nested brackets it took 52.0%
and 51.4% more than Direct Rust. Public itemization lost 22.9%
and 19.0% to the prior port on that input. Even against Packed
Rust the K selector took 10.7% and 9.9% longer on long plain text.

[observed] The whole pipeline including previous K work took
11.0% and 11.8% less time for preparation and layout than shipping
on long plain text. Rank intervals were −13.1% to −10.4% and
−12.7% to −10.3%. It took 20.0% and 19.5% longer on decorated
brackets and 13.3% and 13.0% longer on short labels. Replacing
only the selector established no layout speedup on any input.

[observed] Dense extensions went from 641 to one allocation
request in selection. All three alternative Rust versions matched
that result. The request savings survived layout. Peak requested
bytes fell by up to 96 in selection and stayed unchanged in
integrated runs against prior. Live requested bytes returned to
entry after completion and cancellation. The itemization future
stayed at 1,488 bytes against 1,240 shipping. In the alternate
Arm64 link the Rust scan and apply functions reserve 976 and 128
stack bytes. The K selector reserves 64. These individual frames
do not measure peak stack. Native object text grew from 30,964 to
32,332 bytes and the default timing executable's text from 609,548
to 615,116 bytes.

[inferred] Retain this as a differential reference. Keep Rust
shipping. The direct controls put a high price on projection and
short calls. Even matching the packed loop would leave most of that
cost. Next port the split of fallback font results by script and
stitch adjacent windows. Once those consumers are together, test
sharing ordered table data and consuming run ends directly, with
the same ownership and refusal checks. Recheck short labels,
brackets and dense extensions before considering adoption.

## Font fallback runs

[observed] The [itemizer change](../examples/line_break/fallback.patch)
connects [script selection](#ordered-script-selection) to font
fallback in Exact3 c412b1a3. The shaper still returns byte ranges
with fonts. K decides where to start runs inside each answer.
Rust checks the answer, maps bytes to cells, supplies the previous
script when a join is eligible, and stores the typed runs. A new
range in the same answer forces a new run even if its font matches.
The first range of another request can continue the previous run
only if the whole font instance and script agree.

[observed] The [script column](../examples/line_break/scripts.rs.in)
uses one-based IDs with zero for Common. The previous enum also
took one byte. Keeping the IDs through fallback avoids decoding
and re-encoding an entire column. K borrows them synchronously.
No reinterpretation, staging array or borrow across suspension
is needed. The [adapter](../examples/line_break/fallback.rs.in)
decodes a script when constructing a run. The caller charges each
answer before validating it and the first cell before lending
the remaining uninterrupted span. After each return it bills
the other consumed cells without crossing the next checkpoint.

### Font fallback review and revision

[observed] [Astra](reviews/0038-fontruns.astra.md),
[Fable](reviews/0038-fontruns.fable.md) and
[Neon](reviews/0038-fontruns.neon.md) independently reviewed the
same first version and five-pair survey. All three requested a
revision. The original mask processed up to 64 cells per call.
On long plain text it took 122.4% more time than fused safe Rust,
57.9% more with scheduling. All three asked to skip uniform spans
and challenge the Rust comparison. The revised
[K function](../examples/line_break/fallback.lsrk.in) compares
four words at a time with the first byte repeated. It consumes
a uniform prefix of at least two complete 32-byte blocks in one
call. Otherwise it marks changes in up to 64 cells, one bit per
cell. The caller advances by the returned length.

[observed] Explicit counted loops, wrapping arithmetic and named
arguments worked. The extra bounds guards made this less direct
than Rust's chunk iterator. The first version returned zero on a
failed guard, indistinguishable from a valid continuation mask.
The revised function reports zero progress on failure. A failed
uniform probe falls back to ordinary masks. The bridge asserts
progress, the first bit, mask width and both absolute byte ends in
release builds. Invalid host replies and failed bridge invariants
can still panic in Rust.

[observed] The revision exposed a real failure. The host can
choose a font for an entire grapheme from its first scalar.
A one-byte request for an ASCII letter with 8,193 following
combining marks then covered 8,194 cells. The synchronous path
passed too many cells to K and panicked on zero progress. The
caller now separately limits the loan to 4,096 cells. The
regression changes script exactly at the cut and checks the
absolute output ranges, omitted tail and following character.
The packet retains the failing log and the intermediate sources
under `results/trials`.

[inferred] Keep the narrow read-only interface. The two-field
return separates progress from the mask and expresses long
uniform spans without caller scratch space. No syntax extension
or change to the verifier is justified by this example.

### Font fallback evidence

[observed] The [tests](../examples/line_break/fallback_tests.rs.in)
cover all byte pairs in each of eight positions, all 16-cell
patterns over two labels, high bits, unaligned windows, every
uniform length from 64 through 4,096 and every position for a
single changed byte in 4,096. A separate scalar oracle checks
24,300 partitions across one- through four-byte UTF-8 scalars,
including same-font reply boundaries and size changes. Other
cases exercise nonzero origins in 1,024- and 1,025-cell flows,
invalid later replies and a style split inside a grapheme.

[observed] Ordinary and forced K each passed 231 debug library
tests, 279 release tests and three separately invoked full Unicode
tests. The main release run ignored seven tests. The extra runs
cover 19,346 line break cases, 91,707 bidi character cases and
490,846 bidi rows in 770,241 paragraph modes. Five Rust controls
passed the same release suites. The four controls without a mask
still exercise native K in the raw mask unit tests only for this
section. Integration tests exercise their own implementations.

[observed] Across all nine builds the fallback probe agreed on
the runs, targets, polls and remaining work in 1,024 schedules,
including the giant grapheme. Eight malformed responses at five
starting balances agreed on failure category, call count and
poll. Another 672 whole itemizations included 112 refusals.
Together the two valid-input probes recorded 49,632 host calls
per build. Against the previous port all request polls agreed.
Against shipping, 20,404 calls occurred one to three polls earlier,
also true before this change. No poll issued two requests.

[observed] The detached [Lean model](../examples/line_break/Fallback.lean)
checks the eight-byte calculation against eight scalar comparisons
using the native bit-vector decision procedure. The translation is
manual. It leaves the forced seam, loop, tail, prefix scan, host
and linked code outside the theorem. The K verifier approved all
21 sites in isolation and 669 in the assembled module, reporting
115 of 124 functions verified and 15 proved postconditions.
Ordinary builds elided 436 checks. Forced builds emitted all 436.
The standalone object text grew from 32,332 to 33,724 bytes and
the default benchmark text from 617,468 to 619,324 bytes against
the previous port. Shipping benchmark text was 549,384 bytes.

### Font fallback measurements

[observed] Local packet `Laser-Fallback.gjaHUf` contains the
reviewed snapshot, final patch, tests and measurements on an
Apple M5 Ultra. `results/complete.md` gives all 12 workloads
and six stages. `results/noise.csv` gives both link orders.
The deterministic shaper is a reproducible host substitute.
Section includes host calls, validation and storage for one
preclassified span. Paid adds checkpoints. Public and scheduled
run itemization. Prepare and full include the previous K ports,
with layout added for full. All nine builds matched the output
dumps on both links, including five widths and four work budgets.

[observed] Prior retains Rust fallback after the earlier K ports.
Aligned replaces only this K computation with equivalent safe
Rust. Direct walks labels, fused skips 16 equal labels at a time,
capped limits that loop to 64 cells, and wide emits changes
directly from eight-byte comparisons. These all retain earlier
K work. Each comparison uses 18 pairs with reversed order per
link. Both links must clear the larger of 3% and the absolute
duplicate-process endpoints at ranks 5 and 14 in the same
direction. Open comparisons do not establish parity.

[observed] The itemization future is 1,464 bytes, 24 smaller
than prior and 224 larger than shipping. Completed fallback had
identical allocation counts and peaks across builds. The 107 cut
positions include zero polls and completion. Against both Rust
fallbacks K had one more private run at 37 cuts. At 17 it had
already made one additional allocation, with up to 640 extra
requested bytes live. It can start a run before its end is known.
All measured cuts returned to entry live bytes after teardown,
also when dropping whole itemizations at every suspension.

[observed] Across the six stages completed allocation counts
and peaks matched prior. Full layout against shipping ranged
from 665 fewer to 35 more allocator calls and 14,968 fewer to
eight more peak requested heap bytes. These measures exclude
caller storage, stack, allocator overhead and resident memory.

[observed] Counts below give faster, open and slower out of 12.
The previous port and the five equivalent controls all include
the upstream changes to script selection and shaping.

| Stage | Shipping | Prior | Aligned | Fused | Direct | Capped | Wide |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Section | 11/1/0 | 11/1/0 | 1/11/0 | 7/4/1 | 10/2/0 | 10/2/0 | 7/5/0 |
| Paid | 11/1/0 | 11/1/0 | 0/12/0 | 7/4/1 | 9/3/0 | 10/2/0 | 6/6/0 |
| Public | 4/6/2 | 2/10/0 | 0/12/0 | 0/12/0 | 0/11/1 | 0/11/1 | 0/12/0 |
| Scheduled | 6/5/1 | 2/10/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 1/11/0 |
| Prepare | 3/8/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Full | 7/3/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] On long uniform text this section took 37.8% less
time than fused Rust on the first link (36.3–41.7% less at
the two ranks) and 37.5% less on the second (35.5–39.8%).
Against aligned Rust the reductions were 25.7% and 19.2%.
Scheduled fallback saved 19.6% and 20.3% against fused with
the comparison against aligned still open. For the many-reply
case the section took 11.8% and 12.1% longer than fused.
Check removal alone cleared no comparison.

[observed] A supplementary single-link repeat with fresh processes
per pair (`results/repeat.csv`) compared the revised K path
directly with the reviewed binary. On long uniform text the
section took 73.9% less time, or 45.4% less with checkpoints.
Many small replies cost 5.8% and 5.3% more respectively.
On that input prior had taken about 60% longer than shipping
in the first survey despite identical fallback source. Both
executables reproduced their own original text hashes. In the
repeat prior took 0.3% more at the median, but even two processes
running that very same binary differed by 59.1% in one pair.
The cause is unresolved. Do not credit K with the outlier.

[observed] Versus the preceding port, public itemization took
28.3% and 29.7% less time on long plain text and 8.6% and 8.7%
less on prose. Scheduled savings on those workloads were 32.3%
and 32.8%, then 12.2% and 12.0%. No full layout comparison
against prior cleared the rule. Against shipping the combined
port saved 13.1% and 12.3% on long plain text. Short labels
took 18.2% and 18.4% longer and brackets 21.2% and 19.2%
longer. Accented prose, emoji and editor text remain open.

[inferred] Keep the revised K path for the port. Much of the
gain over shipping is also available in safe Rust with the same
algorithm. The mixed pipeline still misses parity and Rust
stays in production. Next connect the itemizer's inline box
edges to the existing shaping decisions. Preserve the pairing
of each opener with its closer, including an end decoration
that forces a split at both sides. Profile short calls and
bracket handling in the integrated optimization pass.

## Paired inline edges

[observed] In Exact3 c412b1a3 a decoration on a closing edge can
also break shaping at the opening edge. Padding, border and margin
are tested separately. A negative margin can cancel a border's
advance and still require a split. Alignment other than baseline
also splits at a start. The old itemizer tracks an opener stack
and later walks the box parents again to build contexts.

[observed] The [K loop](../examples/line_break/edges.lsrk.in)
pairs the edges and supplies parent IDs for both sides. The
[caller](../examples/line_break/edges.patch) retains the typed
[adapter](../examples/line_break/edges.rs.in) in Rust. Absolute
byte offsets stay full width. Rust computes the original sum of
three floating-point widths and the separately saturated typed
decoration. It fills cells before applying each edge, so
coincident edges and zero-length boxes keep source order.
A stray close has no owner and keeps its own split flag. An
unclosed box extends to the end of the paragraph.

[observed] The private column uses one u64 per emitted edge. A
link counts emitted edges and a box ID counts starts. Each starts
at one. K carries the top, active ID, box count and split count
between windows. A closer may change bit zero on an earlier
opener. Consume split positions only after the last visit.
The first charge precedes a loan of at most 4,096 source items,
including ignored events. Once scheduling is enabled the balance
cuts that to at most 256. There is one counted K iteration per
emitted row, with at most one earlier opener read and update.
The exclusive loan ends before suspension. Above 2,147,483
source events Rust pairs using full-width indices.

### Inline edge review and revisions

[observed] [Astra](reviews/0038-edgeplan.astra.md),
[Fable](reviews/0038-edgeplan.fable.md) and
[Neon](reviews/0038-edgeplan.neon.md) independently recommended
revision. Their input included a five-pair survey with builds in
progress. The panel flagged stale state, redundant parent loads,
costs attributed to K that safe Rust shares, and a public
itemization regression obscured by the isolated results.

[observed] The revised encoding tags opening rows and stores
the parent directly, removing the dependent load of a second
opener. A top pointing at a closer now fails when popped.
A fresh-looking fabricated prefix can still pass. Resume only
with the preceding successful result and its unmodified prefix.
Discard the whole column after failure. This is an internal
interface. Broken transport, bad state or a failed owner check
can panic in the adapter. These differ from a host refusing a
font request. Keep the release checks that compare IDs with
the active box and its parent. The safety proof alone cannot
justify their removal.

[observed] All revised paths including the optimized Rust
alternatives use the exact box count to reserve final storage.
They drop the scratch before the last context fill and avoid
the second box copy. Publication retains the charges of
`Parts::gather`, including one part for an empty list. The
reference through the previous port retains the original gather.

[observed] Writing the counted loop and exclusive loan in K
was straightforward. The shifts, casts and positional u32
arguments take more care to review. The first attempt left a
masked addition unproved. A conditional increment and an
explicit bound proved. The final isolated function passed 10
of 10 safety sites. The combined module passed 679 of 679 and
15 postconditions, with 116 of 125 functions reported verified.
Ordinary and forced builds elided or emitted 446 checks. No
functional theorem about edge pairing or native code follows.

[inferred] Keep the sentinel internal and the constants named.
A record argument and a narrower scratch format are worth
comparing if more users need this representation. No language
change yet. Retain the range checks until a proof covers the
exact replacement. The host still owns its typed buffers.

### Inline edge checks

[observed] The [tests](../examples/line_break/edges_tests.rs.in)
compare all 87,381 streams of up to eight raw events against
a stack model at every pair of ordered cuts including equal
cuts, 3,679,725 partitions. Further checks cover random multiple
windows, malformed links, ignored-only windows, unclosed and
unmatched boxes, nonzero offsets above u32 on 64-bit hosts,
depth 16,385, signed width extremes, and both sides of a
reduced cutoff. Synthetic offsets can exceed the paragraph.
Only the original cell lookup clamps those.

[observed] Ordinary and forced K each passed 242 debug library
tests and 290 release tests including integration tests. Seven
were ignored by default. Three separately invoked Unicode tests
covered 19,346 line cases, 91,707 bidi character cases and
490,846 bidi rows across 770,241 paragraph modes. Three Rust
controls passed the release suites too. The raw link
tests in the direct and fused controls still call K. Their
itemization paths exercise the respective Rust replacements.

[observed] In local packet `Laser-Edges.15kU5a` all seven builds
matched typed results on 23 further flows, including the splits,
poll count and remaining credit for all 5,888 starting cases.
For the 115 scheduled whole itemizations, results matched
shipping. Polls and residual balances matched the previous port,
20,327 polls in total versus 20,860 for shipping. The drop
probe checked 1,141 cuts including completion per build, with
unchanged fragment counts, empty release queues and entry live
bytes after drop. This covers every cut on those flows. It does
not establish a general theorem about cancellation.

### Inline edge measurements

[observed] The packet contains `results/complete.md`, both links
in `results/noise.csv` and the reproduction scripts. Measurements
on an M5 Ultra use two no-box controls and ten box cases, a
different mix from the preceding fallback study. All builds
matched output dumps across five widths and four budgets on both
links. The deterministic shaper is a stand-in for a platform host.
Eighteen pairs per link reverse process order. Both ranks 5 and
14 must clear the larger of 3% and the magnitudes of the duplicate
process endpoints in the same direction on both links. The table
gives faster, open and slower out of twelve. The rule classifies
differences. An open result supplies no affirmative parity evidence.

[observed] Prior retains earlier K work through fallback.
Aligned replaces only the packed K operation with safe Rust.
Direct reserves typed edges and retains the original stack.
Fused reuses its link vector for split positions. All three
retain the previous K stages and fill reserved boxes directly.
Section includes contexts and publication. Paid adds scheduling.
Public includes grapheme discovery. Scheduled takes the supplied
bounds. Full includes preparation and layout.

| Stage | Shipping | Prior | Aligned | Fused | Direct |
| --- | --- | --- | --- | --- | --- |
| Section | 12/0/0 | 12/0/0 | 0/12/0 | 0/7/5 | 1/8/3 |
| Paid | 9/3/0 | 9/3/0 | 0/12/0 | 0/12/0 | 1/9/2 |
| Public | 3/2/7 | 4/8/0 | 0/12/0 | 0/12/0 | 0/11/1 |
| Scheduled | 1/2/9 | 0/3/9 | 0/12/0 | 0/12/0 | 0/12/0 |
| Prepare | 2/9/1 | 1/11/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Full | 0/2/10 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] The two controls without boxes never invoke the K
edge loop. The faster isolated stage there reflects host changes.
No comparison with aligned or forced cleared the rule. On 129
nested boxes the section saved 22.1% and 22.2% over prior on the
two links. The corresponding public itemization savings were
19.9% and 19.6%. The scheduled job took 15.1% longer (ranks
13.8–15.4%) and 35.8% longer (32.1–36.9%). On paint-only
boxes public saved 8.1% and 10.6% but scheduled cost 22.6%
and 12.5% more. This matters because paragraph preparation
uses the resumable entry point.

[observed] The panel's survey had shown public regressions of
61.3% and 52.0% on those two cases against prior. The supplementary
18-pair default-link repeat in `results/repeat.csv` reproduced
the direction on the reviewed binary, with even larger medians.
The revised binary reversed that result and lost scheduled time.
The public benchmark computes grapheme bounds. Scheduled starts
with bounds, creates an arena and polls the future. Neither route
changed its benchmark body between builds. Both use the same
itemizer. Isolated paid projection got faster on both inputs.
The controls and link sensitivity preclude assigning the reversal
to the K loop or to any one compiler optimization.

[observed] Full layout was slower than shipping on ten cases.
The bracket case took 25.9% and 20.9% longer. Nested boxes and
prose remain open. No full-layout change against the preceding
port cleared the rule. Counts from the previous font study cannot
be compared as a time series because the inputs differ.

[observed] On nested boxes, section allocation calls went from
25 in prior to 12 in the reviewed build to five after revision.
Peak requested heap went from 48,248 to 42,840 to 20,312 bytes.
Aligned Rust matched the new figures. Fused used four calls and
19,624 bytes, with up to 2,768 bytes less peak across all cases.
The itemization future is 1,376 bytes, down 88 against prior and
up 136 against shipping. Full layout used 58 fewer to 30 more
allocator calls and 8,576 fewer to 104 more peak bytes against
shipping. These exclude caller storage, stack and allocator
overhead. The K object text grew by 548 bytes and the default
benchmark text by 832 bytes against prior.

[inferred] Keep the revised path for experimental integration.
The reservation win is shared with Rust. Investigate scheduled
execution across the whole itemizer, including the cost of
suspending with live buffers, before pursuing a faster packed
loop. All primary workloads still require at least parity for
production. Retain shipping Rust.

### Owning itemization

[observed] In the pinned Exact3 tree `text/engine/src/lines/prepare.rs`
lines 275–277 supply a flow, styles, resolved direction levels,
grapheme starts, a font host and work state. The consumer receives
runs, the committed byte position, edges, boxes and contexts.
The experimental `itemize_steps` still drives all stages in Rust.
The [script adapter](../examples/line_break/scripts.rs.in) owns the
bracket stack. The [shaping cursor](../examples/line_break/shaping.rs.in)
retains an unfinished run. The [fallback loop](../examples/line_break/fallback.patch)
chooses font request ranges, validates replies and authorizes
joins. Rust decides when to pause, when to refuse and when to
publish. The four K functions cannot yet run this job together.

[observed] The separate `src/calls.sh` build counts entries at
these four Rust wrappers in `results/calls.csv`. Public itemization
of two ordinary letters invokes K three times. The 816-cell
bracket case invokes it 322 times, 103 for script selection,
one for box edges, 13 for shaping starts and 205 for fallback.
It also requests 205 fonts. A 128-cell paint-only case has
256 edges and five K calls. These counts do not measure time
spent crossing the boundary or require that every crossing
disappear. Some correspond to real host requests.

[inferred] The next useful boundary is the entire itemization
job. Give K one resumable entry point. Start by moving the
unfinished run, request range, reply validation and continuation
position into K together. Let the caller supply storage, immutable
tables, work credit and actual font results. K should decide
which request is next, what to retain across a pause, whether
to stitch, and when the output is complete. Keep offsets and
IDs across calls and lend buffers only for each call.

[inferred] For experimental ownership, run the complete job from
the supplied inputs with the Rust itemizer absent. Compare all
five outputs, font request ranges and order, refusal position,
work accounting, cancellation and retained memory on synchronous
and scheduled inputs. A K dispatcher that still requires a Rust
loop to decide the next span would leave the same dependency.
Measure both the job and preparation with layout before making
a separate production decision. No change to shipping Exact3.

## Itemization job

[observed] In the experiment against Exact3 c412b1a3,
[the integration](../examples/line_break/itemizer.patch) removes
the Rust shaping cursor and the production `fallback_runs` loop.
[One K job](../examples/line_break/itemizer.lsrk.in) keeps the open
span across row windows, asks for a range of text, distinguishes
the bytes inspected from the grapheme covered, checks reply ranges
against host facts and decides the script and font joins. A
same-font reply can stitch across requests. Two adjacent answers
in one response still start separate runs. A zero-length budget
can refuse before the host receives a request. K chooses when the
last output mask is ready. Rust must consume it before publishing.

[observed] This is control of the run loop. The [Rust host](../examples/line_break/itemizer.rs.in)
still computes script and box data with K assistance, packs rows,
handles malformed lookahead, resolves Unicode and cell queries,
owns the replies and typed output, enforces work accounting, calls
the font service and gathers the result. K orchestrates the run
decisions given those facts. The two preamble acknowledgments
check ordering and count. They leave the script bracket stack and
box construction in the Rust adapters. The experiment leaves
shipping Exact3 unchanged.

[observed] Positions in compacted rows count cells from the
current window. Span and progress indices count cells from the
paragraph start. Byte positions in the job count from the span
start. Reply endpoints count from the request. An interior style
split can require a fresh grapheme table with its own origin.
The host retains the table, compacted rows and any remaining
replies across pauses. K retains numeric positions in a caller
record. Native loans end before suspension. The driver must
resume the exact job against unchanged inputs. A wrong event
poisons the job. The protocol cannot authenticate a stale row
prefix or detect a plausible but false host fact.

### Review and revisions

[observed] [Astra](reviews/0038-itemjob.astra.md),
[Fable](reviews/0038-itemjob.fable.md) and
[Neon](reviews/0038-itemjob.neon.md) independently recommended
revision after the first implementation and five preliminary
pairs. All three challenged the ownership claim, positional
payloads and number of native calls. Fable also raised eager table
queries and failure order. Neon highlighted the cost of inspecting
each reply. Astra requested cancellation accounting and a stronger
comparison with Rust. They assessed the initial measurements.
The input contained the aligned font mask and control selection
but omitted the other three Rust control bodies. Those bodies are
in the evidence packet.

[observed] The revision combines an exactly-one response with
its first charged reply, preserves segmentation before charging a
multi-answer reply, takes the known endpoint at a span end and
combines interior mapping with the first paid script batch.
A surplus answer after full coverage still fails. The adapter
skips the grapheme lookup at the end of the span and compares
font instances only on a possible join. The cut query still
supplies both neighbors and the first scalar width. The table
includes a final sentinel and the current offset is a scalar
start. A named reply helper isolates flag construction. The
[event constants](../examples/line_break/itemizer_words.rs.in)
come from one definition shared by the K generator and Rust.
The K helpers read clearly with named arguments. Reading the
generic event still requires the payload table. Binding fields
to locals and guarding widened sums recovered the safety checks
without introducing wrapping position arithmetic. Defer new
language syntax pending a second use with the same constraints.

[observed] With 816 cells and 205 requests, the public bracket
case entered K 322 times before this port, 1,145 in review and
735 after revision. Of the last 735, 631 enter the job, 103
select scripts and one pairs boxes. The many-reply ASCII case
fell from 408 to 289 total entries for 14 requests and 119 runs.
Two letters still take eight entries against three before.
These are counts from a separate build. They do not isolate the
time spent crossing the interface.

### Correctness and storage

[observed] `Laser-Itemizer.lDFldV` contains code, inputs and
reproduction commands. Normal and forced builds each passed 294
Exact3 tests plus three full Unicode tests and 246 debug library
tests. The release library also built without std. The assembled
Lean verifier accepted 709 of 709 safety sites. The normal build
elided 464 checks, the forced build kept 464. This certifies the
requested allocation and trap properties at the K boundary.
The behavioral comparison below is empirical. Neither the state
machine semantics nor the final machine code have a full proof.

[observed] `src/trace.sh` compared 1,024 isolated font jobs and
672 complete itemizations against shipping Rust, including 49,632
request ranges in order. All answers and refusal results matched.
The 55 malformed font probes matched error class, request count
and failure poll. The [protocol tests](../examples/line_break/itemizer_tests.rs.in)
also cover wrong order, excessive windows, invalid cell mapping,
full-width positions, malformed cuts and a grapheme clipped by
the end of the span. `src/extra.sh` compared another 55 boxed,
two-style cases including a split inside 513 combining marks,
second-request errors and truncated bidi levels. The truncated
input panics on indexing in shipping Rust and in the experiment.
It remains an invalid caller input.

[observed] The trace records the same request polls, final poll
counts and residual work as the preceding port, including the
forced build. Against shipping Rust, 20,404 requests occurred on
a different poll and 492 of 672 integrated jobs returned different
work credit. These differences predate the new loop. Total polls
were 62,982 against 63,285 in shipping Rust. Matching output
alone cannot settle scheduling compatibility.

[observed] `src/cancel.sh` checked 4,764 pending drop points and
60 completions for each experimental build, with five initial
work balances. Live requested bytes returned to baseline, fragment
counts stayed fixed and the release queue was empty. Every
recorded cut matched the preceding port for retention and costs.
The most heap retained while pending was 38,680 bytes against
31,664 for shipping Rust. The future grew to 1,496 bytes from
1,376 in the preceding port and 1,240 in shipping Rust. Peak
requested heap for complete scheduled calls reached 44,836
bytes against 45,348 for shipping. Counts exclude allocator
overhead, stack and caller storage. Normal K object text grew
by 2,000 bytes against prior.

### Performance and next work

[observed] See `results/complete.md`, `results/noise.csv` and
`method.md`. The 12 inputs match the font study. The isolated
section runs all fallback work on one prepared span. Paid enables
accounting and checkpoints. Public computes grapheme bounds.
Scheduled starts with supplied bounds and a work arena. Prepare
and full cover preparation and preparation with layout. Compare
the previous port and shipping Rust with three safe Rust controls
for shaping and fallback that retain earlier K work. Aligned uses
the same compacted row and script mask algorithms. Direct scans
scripts one at a time and fused also scans uniform 16-byte groups.
All use ordinary Rust control flow. A matching Rust event machine
and a tuned all-Rust replacement for earlier stages remain open.
This measures deployable alternatives and cannot attribute a
difference solely to code generation or native calls.

[observed] Each entry below counts faster, unresolved and slower
cases for K. Ranks 5 and 14 of 18 reversed pairs must both clear
the larger of 3% and the duplicate-process noise on both link
orders. These are descriptive ranges across pairs with no
multiple-testing adjustment. An unresolved result cannot justify
adoption.

| Stage | Shipping | Prior | Aligned | Fused | Direct | Forced |
| --- | --- | --- | --- | --- | --- | --- |
| Section | 10/0/2 | 0/0/12 | 0/6/6 | 4/3/5 | 6/4/2 | 0/12/0 |
| Paid | 10/0/2 | 0/6/6 | 0/6/6 | 2/6/4 | 4/6/2 | 0/12/0 |
| Public | 4/4/4 | 0/7/5 | 0/6/6 | 0/5/7 | 0/4/8 | 0/12/0 |
| Scheduled | 5/3/4 | 0/6/6 | 0/5/7 | 0/5/7 | 1/3/8 | 0/12/0 |
| Prepare | 3/7/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Full | 7/3/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] Full layout took 6.7% and 7.8% less time than shipping
Rust for prose across the two links, and 12.4% and 12.9% less for
the long paragraph. Two letters took 19.7% and 19.6% longer.
The mixed-script brackets took 20.6% and 24.2% longer. The full
comparisons against the previous port all remain open. The
different input mix prevents treating the seven wins here as
progress against the preceding box-heavy suite.

[observed] Every isolated span got slower against the previous
port. Six scheduled comparisons also regressed. Many short
replies cost 25.2% more time on the first link (ranks 24.0–26.1%)
and 21.7% more on the second (19.7–23.2%). The same workload
still beat shipping Rust by 21.1% and 21.8% when scheduled.
No forced-check comparison cleared the rule.

[inferred] Keep this as the experimental run controller and
retain shipping Rust. Better ownership requires moving the
decisions behind the host facts into K. First lend one bounded
batch of replies together with the corresponding text, cell
offsets and grapheme information. Have K consume up to the
current work credit, return validated output descriptors and
stop at the first fault. Compare with the existing request and
cancellation traces, especially with oversized graphemes. Keep
the real font service external. Remove the remaining script
stack, row packing and publication policy from Rust before
claiming the subsystem. Resolve scheduling differences and
demonstrate at least parity on every primary workload before
adoption.

## Batched font replies

[observed] Against Exact3 c412b1a3, [K](../examples/line_break/replies.lsrk.in)
now reads the request text and script column. It checks reply order,
coverage, UTF-8 endpoints and grapheme boundaries. It decides how
many replies and cells to charge and which runs to start or extend.
It can accept a reply on the last unit of work, suspend, then
continue without paying for that validation twice.

[observed] The [Rust adapter](../examples/line_break/replies.rs.in)
supplies a grapheme successor, the cell index at an endpoint,
its byte position and a complete font key. Exact3 stores face and
size bits as two integers in `layout/api/src/shaper.rs`. Equality
of the packed key must match equality of the typed value. Range
endpoints are untrusted. Lookups for a reachable prefix can still
be speculative. They depend on stable tables and safe lookups for
interior bytes. The caller must preserve the original reply vector,
flow, rows and unfinished job between calls.

[observed] The host prepays one unit before the native call.
K consumes up to 16 replies, 4,096 cells and 64 run starts within
the available credit. A descriptor carries a cell offset, slot,
extension flag and script ID. The adapter checks an extension
against the last typed run. A valid prefix can reach the private
job before a later error. No partially built paragraph escapes.
The font service, schedule, tables, typed allocation and final
publication still belong to Rust. No K loan crosses a suspension.

[observed] [Astra](reviews/0038-replies.astra.md),
[Fable](reviews/0038-replies.fable.md) and
[Neon](reviews/0038-replies.neon.md) independently reviewed the
first implementation and its five-pair survey. All recommended
revision. On the many-reply span the initial batch cut time by
28.8% against the previous K port but took 22.6% longer than
the fused Rust control. Paid overflow cost 61.5% more than prior
K. The first writeup understated the Rust gap.

[observed] Following review, the adapter uses one projected record
for a singleton and four output words for up to four cells. The
selected arrays then hold 56 bytes instead of 896. The maximum
remains 896 bytes. Actual stack frames and stores are unmeasured.
Projection stops when a reply reaches the request end or its cell
distance alone consumes all available credit. The wide scan now
works inside a paid subrange and handles the suffix in the same
call. The reviews precede these changes and the final measurements.

[observed] The [protocol tests](../examples/line_break/itemizer_tests.rs.in)
cover 130 combinations of output space and credit, a late overlap
on an alternating 70-cell prefix at all credits 1 through 73,
oversized graphemes, invalid mappings, excess replies and large
absolute ordinals. The adapter compares all pairs of 21 fonts,
including signed zeros and distinct NaN sizes. The assembled
module passed 749 of 749 Lean safety checks. The normal build
elided 489 checks and the forced build retained all 489. This
does not prove the run decisions, the host lookups or the linked
machine code.

[observed] The `Laser-Replies.kCJj8K` packet includes both
versions, controls and raw evidence. The final traces in
`results/traces` matched all 49,632 ordered request ranges
and 1,696 results against shipping Rust. The 55 isolated faults
and 55 additional integrated cases agreed on outcomes. Poll
placement and remaining work matched prior K. The inherited
schedule still differs from shipping for 20,404 request polls.
The cancellation probe covered 4,764 pending drops and 60
completions. Requested heap costs and drop records matched
prior. The suspended future fell from 1,496 to 1,464 bytes,
against 1,376 for aligned Rust and 1,240 for shipping.

[observed] Public native calls fell from 289 to 65 for 14
requests yielding 119 runs, and from 735 to 530 for 205 requests
with brackets. See `results/prior-calls.csv` from the preceding
job experiment and `results/calls.csv`. The latter case still
has 205 reply calls, one per request. Batching cannot eliminate
those calls while each response goes back through the host.

[observed] Compare the six stages defined in the
[previous study](#itemization-job) on the same 12 inputs.
The three safe Rust controls use an ordinary Rust loop for
shaping and fallback, retaining earlier K work. They include
aligned, scalar direct and wide fused variants. There is no
pure Rust replica of this particular event protocol. The
measurements include its projection and output conversion.
Each cell counts faster / unresolved / slower for K. Ranks
5 and 14 of 18 reversed pairs must both clear 3% and the
duplicate K noise on both links. No multiplicity adjustment.
See `results/complete.md` and `results/noise.csv`.

| Stage | Shipping | Prior | Aligned | Fused | Direct | Forced |
| --- | --- | --- | --- | --- | --- | --- |
| Section | 9/2/1 | 2/7/3 | 0/5/7 | 1/6/5 | 2/6/4 | 0/12/0 |
| Paid | 9/2/1 | 1/6/5 | 0/2/10 | 0/5/7 | 1/7/4 | 1/11/0 |
| Public | 4/5/3 | 0/12/0 | 0/9/3 | 0/10/2 | 0/9/3 | 0/12/0 |
| Scheduled | 4/6/2 | 0/12/0 | 0/9/3 | 0/3/9 | 0/8/4 | 0/12/0 |
| Prepare | 2/9/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Full | 2/8/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] On the many-reply input the isolated batch saved
23.8% and 21.9% against prior K across links. It still cost
23.2% and 26.5% more than aligned Rust. Paid overflow regressed
27.9% and 30.1% against prior K. Full layout beat shipping Rust
on CJK and combining marks, lost on short text and brackets,
and remained unresolved elsewhere. Brackets took 22.9% more
time on the default link (ranks 18.5–27.9%) and 24.6% more
on the second (21.3–27.7%). None of the full comparisons with
prior K cleared the noise rule. Whole-pipeline wins over shipping
include earlier K work and cannot be credited to this batch.

[observed] Against the [language objectives](0000.000-fire-goals.principles.md#laser-k-objectives),
K makes the loan lifetime and allocation and trap requirements
explicit. The numeric phases, repeated loop guards, width conversions
and descriptor layout still require hand coordination. One concrete
example came from the revised scan. The verifier left three bounds
or overflow obligations open for expressions involving a block
count, multiplication and an offset. Naming and bounding the word
offsets and iterating the tail directly closed them. This port
started from working Rust. It supplies no timed comparison of
authoring a new change from the same requirements.

[observed] The separate standalone build pilot in
`results/build-trial.md` changed the input limit of a small
fallback mask executable. Thirty pairs per mode on an M5 Ultra
balanced which language ran first. The development edit median
was 194.5 ms in K and 105.2 ms in Rust. The median paired ratio
was 1.85 with ranks 10 and 21 at 1.81 and 1.89. Clean development
took 195.3 versus 89.2 ms and clean release took 218.5 versus
110.4 ms. Every executable passed four output probes. Both paths
included linking. Laser reported 22 Lean approvals per build and
Rust had no equivalent proof stage. No phase breakdown identifies
the cost of verification here. These are standalone compiler
invocations with warm system tools. Exact3-scale clean and
incremental comparisons remain open.

[inferred] Keep the experiment available for the next port and keep
shipping Rust. First reduce the need to recreate typed host facts.
Try a stable borrowed view of positions on one real workload, then
compare the whole bridge with the best safe Rust loop. Preserve
late failure order, credit and loan bounds. Test whether the
same representation can remove the packed descriptor decoder.
Do not generalize that representation into a language feature
on the evidence of one adapter. Script stack management, row
construction and publication policy still need work before K
owns this subsystem. Scheduling and runtime parity remain open.

## Script bracket stack

[observed] K now decides which script a closing bracket inherits, even
when it must unwind a stack across several scheduler turns. The old
Rust selector searched a map and split the work at closers before
calling K. The [scanner](../examples/line_break/scripts_stack.lsrk.in)
takes up to 128 Unicode scalars, looks up ordered choices, tracks
primary commitment and maintains a stack with one head for each of
65 closing keys. Popping restores the previous head of the actual
opener. Only a settled run can override a closer. The scanner finds
it in the earlier output or the first end strictly past the opener
in this window. The closer keeps its own primary commitment.

[observed] The [adapter](../examples/line_break/scripts.rs.in) still
owns storage, scheduling, output fills and conversion to byte positions.
It lends at most 256 three-word frames at a time. Each cell costs one
unit, with another unit for each extra pop. A pending closer stays
unconsumed. K can ask for capacity, an earlier page or a different
history slice. Positions are wide even though individual loans have
32-bit lengths. All loans end before suspension. Discarding a full
retained part is charged. Dropping a job and filling a long output
range can still take unbounded synchronous time. A bad reply invalidates
the job. The interface assumes private state and matching history.
It cannot detect every plausible stale value.

### What changed after review

[observed] [Astra](reviews/0038-scriptstack.astra.md),
[Fable](reviews/0038-scriptstack.fable.md) and
[Neon](reviews/0038-scriptstack.neon.md) independently reviewed the
same initial implementation, research and five-pair pilot. All three
recommended revisions. The evidence below is the author's follow-up.
The packet `Laser-ScriptStack.rmoz4g` includes the original material,
the revisions and the commands to reproduce them.

[observed] The pilot slowed long ASCII selection by 63% against prior
K. The [generator](../examples/line_break/scripts_table.rs.in) now
packs Unicode 18 facts into 234 distinct pages of 128 single-byte
entries, using a local dictionary for exceptions. It checks assumptions
about ASCII and bracket keys. [Preparation](../examples/line_break/prepare.rs)
checks the 23-choice bound. Simple ASCII windows of at least eight
cells can bypass the general loop. A failed probe changes nothing.
Three initial heads and four frames suffice for shallow ASCII brackets.
The five constant tables total 40,737 bytes. Native object text including
constants went from 39,171 bytes in prior K to 120,832 in the pilot
and 82,700 after revision.

[observed] One pilot Rust selector took over 70 µs alone and under
24 µs inside itemization. Repeated launches with different program
name lengths changed the measured time of the same executable. The
cause remains open. The final comparison varied the length across
six groups of three reversed pairs per link, matching it within a
group across implementations. Both link orders must clear the larger
of 3% and the absolute duplicate-K noise endpoints at ranks 5 and 14,
and all twelve group medians must agree in sign. There is no adjustment
for multiple comparisons. An open result leaves parity unresolved.

### Checks and costs

[observed] Against Exact3 `c412b1a3`, both ordinary and forced-check K
passed 303 release tests plus three full Unicode runs, 255 debug tests
and a separate comparison of 160,962 transitions through the actual
`script_window` entry point. The older exported intersection helper
remains available for tests and is absent from the timed K executable.
The [stack tests](../examples/line_break/scripts_stack_tests.rs.in)
cover all 65 pairs, credit exhaustion, corrupted frames and wide
positions. A one-cell loan in the real adapter forces history retries
across pages. The inventory and short-sequence tests cover every
scalar and 262,144 short bracket sequences.

[observed] The seven implementations agreed on 1,696 outcomes and
49,632 font requests including text, style, language, ordinal and
range. All 55 isolated and 55 integrated malformed or tail cases
agreed where compared. Requests kept the prior K poll placement.
20,404 still occurred on a different poll from shipping Rust. The
integrated cancellation probe covered 4,764 unfinished K cuts and
60 completions. On four additional cases including 769 nested brackets,
all seven agreed on suspension counts at 256 starting balances. Dropping
at 9,044 suspended cuts per implementation, plus 1,024 before the first
poll, returned tracked live bytes to baseline.

[observed] Lean approved 815 of 815 portable safety sites. The ordinary
build elided 550 checks and the forced build kept all 550. The 15
existing postconditions are separate. These results leave the script
algorithm, table generator, host and machine code unproved.

[observed] Counts are faster / open / slower across twelve inputs.
Section measures selection, paid adds scheduler bookkeeping, public
and scheduled cover itemization, prepare covers paragraph preparation,
and full adds layout. Prior ends at the reply batch. Aligned uses the
same adapter and tables with a safe Rust scanner. Fused uses the compact
tables, direct cell reads, ASCII handling, dense heads, batched charges
and direct output in Rust. Direct keeps Rust's original Unicode queries
and ordered map. Each of those three changes only the selector in the
experimental pipeline. Forced retains checks across K.

| Stage | Shipping | Prior | Aligned | Fused | Direct | Forced |
| --- | --- | --- | --- | --- | --- | --- |
| Section | 10/2/0 | 11/1/0 | 7/5/0 | 1/2/9 | 9/2/1 | 8/4/0 |
| Paid | 10/2/0 | 11/1/0 | 7/5/0 | 1/2/9 | 9/3/0 | 8/4/0 |
| Public | 8/2/2 | 11/1/0 | 1/11/0 | 0/7/5 | 8/4/0 | 3/9/0 |
| Scheduled | 10/0/2 | 11/1/0 | 2/10/0 | 1/4/7 | 9/3/0 | 5/7/0 |
| Prepare | 6/5/1 | 4/8/0 | 0/12/0 | 0/12/0 | 2/10/0 | 0/12/0 |
| Full | 7/3/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] On brackets, public script calls fell from 103 to 8 and all
K calls from 530 to 435. Selection took 23.9% less time than prior K
on the first link (ranks 23.3–25.8%) and 25.6% less on the second
(22.8–26.7%). Against fused Rust it took 58.5% more (54.0–62.5%)
and 63.0% more (55.8–67.8%). K beat fused Rust on long ASCII by
27.3% and 22.9%. Full layout on brackets still took 22.4% and 20.0%
longer than shipping Rust, and short text took 18.6% and 16.8%
longer. No full comparison against prior K resolved. Whole-pipeline
wins over shipping Rust include earlier ports.

[observed] The itemization future stayed at 1,464 bytes against 1,240
shipping. Peak requested heap for bracket selection fell from 1,088
bytes to 944, while CJK rose from 1,136 to 1,480. The 769-deep case
fell from 34,548 to 20,196 bytes but made 25 allocator requests
instead of 13. The supplementary single-link selection medians there
were 23.1% below prior K and 86.5% above fused Rust. These heap costs
exclude stack, caller inputs, static data and allocator overhead.

### Authoring and compilation

[observed] The [language objectives](0000.000-fire-goals.principles.md#laser-k-objectives)
remain open. `edit` applies to one parameter, so both mutable buffers
had to be marked separately. The verifier needed a snapshot of the
choice count before iteration. Numeric guards, three-word frame
offsets and status codes still take manual coordination. This port
used existing Rust and gives no independent authoring time comparison.

[observed] Six alternating pairs on an M5 Ultra compared prior and
revised K after one warm-up pair. Median generation went from 32.6 to
64.0 ms. The escaped table literals contributed to growth from 128,860
to 299,346 source bytes. Median verification went from 818 to 860 ms.
Release static-library builds with Lean and ABI generation took 1,147
and 1,183 ms with fresh project caches, and 1,076 and 1,196 ms after
real edits to the fallback limit. Median paired changes were +3.7%
(range −26.4 to +10.1%) and +3.6% (−2.6 to +35.7%). Median edit peak
RSS rose from 97.3 to 100.9 MiB. A separate evidence check overlapped
some edit runs. The build differences are uncertain. Neither series
includes an application link or a matched Rust build.

[inferred] Keep this port experimental and keep shipping Rust. Apply
the [performance priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k)
by testing direct access to borrowed rows and output before investing
in a compiler pass. Compare with fused Rust, including the caller.
Look for recurring costs before proposing constant-table or frame
syntax. Host row construction, typed publication, scheduling differences
and integrated parity remain open. K does not own the entire subsystem.

## Borrowed script cells

[observed] The [previous port](#script-bracket-stack) copied scalar
values from Exact3 into a temporary array, wrote back run ends and
searched those ends to resolve earlier openers. This trial changed the
data flow with existing K features. See [when to stop tuning](0034.013-specification-driven-optimization.research.md#when-to-stop-tuning)
and the local evidence packet `Laser-CellLoans.rTuQET`. The Exact3
reference is c412b1a3. Shipping code is unchanged.

[observed] The [K scanner](../examples/line_break/scripts_stack.lsrk.in)
reads `SlabView[TextCell]`, a borrowed window of at most 128 two-word
records. It masks the low 21 bits of the second word for the scalar
and writes settled script IDs directly into the output. To resolve an
opener it reads earlier settled history, the script of the run that
crossed the start of the window or the local output. At most one such
run can close in a call. The [host](../examples/line_break/scripts.rs.in)
splits history from output, applies that prefix before a retry and
fills the final pending suffix. Loans end before suspension. A bad
step can leave partial writes. The caller must discard the entire job
and its buffers. No bound on the latency of a long fill or drop follows
from the window size.

### Review of cell borrowing

[observed] [Astra](reviews/0038-cellloans.astra.md),
[Fable](reviews/0038-cellloans.fable.md) and
[Neon](reviews/0038-cellloans.neon.md) independently recommended
revision. They saw a read-only byte view with a little-endian field
and a `zerocopy` derive. It exposed the representation and the
prototype added a median 4.52 seconds to a clean Rust host build
(range 3.98–5.10 seconds). Median peak RSS rose from 377 to 640 MiB.
The five-pair speed pilot overlapped builds and its duplicate control
was noisy. It informed no speed decision.

[observed] Dropped the byte view and dependency. The fixture now
[reexports the generated record](../examples/line_break/script_cells.patch)
as `Cell`. A [binding patch](../examples/line_break/script_binding.patch)
keeps the fields private, removes `Default` and restores the
[typed constructor and methods](../examples/line_break/cell_methods.rs.in).
Native words eliminate the byte offset and endian conversion. The
mask is checked against K. Rust still forbids unsafe code. The public
type identity changes, the binding exposes the tag and its accessor,
and the patch needs maintenance when regenerating the binding.
Only Arm64 macOS was tested.

[observed] Four alternating pairs for the provisional typed prototype
gave a median clean host build difference of −84 ms (−600 to +416)
and edit difference of −17 ms (−48 to +42). Clean peak RSS medians
were 382 and 380 MiB. Both host studies timed the Rust debug library
with K prebuilt and a Rust window-size edit. The second used a
provisional binding before the final fixture patch. These small
studies leave relative build speed open.

### Correctness and ownership with borrowed cells

[observed] Both ordinary and forced-check K passed 257 debug and 305
release tests plus three explicit Unicode runs each. The release runs
included 19,346 line-break cases, 91,707 bidi character cases and
490,846 bidi class rows. The production transition probe asserted
386 states × 417 inputs = 160,962 transitions. The [additional tests](../examples/line_break/scripts_stack_tests.rs.in)
cover all nine tags, supplementary characters, output limits, prefix
and local inheritance and pending spans through 8,192 cells. Raw C
tests checked four invalid scalars, an earlier growth request winning
over later failure, partial writes and intact canaries. Safe Rust
constructors exclude those malformed scalars.

[observed] The seven variants agreed on 49,632 requests in order and
1,696 answers after removing poll positions. K retained prior K's
schedule. Against shipping Rust, 20,404 requests still differ in poll
position. The integrated K drop probe balanced 4,764 incomplete cuts
and 60 completions. Four deep cases added 10,068 unfinished cuts per
variant, including 1,024 before a first poll. The cost and call probes
found no change in the number of K calls versus prior K. The bracket
case still crosses 435 times in public itemization and 438 when
scheduled.

[observed] Added loans made a frame-key subtraction harder to prove.
The early byte version had 817 of 820 safety sites approved. Extracting
`script_head` made the range check and conversion explicit. The final
module had 814 of 814 portable sites approved, with 548 checks elided
or all 548 retained in the forced build. The 15 existing postconditions
do not prove script contents, host cleanup, scheduling or native code.
The tests cover sampled behavior.

### Borrowed cell measurements

[observed] On an M5 Ultra, `results/noise.csv` records two link orders
with 18 reversed pairs and six launch groups each. Compare ranks 5
and 14 against the larger of 3% and the absolute duplicate K endpoints
for each link. Require all twelve group medians to agree in sign.
Each entry below counts **K faster / unresolved / K slower** across
12 inputs. There is no multiple-comparison correction. Unresolved
comparisons do not show parity.

[observed] Aligned uses the same host and loans with a safe Rust
scanner. Fused uses a direct safe Rust loop with the same table and
now also the bulk ASCII probe. Packed copies typed cells into a
1,024-byte source array once per window and reuses it on retries.
Forced keeps all K checks. These controls keep earlier K ports in
place. Shipping includes none of them. Section and paid cover script
selection without and with scheduling, public and scheduled cover
itemization, prepare adds paragraph preparation and full includes layout.

| Stage | Shipping | Prior | Aligned | Fused | Packed | Forced |
| --- | --- | --- | --- | --- | --- | --- |
| Section | 11/0/1 | 9/3/0 | 10/1/1 | 0/3/9 | 3/9/0 | 6/6/0 |
| Paid | 11/1/0 | 8/4/0 | 8/4/0 | 0/5/7 | 1/11/0 | 3/9/0 |
| Public | 8/3/1 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Scheduled | 8/3/1 | 1/11/0 | 2/10/0 | 0/11/1 | 0/12/0 | 0/12/0 |
| Prepare | 1/10/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Full | 2/8/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] On brackets, selection took 21.5% and 19.1% less time than
prior K (rank ranges 19.7–23.6% and 17.2–21.8% less). It took 24.2%
and 34.7% longer than fused Rust (22.6–26.6% and 29.4–38.1% more).
Copying typed records was inconclusive there. On long ASCII
(`overflow`), borrowing beat packed by 19.9% and 21.6%. Scheduled
itemization beat prior K by 18.0% and 14.9% on that input. The
single-link 769-deep stress case took 14.9% less selection time than
prior K and 59.1% more than fused Rust.

[observed] Full layout had no resolved difference against prior K.
Compared with shipping Rust, the whole experimental pipeline took
20.5% and 19.6% longer on brackets and 16.7% and 17.8% longer on
the short label. Earlier ports contribute to the wins on `overflow`
and `early`. The future still occupies 1,464 bytes against 1,240 in
shipping. Requested heap and allocation counts matched prior K for
all 72 input and stage combinations. Bracket selection used 944 peak
bytes and three allocations, full layout 207,304 and 2,827. This
excludes stack, caller inputs, static data and allocator overhead.

[observed] Six alternating pairs after warmup gave median prior and
new K generation times of 48.7 and 52.0 ms. Portable verification
took 853 and 847 ms. Release archives with Lean and ABI generation
took 1,016 and 1,036 ms with fresh caches, then 1,073 and 1,057 ms
for a fallback limit edit in a separate warm series. Paired build
changes were +0.1% (−4.1 to +43.4%) and −1.5% (−8.2 to +3.6%).
Median edit peak RSS was 101.8 and 101.9 MiB. Application linking,
matched Rust compilation and independent authoring time were unmeasured.

[inferred] **Keep the typed experiment and shipping Rust.** The
strongest comparison is against the fused loop. The difference
between aligned and fused Rust merits examining the host protocol
and data movement before specializing instructions. Inspect the
integrated bracket and short-label paths first. The explicit loans
worked well. Binding edits, repeated bounds, status values and
split responsibility for fills still make the port harder to author.
A range fill alone would leave scheduling and long-prefix costs open.
Defer changes to K syntax, verification rules and compiler passes
until we can isolate a recurring cost. Next, test constructing typed
rows in K against the same tags and reduce duplicated host decisions.
Rust still owns construction, storage, parts of publication and the
scheduler. Integrated performance and poll differences remain open.

## Whitespace and text cells

[observed] The [previous trial](#borrowed-script-cells) read completed
cells. This trial moves the whitespace decisions that create those
cells to [K](../examples/line_break/white.lsrk.in). Both the synchronous
`phase_one` entry and the owning paragraph preparation job in Exact3
c412b1a3 use this path. The local packet `Laser-Whitespace.7y5Hni`
contains the reviewed prototype, final patch, data and replays.
Shipping Exact3 is unchanged.

[observed] K recognizes the plain single-item fast path. In the
general path K computes the final scalar, cell tag, source span
boundaries and omissions, including CRLF, switches between whitespace
modes, spaces across placeholders and directional controls, and
adjacency to zero-width spaces. Rust still gathers rows, reduces
empty leaf boxes, publishes edges, allocates and fills the text,
source and style tables and drives the scheduler. The plain constructor,
phase two and the separate single-line `collapse_normal` API remain
Rust. Text above the 32-bit slice limit uses the original loop.

[observed] The [host](../examples/line_break/white.rs.in) loans
the raw table synchronously, preserving wide style and source values
until use. Every completed decision gives a tagged scalar or drop
marker and the exclusive raw end. Each probe consumes credit even
when it ends a run without consuming the next row. A run can cross
an edge. Rust publishes that edge after the run's decision. CRLF at
run start consumes both rows with a single charge, skipping a style
lookup on LF. Neither the table loan nor the 1,024-byte output array
lives across a checkpoint. Discard all work on failure.

### Revisions after the whitespace review

[observed] [Astra](reviews/0038-whiteflow.astra.md),
[Fable](reviews/0038-whiteflow.fable.md) and
[Neon](reviews/0038-whiteflow.neon.md) independently recommended
revision. Their common input included shipping `Work`, which lacked
the experimental `uninterrupted` helper. Its behavior is exercised
by the offset comparisons below. They reviewed the five-pair pilot.
The following changes and final measurements came afterwards.

- [observed] The first implementation put a 1,456-byte future in
  ordinary jobs, up from 792 bytes. Splitting the two async paths
  gave 832 bytes. Boxing only the oversized fallback gave 760 bytes.
  The final version with revised state occupies 768 bytes. A separate
  build lowered the threshold to 512 bytes to exercise dispatch. A
  real input above 4 GiB was not tested.
- [observed] The pilot duplicated sparse atomic storage and associated
  payloads by tag alone. Now the host keeps the final allocation,
  checks the raw index and place flag, then converts to the output
  index. The atomic-heavy section fell from 20 to 14 allocator calls,
  matching prior Rust. Its peak requested heap was 63,856 bytes
  against 74,608 before this port. Stack, caller inputs, static data
  and allocator overhead are outside these heap measurements.
- [observed] A late panic could precede the accounting for completed
  work. For a missing style or a wide source or style, the scheduler
  now charges each step before entering K. Test cases compare the
  failure class, poll and remaining credit, including an earlier wide
  source failure, a rejected lookahead and a box style failure.
- [observed] A directional control can carry an arbitrary scalar.
  Alternating transparent line breaks with other controls could
  repeatedly search the same suffix. K and both Rust scanner controls
  now cache the next visible index. One million raw rows produced
  one million checked decisions with 1,500,000 charges in 7,813 calls.
  The first call still scanned the entire suffix, taking 0.75 and
  0.81 ms in single observations with and without elision respectively.
  A bound on poll latency is open. The leaf scan and synchronous
  drops also remain outside such a bound.

### Whitespace evidence

[observed] Ordinary K and forced checks each passed 263 debug tests
and 311 release tests plus three explicit Unicode runs. Lean approved
830 of 830 portable safety sites. Ordinary builds elided 560 checks
and forced builds retained all 560. The 15 prior postconditions do
not prove the contents of this output. The [binding](../examples/line_break/cell_methods.rs.in)
still validates scalar, tag and byte conversion.

[observed] The [regressions](../examples/line_break/white_tests.rs.in)
compare the complete flow, poll count and remaining credit for
124,416 four-symbol inputs and 9,216 combinations of longer input,
style, place and box options and all starting offsets. Additional
runs compared 995,328 five-symbol cases with alternating Normal and
PreLine styles and both place settings. Both builds handled clean
and dirty 1 MiB inputs. The original loop shares the revised
[Flow constructor](../examples/line_break/white.patch). Independent
shipping dumps also agree on text, cell metadata, edges, requests,
layout at five widths and four budget settings across 12 inputs.

[observed] The allocation probe dropped each owning preparation at
every reachable poll boundary on those inputs. All 2,154 incomplete
cuts and 12 completions returned to baseline after draining releases.
Release counts and cut positions matched prior K exactly. Shipping
Rust had 2,182 incomplete cuts. Earlier ports still differ in
scheduling. The whitespace-only job matched shipping at 98 incomplete
cuts plus 12 completions. These comparisons do not establish identical
timing of each internal operation.

### Whitespace performance

[observed] On an M5 Ultra, the primary comparisons isolate the K
scanner against aligned Rust in synchronous and scheduled whitespace,
and the whole change against prior K in full layout. Aligned uses the
same buffer and scheduler. Fused publishes directly from a Rust loop.
Small uses K with 16 decision slots instead of 128. Forced retains
all K checks. Each row counts **faster / unresolved / slower** across
12 inputs. Require ranks 5 and 14 of 18 reversed pairs to clear 3%
and the absolute duplicate-control endpoints in both link orders,
with all twelve launch group medians agreeing in sign. No correction
for multiple comparisons. See `results/noise.csv` for every interval.
Section and paid measure whitespace, public includes itemization,
scheduled runs owning preparation, prepare is synchronous and full
adds layout.

| Stage | Shipping | Prior | Aligned | Fused | Small | Forced |
| --- | --- | --- | --- | --- | --- | --- |
| Section | 4/8/0 | 4/8/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Paid | 9/3/0 | 7/5/0 | 0/12/0 | 0/12/0 | 0/12/0 | 2/10/0 |
| Public | 3/8/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Scheduled | 1/10/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Prepare | 1/10/1 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |
| Full | 0/10/2 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 | 0/12/0 |

[observed] Compared with prior K's Rust whitespace pass, scheduled
whitespace took 15.5–27.5% less time on the seven inputs with
resolved wins across both links. On brackets the medians were
17.2% and 16.9% less (rank ranges 13.6–20.6% and 10.9–18.5%
less). Synchronous whitespace there saved 16.1% and 19.4%.
Synchronous emoji medians instead rose by 7.8% and 10.2%, with
the second link unresolved. No scanner result against aligned or
fused Rust resolved. Smaller buffers also gave no clear advantage.

[observed] All full-layout comparisons against prior K remain
unresolved. The whole pipeline still took 20.6% and 20.1% longer
than shipping Rust on brackets and 24.2% and 26.0% longer on the
short label. Full-layout allocation counts matched prior K on all
inputs, with peak requested heap unchanged or up to 12,616 bytes
lower. The largest recorded synchronous whitespace savings were
18,432 bytes. Workloads changed since the previous study, including
multi-style runs, CRLF and atomic places. Do not compare absolute
times between studies.

[observed] Six alternating build pairs after warmup gave median
generation times of 52.5 and 56.9 ms for prior and revised K.
Portable verification took 1,150 and 1,290 ms. Release libraries with
Lean and ABI generation took 1,072 and 1,165 ms in fresh caches,
then 964 and 1,036 ms after a real fallback threshold edit in a
separate warm series. Median paired changes were +1.9% (range −13.1
to +35.7%) and +9.2% (−3.6 to +26.6%). Edit peak RSS medians were
100.4 and 102.1 MiB. The text segment including tables grew from
82,668 to 83,728 bytes. Other compiles overlapped. The comparisons
exclude application linking. Matched Rust compilation and independent
authoring times remain unmeasured.

[inferred] **Keep the experimental port. Keep shipping Rust.**
Explicit loans and the existing verifier were enough for the
scanner. The cost of designing the host protocol is still apparent
in integer flags, repeated guards, manual packing and two paths to
publication. Keep wide metadata until tests justify narrowing it.
Investigate a compact scan column or a decision for an entire
unchanged span only if integrated profiles show enough benefit.
Retain result validation until there is evidence for output
contents. This trial does not justify new syntax or an optimization
pass. Next, bring the empty-box and raw-row preparation decisions
under the same rules while preserving source and edge order. The
unresolved scheduler and layout comparisons prevent adoption.

## Preparing raw text

[observed] The [previous scanner](#whitespace-and-text-cells) read rows
prepared by Rust. The [K reader](../examples/line_break/white_prepare.lsrk.in)
now decodes each item, returns tagged scalars and UTF-8 byte ends,
tracks the preceding visible character and decides when a whole
leaf becomes an empty inline. It uses the same checked decoder as
the line and bidi code. Both synchronous `phase_one` and the scheduled
Exact3 preparation job use it in the experiment. The local packet
`Laser-WhitePrep.TXuVnu` contains the patch, review input, raw data,
assembly and replays against c412b1a3. Shipping Rust is unchanged.

[observed] The [host](../examples/line_break/white.rs.in) retains
the iterator, style and payload lookup, source mapping, publication,
storage and scheduler. One call borrows at most four bytes per
available slot from an item and returns at most 128 scalars. The
last bytes can split a later character. Starting at a boundary,
even the widest next scalar fits while one slot remains and the
item continues. The host checks count, increasing ends and the
total before advancing. Nontext items retain their original source
ranges. Text above the 32-bit ABI limit stays on the original
boxed path. Clean plain text, phase two and the separate single-line
API retain their previous implementations.

[observed] A leaf remembers the first reason the original ordered
test would stop. For instance, a carriage return disqualifies a
leaf before a missing style on a subsequent line feed. The second
pass can then consume the pair without looking up that style.
Ignoring a place for the preceding text decision still leaves it
in the leaf test. The first decorated ancestor retains its full
node key, including generation, until the matching close.

### Raw text review and retests

[observed] [Astra](reviews/0038-whiteprep.astra.md),
[Fable](reviews/0038-whiteprep.fable.md) and
[Neon](reviews/0038-whiteprep.neon.md) independently recommended
revision after a five-pair survey. The final build adds checks on
each returned byte end, separate short-item scratch and more tests.

- [observed] The slow whitespace input is one string. Exact3 splits
  it at tabs and newlines into 1,261 items, all at most eight bytes.
  The pilot cleared 1,024 bytes for every call. The linked Arm64
  short path clears 64 bytes. The large buffer still contributes
  to the stack frame. With identical end checks, the smaller path
  saved 43% on scheduled whitespace for that input, 30% on the
  individually styled input and 25% on the atomic input. This
  separate test used one link, 18 reversed pairs and a duplicate K
  control. It leaves decoding, packing and crossing costs in place.
- [observed] Inspection of `Items::push_text` and `push` in
  `text/engine/src/items.rs` found that only box edges create empty
  byte ranges. Empty plain input emits no item. Atomic items carry
  U+FFFC, so a blank leaf cannot discard their payloads. Supplemental
  tests cover 256 empty schedules and 20,736 plain, decorated and
  nested box cases with mixed styles and both policy switches. They
  check each surviving atomic payload. The earlier length-four
  tests exercise the reader but have no box delimiters.
- [observed] The [tests](../examples/line_break/white_tests.rs.in)
  cover rejected UTF-8, truncated suffixes beyond an output limit,
  zero and repeated node indices, unmatched closes, invalid styles,
  maximum sources, and split windows. Failure comparisons cover
  category, poll and credit. The panic wording differs for missing
  styles. The wider scalar mask in `collapsed_cell` rejects reserved
  bits that the narrower accessor mask would silently remove.
- [observed] Across 12 inputs and 256 initial credits, traces of
  the item and byte position, edge and atomic counts and a hash of
  all current raw rows agree at 13,022 preparation yields and 3,072
  phase boundaries. The traces compare prior, K and forced checks.
  All 2,179 owning job cuts including completion agree on readiness
  and release counts and retain zero requested heap after draining.
  Shipping had 2,207 cuts. The separate whitespace job also passed
  all cuts. The suspended whitespace job is 736 bytes against 768
  previously and 792 shipping. Both matched Rust variants achieve
  736. The layout change accounts for this saving.
- [observed] On a decorated 1 MiB leaf of spaces, two link orders
  gave median final polls of 496 and 507 µs before this port and
  0.79 and 1.04 µs after it. The old close scanned the leaf again.
  Both new folds do constant work at close. Whole synchronous
  whitespace time improved 7–9% against prior and 23–28% against
  shipping. Direct-writing Rust with the same fold still took about
  1.45 ms against 2.1 ms for K. At 1 KiB the comparison with prior
  remains open. No general poll bound follows. In particular the
  unchanged second pass can still scan a million transparent rows
  within one charge.

[observed] Both builds passed 266 debug tests, 314 ordinary release
tests and the full line-break and bidi corpus runs. The extra
995,328 mixed-mode comparisons and million-row stress check also
passed. A disposable threshold of 512 bytes exercised wide dispatch.
Actual text above 4 GiB remains untested. Lean approved 838 portable
safety sites, up from 830. The release variants elide or retain
564 checks. There is no contents, host, ABI or machine-code proof.

### Raw text comparisons

[observed] The same two link orders and 18 reversed pairs per link
as in the preceding study compare all 12 inputs, now including
blank nested boxes. Each entry counts faster / open / slower for K.
Prior keeps the K second pass and Rust preparation. Aligned writes
the same packed scratch in Rust. Fused uses a Rust closure to append
rows directly. Both use trusted `str` iteration and can inline. Small
limits the larger K buffer to 16 slots. Forced keeps all checks.
Section is synchronous whitespace and Paid schedules it. Public runs
through itemization. Scheduled and Prepare cover owning and synchronous
preparation. Full includes layout. Treat both Rust rewrites and the
prior and shipping versions as meaningful comparisons. The trial
does not determine parity.

| Stage | Shipping | Prior | Aligned | Fused | Small | Forced |
| --- | --- | --- | --- | --- | --- | --- |
| Section | 2/6/4 | 0/5/7 | 0/6/6 | 0/5/7 | 0/11/1 | 7/5/0 |
| Paid | 6/2/4 | 0/3/9 | 0/3/9 | 0/1/11 | 0/11/1 | 11/1/0 |
| Public | 6/4/2 | 0/8/4 | 0/11/1 | 0/9/3 | 0/12/0 | 7/5/0 |
| Scheduled | 5/5/2 | 0/11/1 | 0/11/1 | 0/11/1 | 0/12/0 | 1/11/0 |
| Prepare | 5/5/2 | 0/11/1 | 0/11/1 | 0/11/1 | 0/12/0 | 1/11/0 |
| Full | 5/4/3 | 0/11/1 | 0/11/1 | 0/11/1 | 0/12/0 | 1/11/0 |

[observed] The overflow input is the full-layout regression against
prior. It took 63% longer in the normal link and 59% longer with
reordered symbols. The paired rank intervals are +59…64% and
+57…61%. K also took 23–27% longer than Fused and 9–13% longer
than Aligned. On this input the 16-slot variant leaves the result
open. Each call already uses the short path. Small does not address
the 1,261 separate crossings. The other full-layout comparisons
against prior are open. Earlier phases contribute to wins against
shipping. No primary result establishes parity across the workload.
The port changed neither allocation count nor peak requested heap
against prior on the measured inputs. Full layout against shipping
ranges from 597 fewer to 25 more calls and from 14,968 fewer to
eight more peak bytes. These exclude the stack and caller data.

[observed] The assembled K object's text grew from 83,728 to
84,424 bytes. Six alternating pairs measured 800 ms median for
verification, 947 ms for a clean static library and 1,029 ms for
an edit with a warm cache. Paired changes were +3.0%, −1.6% and
−2.1% respectively. All ranges include zero. These runs overlapped
other builds and exclude the application link. Neither Rust compile
time nor independent time to a correct edit was measured.

[inferred] **Keep the leaf algorithm and the K reader as a
comparison. Keep Rust in production.** The leaf summary addresses
a real pause. The current per-item interface is too expensive to
adopt. Fable suggested computing only the ASCII whitespace summary
in K. That would still cross per item and would return decoding to
Rust. Test a bounded batch spanning items first, against the same
direct-writing Rust control. Preserve charge order, ownership, source
widths and lazy errors. A full paragraph copy would need separate
memory and cancellation evidence.

[inferred] Named record fields, short labeled calls and a shared
decoder kept the algorithm small. The packed output, adjacent
positional flags in Rust and repeated bound checks made integration
harder. The first verification attempt could not establish that
adding a decoded width was safe. The explicit 512-byte window and
four-byte width bound discharged it without wrapping arithmetic.
Try an existing typed input record before adding syntax. Defer
a new mutable record ABI or compiler optimization until measurements
separate the cost of crossing from copying and decoding. The
[performance priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k)
favor exposing that choice and its evidence.

## Reading across text items

[observed] In [raw text preparation](#preparing-raw-text), calling K
separately for 1,261 tiny items made full layout of the overflow
input 59–63% slower than the earlier hybrid. All 1,577 bytes came
from one string. We changed how much of that string the author can
process in one call. The compiler and the layout algorithm stayed
the same.

[observed] The experimental [Items patch](../examples/line_break/white_stream.patch)
marks a single successful `push_text` that produced multiple items.
The common append operation clears the mark before mutation. Empty
text preserves it. The [K reader](../examples/line_break/white_stream.lsrk.in)
reconstructs item boundaries from the original UTF-8 for a continuous
source span and one valid style that fit the narrow representation.
Four inputs qualify, `overflow`, `late`, `cjk` and `editor`. Unsplit
text, multiple insertions, explicit controls, boxes and exceptional
inputs keep their existing paths. The shipping checkout is unchanged.

[observed] The [adapter](../examples/line_break/white_stream.rs.in)
lends at most 512 bytes and 128 output slots per call. Even if the
byte window ends inside a scalar, its first 128 scalars fit whenever
there are that many left. From at most 256 credits, spend one on
each item header and one per scalar. If the last credit pays only
a header, resume at the same scalar using `WS_HEADER_PAID`. A step
can emit rows and finish in that state. The host checks progress,
counts and increasing byte ends and owns all storage across yields.
A rejected call invalidates its scratch. Unexpected rejection on
an eligible string still stops the host with an assertion failure.

### Evidence for the stream reader

[observed] The independent [Astra](reviews/0038-whitebatch.astra.md),
[Fable](reviews/0038-whitebatch.fable.md) and
[Neon](reviews/0038-whitebatch.neon.md) reviews of the pilot all
recommended revision. The changes below followed that review. The
`Laser-WhiteBatch.t6hnwe` packet contains the exact input, pilot,
revised sources, logs and measurements.

- [observed] Centralized invalidation, checked style width before
  selecting the reader, named the phases and strengthened the tag
  bound. Added [tests](../examples/line_break/white_tests.rs.in)
  for clones, cached views, part boundaries, explicit controls and
  partial progress before a paid header. The comparisons preserve
  the failure category and charge behavior on the tested exceptional
  inputs. Panic wording can differ.
- [observed] In ordinary and forced-check release builds, compared
  the reader to Exact3's item builder over all 1,112,064 Unicode
  scalars in order. Tags, byte ends, phases and 1,112,093 charges
  agreed over 17,260 calls. Another 12,000 seeded strings passed
  scheduled and synchronous comparisons, including 10,566 eligible
  inputs. Both builds passed 269 debug and 317 regular release tests
  and three full Unicode corpus tests. The pressure runs include
  a lowered 512-byte dispatch threshold. Actual inputs above 4 GiB
  remain untested.
- [observed] Compared 256 starting credit positions on every input.
  Earlier, Prior, K and Forced matched on 13,022 preparation yields
  and 3,072 phase boundaries, including reconstructed positions,
  row hashes, edge and atomic counts and final credit. All 2,179
  owning job cuts including completion agreed on readiness and
  releases. Shipping had 2,207 cuts. Each returned to zero net
  requested heap after drop and draining. This measures retention.
  The unchanged lookahead can still scan a million transparent rows
  within one charge.
- [observed] Lean approved 846 of 846 portable safety sites and
  16 postconditions in the assembled module. The classifier's
  postcondition bounds the tag. Exact classification, scheduling,
  host behavior, ABI and final instructions remain outside the
  proof. The normal build elides all 570 checks. Forced keeps them.

### Costs of reading across items

[observed] On an M5 Ultra with Exact3 `c412b1a3`, all eight variants
matched the output dumps across 12 inputs, five widths and four
budgets. Shipping is pinned Rust. Earlier uses Rust for raw rows
and K for the second pass. Prior calls K per item. Three controls
replace just the new reader with Rust. Aligned writes the same
packed scratch from `str`. Fused can inline row writes through a
closure. Valid checks UTF-8 per scalar in the same byte window.
The controls retain the other K work. Forced keeps the checks.

[observed] Section and Paid compare synchronous and scheduled
whitespace. Public goes through itemization. Scheduled and Prepare
cover owning and synchronous preparation. Full adds layout to
Prepare. Collect also constructs the items from the input string.
All include destruction. Each count is faster / open / slower for
K. For each link order the fifth and fourteenth ranked changes over
18 reversed pairs must clear both 3% and the duplicate K interval
in the same direction. All 12 process group medians must agree in
sign. These are exploratory comparisons without a correction for
multiple testing. Open comparisons cannot establish parity.

| Stage | Shipping | Prior | Aligned | Fused | Earlier | Forced | Valid |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Section | 5/4/3 | 3/9/0 | 0/11/1 | 0/11/1 | 1/7/4 | 6/6/0 | 0/11/1 |
| Paid | 9/1/2 | 3/9/0 | 0/11/1 | 0/11/1 | 1/5/6 | 10/2/0 | 0/11/1 |
| Public | 7/4/1 | 1/11/0 | 0/12/0 | 0/11/1 | 1/9/2 | 3/9/0 | 0/12/0 |
| Scheduled | 5/6/1 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 | 1/11/0 | 0/12/0 |
| Prepare | 6/5/1 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 | 1/11/0 | 0/12/0 |
| Full | 6/4/2 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 |
| Collect | 6/4/2 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 |

[observed] **Batching removed the overflow regression.** Full layout
on that input took 6.97 µs with the default link. Against Prior it
took 51.9% less time (rank interval 50.9–53.1%) and 52.9% less on
relink (51.9–54.0%). It also took 20.5–23.2% less than Shipping
and 24.7–25.9% less than Earlier across the two links. Including
item construction reduced the gain to 34.5–36.1% against Prior
and 10.9–13.7% against Shipping. Against Fused, K's Full medians
were 4.0% and 4.6% slower. Both intervals overlap the noise band.
None of the full-layout comparisons to the three Rust reader
controls cleared the rule.

[observed] On `late` and `editor` the 15–21% reduction against
Prior in Section did not give a clear Full change. On `cjk`, K's
Section took 13–14% longer than Aligned, 18–19% longer than Fused
and 9–10% longer than Valid. Paid also lost to all three. Having
Rust recheck UTF-8 leaves a measurable gap. On the unchanged item
path, `accent` and `rtl` still cost 35–39% more in Section than
Earlier. Across the overlay, full layout of `short` and `brackets`
took 21–22% and about 18% longer than Shipping. Neither uses the
new reader.

[observed] Allocation counts matched Prior. The owning preparation
peak grew by eight requested bytes. Other peaks matched Prior.
The suspended whitespace job remains 736 bytes. The reader still
uses 1 KiB of synchronous output scratch and the host reserves
32 bytes of row capacity per input byte. Requested heap excludes
stack, allocator overhead and caller storage.

[observed] The K object grew from 84,424 to 84,984 text bytes.
The [reader](../examples/line_break/white_stream.lsrk.in) has 140
Arm64 instructions in the object and both linked layouts. The only
changed instruction word in each linked copy is the relocated call
to `laser_decode`. The packet includes these disassemblies and
`src/inspect.sh`. This identifies a call inside the loop. It cannot
tell us how much time it costs.

[observed] Across six alternating pairs, median module verification
took 808 ms, a clean release library 959 ms and a warm edit to a
fallback threshold 1,001 ms. All paired change ranges against Prior
include zero. These builds exclude the host link. For a separate
small change to the character classifier, a runnable K probe
including Lean, bindings and its Rust driver took 436 ms clean and
364 ms after an edit. The Rust equivalent took 184 ms and 147 ms.
The paired edit ratio was 2.52× (2.20–3.05×), with 227 ms median
for the K build alone. The probes matched on two test strings
per edit. These timings include different guarantees and overlapped
other builds. They measure neither a full application nor the time
to author a correct change.

[inferred] The record result and named phases help explain resumption.
Rust's `char_indices` makes the same loop easier to express. K needs
manual packing, explicit decode bounds and host assertions. The
pilot's duplicate classifier still needs a full scalar comparison
when Exact3's rules change. The comparison variants use generated
source edits, which also add maintenance cost.

[inferred] **Keep the batching experiment. Keep Rust in production.**
The [performance priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k)
favor giving the author control of the call boundary here. The Rust
reader controls share the gain. A new optimizer or assembly override
has no demonstrated benefit on this workload. The remaining CJK gap
justifies isolating the decode call and the scratch copy before
changing the ABI. A trusted string loan alone may leave part of the
gap seen with Valid. Direct writes need a clear rule for partial
failure. Defer new syntax, intrinsics and ABI changes.

[inferred] Next compare a bounded window of existing item headers
against replay. That could cover multiple styles and remove both
the mark and the duplicate classifier. Count header construction,
compare a Rust implementation with the same access and keep the
source, credit, drop and failure tests. Retain the simpler existing
path if the extra work cancels the saving in layout.

## Borrowing item groups

[observed] [Reading across text items](#reading-across-text-items)
helped text from one insertion. The remaining per-item calls were
expensive on mixed styles and inline objects. On Exact3 `c412b1a3`
we tried borrowing each existing page of up to 256 items, then
passing a group to K. The [page accessors](../examples/line_break/white_headers.patch)
expose a read-only slice. Neither the previous iterator nor the new
path requests the cloned contiguous list.

[observed] The [Rust adapter](../examples/line_break/white_headers.rs.in)
takes adjacent whole items that fit in 128 bytes. Each header
contains the relative byte end, tag and whitespace mode. Rust retains
the original source spans, style indices and atomic payloads. Missing
styles, wide positions and box boundaries stop the group. This preserves
the original order of potentially failing operations. Larger items
can still use the per-item reader. The existing specialization for a
single insertion takes precedence.

[observed] The [K loop](../examples/line_break/white_headers.lsrk.in)
validates UTF-8, follows the given item boundaries, updates the open
leaf and preceding visible character and returns tagged scalars with
byte ends. Reserve one charge per item plus one per byte, then spend
only one per item plus one per scalar. This conservative bound prevents
a suspension during the loan. Near a checkpoint it can admit fewer
multibyte items than would actually fit. No borrowed scratch survives
the call.

### Reviewing the mixed text experiment

[observed] The first version stopped at atomic items. In the five-pair
pilot, synchronous whitespace took 23.6% less time on `accent` and
8.9% more on `rtl` against the prior overlay. The latter has an
inline object every fifth item. The independent [Astra](reviews/0038-whiteheaders.astra.md),
[Fable](reviews/0038-whiteheaders.fable.md) and
[Neon](reviews/0038-whiteheaders.neon.md) reviews all recommended
revision. The `Laser-WhiteHeaders.wl3nDJ` packet preserves the pilot,
input, controls and revised measurements. The pilot packet included
the original scheduler source. The experimental `uninterrupted`
method is in the [base patch](../examples/line_break/exact3.patch).

- [observed] Admitted both atomic tags and passed the actual
  out-of-flow policy. K checks for one U+FFFC per atomic item.
  On successful return Rust attaches the payload at the raw row
  index. An explicit directional control containing U+FFFC stays
  a control. The [tests](../examples/line_break/white_group_tests.rs.in)
  check both policies, multiple atoms, leaf folds, split UTF-8,
  guard words, unchanged state after rejection and exact spans.
- [observed] The [caller](../examples/line_break/white.rs.in) now
  checks room, nonempty items and the first two byte spans before
  entering the scratch routine. In the `brackets` case no two
  byte-bearing items touch. The revised reader attempts zero
  groups there. In synchronous whitespace `accent` went from
  744 calls to nine and `rtl` from 480 to eleven. In scheduled
  whitespace `accent` uses 17 groups and seven single reads,
  `rtl` 19 groups and 13 singles. Separate instrumented builds
  produced these counts.
- [observed] Added debug checks on contiguity, character boundaries
  and text span length. K rejects invalid lengths, out-of-range
  tags or modes and malformed atomic entries without committing
  state. Scratch may have a prefix written. The host treats an
  unexpected rejection as a defect and stops before publishing
  the group. Fable suggested retrying. [inferred] Since the caller
  constructs the headers from valid items, silently retrying could
  hide a broken invariant in this experiment. General tag and scalar
  agreement remains the caller's responsibility.
- [observed] The header view used the existing [record loan](0038.003-record-loans.rfc.md#row-contract).
  The first attempt failed on `item.end - at` and `at + size`.
  Binding the end to a local and using it for the guard and the
  arithmetic kept checked operations. The final result guard gives
  a proved upper bound. The assembled module has 856 approved
  portable Lean sites and 17 proved postconditions. It emits zero
  checks normally and 576 when forced. These bounds leave contents,
  scheduler equivalence, host state, ABI and machine code unproved.

### Mixed text correctness and ownership

[observed] Both builds passed 273 debug tests, 321 regular release
tests and three full Unicode corpus tests. All 1,112,064 Unicode
scalars ran in 34,752 groups with distinct source positions and
rotating styles. We also checked 4,096 generated sequences with
clones, edits, inline objects and boxes under 8,192 schedules, plus
995,328 short mixed-mode comparisons. In separate tests at the group
and page boundaries, 2,560 skipped line-feed lookups and 5,120
competing source and style failures agreed with the reference on
success or failure, category, poll and remaining credit as applicable.
This does not compare panic strings. Wide dispatch used a lowered
limit. Actual inputs above 4 GiB remain untested.

[observed] Earlier, Prior, K and Forced produced matching traces over
all 256 initial credit positions on 12 inputs. They include 13,022
preparation yields, 3,072 phase transitions and 11,110 pauses during
output. The traces compare logical positions, row and output hashes,
edges, atomic positions, collapse state and final credit. All 2,179
owning preparation cuts including completion agreed on readiness
and release counts. Shipping had 2,207 cuts. Each left zero net
requested heap after drop and draining. This gives no general bound
on poll latency. The unchanged lookahead still scanned a million
transparent rows in one call.

### Mixed text performance

[observed] The nine optimized variants agreed on layout dumps at
five widths and four budgets. Shipping is pinned Rust. Earlier uses
Rust for the raw pass with the K second pass. Prior keeps replay
and per-item calls. Aligned substitutes Rust `char_indices` with the
same headers and scratch. Valid also validates the bytes. Fused
writes rows from the original items in Rust, avoiding both arrays
but scanning eligibility first. These three replace only the new
group operation. Forced retains K checks. Only disables replay
while retaining its construction cost.

[observed] Each entry counts faster / open / slower for K on an M5
Ultra. Section and Paid cover synchronous and scheduled whitespace.
Public goes through itemization. Scheduled and Prepare run owning
and synchronous preparation. Full adds layout and Collect also
includes building the items. The primary comparisons were Section
and Paid against Aligned, and Full against Prior, focusing on
`accent` and `rtl`. All include destruction. For both link orders,
ranks 5 and 14 of 18 reversed pairs must clear the greater of 3%
and the absolute duplicate K interval endpoints, with matching
directions across all twelve process groups. These exploratory
comparisons use no multiple-testing correction. An open result
leaves parity unresolved.

| Stage | Shipping | Prior | Aligned | Fused | Earlier | Forced | Valid | Only |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Section | 6/5/1 | 2/10/0 | 0/12/0 | 0/11/1 | 1/8/3 | 6/6/0 | 0/12/0 | 3/9/0 |
| Paid | 10/2/0 | 2/10/0 | 0/12/0 | 0/11/1 | 1/6/5 | 10/2/0 | 0/12/0 | 3/9/0 |
| Public | 8/3/1 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 | 3/9/0 | 0/12/0 | 1/11/0 |
| Scheduled | 6/4/2 | 0/12/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 |
| Prepare | 5/6/1 | 0/12/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 |
| Full | 6/4/2 | 0/12/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 |
| Collect | 6/4/2 | 0/12/0 | 0/12/0 | 0/12/0 | 1/11/0 | 0/12/0 | 0/12/0 | 1/11/0 |

[observed] **The gain survived scheduling.** Against Prior, synchronous
whitespace on `accent` took 22.9% less time (rank interval 21.9–24.5%)
and 23.8% less on relink (22.7–24.3%). On `rtl` it took 16.4% less
(13.5–18.3%) and 15.0% less (14.7–16.6%). The scheduled reductions
were 22.7–23.4% and 14.0–14.7%. The improvement on `rtl` was still
visible through itemization at 4.5–5.0%. For the full layout of those
two inputs the paired medians were only 0.8–1.3% lower. All Full
comparisons against Prior remained open. On `overflow`, disabling
single-insertion replay in Only made a clear difference. Using
replay took 32–33% less time for Full.

[observed] **Rust with direct access remains stronger on `rtl`.**
K took 12–14% longer than Fused for Section and 13% longer for Paid.
Versus Earlier it took 13–16% longer for Section and 14–16% longer
for Paid. Earlier also beat K on `brackets` by the comparison rule,
even though no group runs there, and on `accent` in Paid. Against
Aligned and Valid, Section and Paid remain open everywhere. This
cannot separate call cost from clearing, filling and copying the
arrays. On Full the overlay still took 20–24% longer than Shipping
on `short` and 17–18% longer on `brackets`. Neither input uses
grouping. The six wins over Shipping include older K changes.

[observed] The caller had the same allocation counts and peak requested
heap as Prior on the measured cases. During Full against Shipping
the entire overlay ranged from 597 fewer calls to 25 more and
14,968 fewer bytes to eight more. These measurements exclude caller
storage, stack and allocator overhead. The suspended whitespace
operation occupied 720 bytes against 736 for Prior and 792 for
Shipping. The reordered Arm64 binary reserves 2,816 stack bytes
in `gather_group` including saved registers. Its two calls to
`bzero` clear 1,536 bytes of headers and 1,024 bytes of output.
The 151 instructions of `white_headers` occupy the same extent in
the object and both linked layouts. Only the relocated call to
`laser_decode` differed. This comparison excludes callees and
gives no proof of native behavior.

[observed] The K object's text grew from 84,984 to 85,588 bytes.
Six alternating pairs gave medians of 782 ms to verify, 1,072 ms
for a clean release library and 898 ms to edit a fallback threshold.
All paired change ranges against Prior included zero. A separate
header limit edit used the extracted readers with a matching Rust
driver. The runnable K build took 340 ms clean and 298 ms after an
edit. Rust took 147 ms clean and 134 ms after an edit. The paired
edit ratio was 2.22× (2.09–2.26×). K alone took 192 ms median for
the edit before the Rust link. These trials overlapped other builds.
The K path includes Lean and binding generation. The Rust path
uses one compiler invocation. This is a small build comparison with
different guarantees. Authoring time remains unmeasured.

[inferred] Rust expresses the direct loop more simply. K's typed
header view helped, but packing the output by hand, overlapping
numeric tags and modes, duplicated guard reasoning and the host
adapter still cost effort. A 512-byte window would need a new
bound on decoded rows and work before it could use this scratch.
A permanent header column in the input builder would move the
cost to every producer. Neither change is justified here.

[inferred] **Keep the grouped reader in the experiment. Retain replay
and keep shipping Rust.** The cross-item loan helps the existing K
port on two input shapes without increasing requested heap. Fable
recommended withdrawing grouping if it could not match Earlier.
Keep Earlier as a serious replacement candidate for the raw pass.
The revised grouping is useful as a measured K baseline for the
rest of preparation. The case for adopting it remains weak.

[inferred] Move on to another part of preparation. For the integrated
optimization pass, compare the entire row construction and consumption
path with direct Rust before attempting a new mutable ABI. Test
whether a producer can give K the records it already owns, as with
[script cells](#borrowed-script-cells). Avoid a permanent second
representation solely to save a call. Defer new syntax, typed output
loans, additional compiler optimizations and SIMD in this study.
The measurements have yet to identify a specific language change
that removes the remaining integrated regressions.

## Single-line whitespace

[observed] The paragraph port left a separate operation in Rust.
Exact3 c412b1a3, `text/engine/src/whitespace.rs`, collapses a string for
display on one line. `engine/core-engine/src/native.rs` uses the result
for titles, labels and descendant text. The [experimental patch](../examples/line_break/white_normal.patch)
keeps the public API. [K](../examples/line_break/white_normal.lsrk.in)
decides whether to borrow and writes the normalized bytes when needed.
[Rust](../examples/line_break/white_normal.rs.in) owns the allocation,
validates the prefix and supplies the original implementation for
inputs wider than `u32` or a detected failure. Shipping Exact3 is unchanged.

[observed] On valid UTF-8 only space, tab, CR and LF collapse. Directional
controls are transparent to the decision and survive the write. A break
adjacent to U+200B across controls removes the separator. Reusing the
paragraph break predicate would also collapse vertical controls. The
[tests](../examples/line_break/white_normal_tests.rs.in) compare both
contents and borrowing. Results below are in the local
`Laser-SingleLine.M8btD9` packet, including the independent inputs, raw
timings, compiler reports, linked disassembly, logs and replay scripts.

### Review of the single-line port

[observed] [Astra](reviews/0038-singleline.astra.md), [Fable](reviews/0038-singleline.fable.md)
and [Neon](reviews/0038-singleline.neon.md) independently reviewed the
pilot. All three advised keeping Rust. Astra and Fable spotted that one
string containing every scalar can leave the clean scan at its first
tab. Now each of the 1,112,064 scalars gets its own decision between two
spaces. Separate assertions distinguish U+2065 and U+2066. The tests
also exercise all 111,111 strings of up to five characters over a
ten-character alphabet, 2,048 seeded strings, long runs, insufficient
capacity, sentinel bytes and borrowing on a second normalization.

[observed] The same five direct tests passed with ordinary, forced, ASCII-only,
byte-classifier-only and combined K and four alternative Rust adapters.
The adapter tests call the optional path directly to expose unexpected
fallback. Original Rust supplies expected results. The direct buffer
checks still use K in the Rust adapter runs. Width rejection uses a
lowered test limit. We did not construct a four-gigabyte title.

[observed] The two exports take byte slices. They rely on the input
`str` for text validity. A lone continuation byte passes the clean scan.
The separate malformed-input probe exercised 380,928 cases per K variant
without a bad count or guard change. The host recovered from injected
clean and writer errors, rejection after a partial write, excessive
count and invalid UTF-8. A deliberately wrong but valid one-byte prefix
passed. See `src/fault.rs` and `results/negative.log`. The compiler approved
869 of 869 portable safety sites and elided 581 checks in the ordinary
build. The forced build emitted all 581. The 17 proved postconditions
predate this port. The results do not prove text contents, native code
or ABI correctness.

### What helped the caller

[observed] The [author control experiment](0034.013-specification-driven-optimization.research.md#when-to-stop-tuning)
kept the same interface, safety requirements and tests. The ordinary
linked Arm64 exports have three static calls to `laser_decode`. One
variant takes a short path for printable ASCII. Another recognizes the
few relevant byte sequences directly, removing all three calls. The
combined version needs four more approved safety sites. With only the
decoder change, ordinary K used 23–24% less time than that variant on
the long clean navigation example. That input never executes a decoder
call. With only the ASCII change, ordinary K took 69–85% longer than
the variant. The shape of the common loop mattered.

[observed] Fable and Neon asked for stronger safe Rust. Peer uses the
same byte decisions and initialized buffer as combined K. Spans
scans bytes and appends unchanged runs to a String. Astra asked for
the two changes to be measured separately. The follow-up also adds
Arabic, punctuation, a late space and a middle tab. The table gives
median nanoseconds in the real `Navigation::chrome_item_spec` method
on synthetic trees, first link on an M5 Ultra. It includes traversal,
copying, joining and drops. It excludes setup, publication and drawing.

| Navigation input | Shipping Rust | Ordinary K | Combined K | Peer Rust | Spans Rust |
| --- | ---: | ---: | ---: | ---: | ---: |
| Clean labels | 183 | 158 | 135 | 137 | 151 |
| Directional controls | 146 | 185 | 168 | 177 | 149 |
| Long clean title | 4,852 | 2,622 | 1,747 | 1,548 | 2,306 |
| 4,096 letters and a trailing space | 10,722 | 6,753 | 5,671 | 5,142 | 1,240 |

[observed] We measured each set of public calls and its navigation
caller independently. Each of two link layouts has six process groups
and 18 randomized pairs with reversed order. Require ranks 5 through
14 of paired percentage changes to clear both 3% and the absolute
duplicate-binary endpoints in each layout, with every group median
agreeing on direction. This is a noise screen. An open result gives
no evidence of parity. See `results/boundary/{k,tuned}.csv` and the
initial eleven-input comparison in `results/{k,tuned}.csv`.

[observed] Combined K used 61–64% less time than shipping Rust on
long clean navigation. Against Peer Rust that comparison was open.
It took 16–18% longer than shipping Rust on directional controls.
On the late-space case combined K took 4.9–5.0 times as long as
Spans in isolation and 4.6 times as long in navigation. The two
algorithms and their costs differ. These comparisons do not isolate
the cost of a language boundary.

[observed] Requested allocation counts and peaks matched on both
passes over all 15 fixtures. Clean public calls allocated nothing.
Navigation still allocated nine times for clean labels and peaked
at 209 additional requested bytes. The late-space case used one
4,097-byte allocation in the section and seven allocations with an
8,313-byte peak in navigation. Identical requests hide zeroing,
rescanning and validation. The default linked text was 1,984 bytes
larger than shipping for ordinary K and 1,664 larger for combined K.
These are complete probe differences, including the fallback.

### Authoring and decision

[observed] The first index-plus-width loop and a countdown both
left unproved arithmetic. Skipping continuation bytes in classification
simplified the proof. The writer still copies those bytes. Trying
`ensures result.count<=text.len` produced `LSR0102` on `result`.
See `reviewed/count.json`. Rust's `char_indices` supplied boundaries
directly. Grouped arguments saved typing but the state and byte tags
required more explanation in K. Authoring time remains unmeasured.

[observed] Across six paired builds the full K static library took
908 ms clean and 848 ms after an edit, versus 878 and 843 ms before
this addition. Other builds overlapped this measurement. In a separate
small character-set edit, combined K with verification, generated
bindings and a Rust executable took 316 ms clean and 335 ms edited.
Peer Rust took 137 and 168 ms. The six paired ratios ranged from
2.24–2.36 and 1.85–2.25 respectively. The probes checked the same
changed outputs with different guarantees and build steps. See
`src/edit.py` and `results/{edit,compile}.md`.

[inferred] **Keep ordinary K for experiments and keep Rust in production.**
Leave the hand-coded classification and ASCII variants in the packet.
Try returning a first changed span and reusing intact text before
changing the compiler. Compare against Spans across the caller. Preserve
the borrowed path, validation and differential tests.

[inferred] The reviewers suggested record-field postconditions,
validated UTF-8 views and write-only destinations. A length bound alone
would accept the incorrect prefix. Before proposing a new language
feature, test whether ordinary spans remove the cost and use the
[writer study](0039.003-writer-values.rfc.md#minimal-proposition)
to distinguish a proved count from proved contents. Defer new syntax,
uninitialized storage and removal of validation. No new RFC or
production switch follows from this trial.

## Reusing title text

[observed] The [single-line port](#single-line-whitespace) spent most
of its time on a nearly clean title processing bytes that would survive
unchanged. For a title ending in a single extra space, we reduced time
in the Exact3 navigation caller by 93–94% versus the preceding K port.
Giving Rust the same vector operations erased the clear advantage over
a scalar Rust alternative. When two edits were far apart, Rust that
resumed its scan after each edit was about ten times faster than K.

[inferred] **Keep this version in the experiment. Keep Rust in Exact3.**
This is a useful test of the [performance priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k).
The author could change the algorithm, select the vector operations,
inspect the linked instructions and reuse the tests. No compiler pass,
new syntax or assembly override was needed. The important missing
evidence concerns which bytes the optimized program preserves.

### What can we skip?

[observed] For inputs of at least 64 bytes,
[`normal_window`](../examples/line_break/white_window.lsrk.in) looks
inward from both ends. Each step checks 16 bytes and their neighbors
with two overlapping vector loads. The 17th byte catches double spaces
across blocks. Skippable bytes are 32 through 127, including DEL.
Leading and trailing spaces stay inside. At each cut, K keeps one
non-space byte as context, stepping back twice if needed. Otherwise
an interior space could look like a leading or trailing space.

[observed] The [Rust caller](../examples/line_break/white_normal.rs.in)
retains the original loan, checks the cuts as string boundaries and
rejects an empty middle on a nonempty input. The existing K clean
predicate runs on the middle. Clean text borrows the entire input.
For changed text Rust copies the prefix into the final allocation,
initializes only the middle for the exclusive K write, appends the
suffix after the reported bytes and validates the resulting UTF-8.
The public signature and reference implementation are unchanged.

### What the checks mean

[observed] The assembled module passed 893 of 893 Lean safety sites,
up from 869, with the same 17 proved postconditions. Ordinary builds
emitted zero checks and the forced build emitted 603. The new export
certifies `no_alloc` and `no_trap`. Rust can still allocate.
The [separate Lean model](../examples/line_break/NormalWindow.lean)
proves that normalizing only the middle preserves both the result and
the decision to borrow, **assuming** the stated conditions on the ends
and anchors. It checks the mask on one byte pair and the room for a
step up to the `u32` limit. The bit-vector check uses Lean's native
decision procedure. See `results/anchors.log` for its axioms.

[observed] This leaves open whether the actual scanner establishes
those assumptions, classification matches the model, the clean test
recognizes precisely unchanged inputs, and the writer produces exactly
the intended UTF-8. Neither the detached proofs nor the safety checks
establish machine-code equivalence. Eleven injected failures recovered
through Rust, including reversed cuts and cuts inside a scalar.
An incorrect but valid shorter prefix still passed runtime validation.

[observed] The [tests](../examples/line_break/white_normal_tests.rs.in)
now force both cuts to move across 6,144 mostly ASCII examples with
multiple edits. They also cover transparent controls, CRLF, U+200B,
DEL, every scalar and middle lengths 63–65. Nine direct tests passed
for each of nine configurations. An independent scalar oracle agreed
on 2,097,281 cut pairs per build for native, forced checks and the
scalar vector fallback, including every neighboring byte combination
in every lane. Another 380,928 malformed inputs per build tested
bounds on the existing scalar operations. Text semantics require valid
UTF-8. All runs were on Arm64. A separate instrumented replay of the
59 input strings counted zero fallbacks.

[observed] Normal and forced builds each passed 330 release tests
plus three full Unicode tests and 282 debug library tests. The normal
build also passed the `no_std` build. See `results/followup/`,
`results/lanes.log`, `results/count.log` and `results/negative.log`
in `Laser-TextSpans.3mTNrG`.

### What the caller pays

[observed] We measured the public function and Exact3
`Navigation::chrome_item_spec` at `c412b1a3` on an M5 Ultra. Fixture
construction was outside timing. These are synthetic trees exercising
the real method. We compared all strings and borrowing decisions before
timing. Requested heap counts and peaks matched shipping on both passes
over all 22 fixtures. A clean section allocated nothing. The trailing
space cost one allocation of 4,097 bytes in the section and seven
allocations peaking at 8,313 extra bytes in navigation. The caller
still takes ownership and joins strings.

[observed] Each cell below gives the two linked layouts in order.
Times are medians in microseconds. Changes use paired times in
navigation. Negative means K took less time. Spans is safe Rust that
copies unchanged runs. See `results/boundary/k.csv` for all cases,
including the section in isolation.

| Navigation input | K µs | vs prior K | vs shipping Rust | vs Spans |
| --- | ---: | ---: | ---: | ---: |
| 4,096 letters and a trailing space | 0.548 / 0.491 | −93 / −94% | −95 / −95% | −63 / −66% |
| Tab in the middle | 0.530 / 0.532 | −92 / −91% | −94 / −94% | −61 / −62% |
| Long clean label | 0.415 / 0.394 | −87 / −87% | −91 / −92% | −83 / −83% |
| Two tabs separated by 3,840 letters | 5.190 / 4.559 | open | −29 / −31% | +237 / +235% |
| Repeated controls and breaks | 9.594 / 9.416 | open | +32 / +35% | +39 / +35% |
| Short directional controls | 0.206 / 0.203 | open | +24 / +30% | +25 / +26% |

[observed] Blank and zero-width cases also lost to shipping by
15% and 22–25% in navigation. The Arabic section lost 42–45% and its
navigation comparison remained open. The breaks section regressed
9–11% against prior K even though it bypasses the vector scan.

[observed] Each layout used 18 reversed pairs over six process launches.
We required ranks 5 through 14 to clear the larger of 3% and the
absolute endpoints for duplicate runs, with all launch medians agreeing
on direction in both layouts. This screens for noise. It cannot
establish parity. For the trailing space the paired changes against
Rust using explicit NEON were +5.8% (−0.7 to +17.8%) and +1.1%
(−7.3 to +4.6%). Both remain open. The linked loops in both languages
use neighboring vector loads, byte comparisons and a maximum reduction.
K retains extra guards on the backward step.

[observed] In a separate 11-fixture comparison, we added the NEON
skip to the Rust implementation that can resume after every edit.
For two distant tabs, K took 4.018 / 4.033 µs and that Rust version
took 0.401 / 0.439 µs. The paired penalty was +893 / +858%.
For the trailing space the paired difference was open at +3.6 / +2.2%.
K took 10–15% less time on dense ASCII edits. See `src/resume.rs`
and `results/resume/k.csv`. The runs used different processes and
comparison sets. Compare arms within each run.

### Cost and review

[observed] [Astra](reviews/0038-titlespans.astra.md),
[Fable](reviews/0038-titlespans.fable.md) and
[Neon](reviews/0038-titlespans.neon.md) independently reviewed the
pilot and requested revisions. We added the cut, fallback and scalar
tests, made the proof assumptions explicit, inspected the linked
instructions and tested Rust with NEON and resumable scanning.
The pilot overlapped compilation and is excluded from the table.

[observed] We also tested a 64-byte stack buffer for changed middles
of at most 64 bytes, validating only those bytes. This saved 15–19%
on the trailing-space navigation case against the retained version.
The caller frame grew from 224 to 288 bytes and default linked text
from 256,296 to 257,000 bytes. Prior K used 255,464 bytes. The buffer
left distant edits unresolved. Neon favored keeping the buffer.
Astra and Fable requested more evidence. Keep it as a measured
alternative until it can serve the resumable implementation.

[observed] A separate sweep covered 19 lengths, nine shapes and 16
offsets. At 64 bytes enabling the scan saved 59% on clean ASCII but
cost 7% with non-ASCII at both ends. At 32 bytes those figures were
29% saved and 15% lost. These are single-layout section medians.
Keep 64 provisional until we have representative input frequencies.
See `results/threshold.md`. Forced checks still use the same cutoff.

[observed] Across six paired builds, the complete K static library
took 1,110 ms clean and 1,073 ms after changing a limit elsewhere
in the module. Prior K took 1,105 and 1,044 ms. Paired changes ranged
from −19% to +26% clean and −5% to +33% edited. See `results/compile.md`.
These builds include verification and omit source generation and the
Rust application link. Authoring time remains unmeasured. Explicit
vector operations were sufficient. Repeated bounds guards, a counted
loop with early exits and status conversions on certified calls still
made the implementation harder to read.

[inferred] **Try resuming the scan after each changed run.** Preserve
the context across cuts and compare with both Rust versions before
changing any compiler heuristics. Defer a language RFC. Removing UTF-8
validation or changing the trust placed in returned spans would need
a separate proposal and evidence about actual written contents.

## Resuming after an edit

[inferred] **Keep the interior scan and delayed allocation in the
experiment. Keep shipping Rust.** The [previous version](#reusing-title-text)
spent most of its time between two distant edits scanning untouched
letters. That gap against Rust shrank from about tenfold to 9–11%
in navigation. Many small edits still favor the independent Rust
implementation. The next useful measurement is how often real titles
have these shapes, before adding another specialization.

[observed] In the [K scan](../examples/line_break/white_window.lsrk.in),
`NormalWindow` identifies bytes that might change. The new `NormalGap`
identifies unchanged bytes *inside* that window. Starting 16 bytes in,
`normal_gap` looks for at least four consecutive stable vector blocks.
It leaves one or two bytes on each side so the adjacent pieces have
visible anchors. A gap saves at least 60 bytes of scalar work. Two end
offsets mean write or check the remainder normally.

[observed] The first version checked the whole window before looking
for gaps. Non-ASCII at both ends made this expensive even with no edits.
The revised [host](../examples/line_break/white_normal.rs.in) asks for
the next gap first when at least 128 bytes remain. It checks the piece
before the gap and continues on a strictly shorter tail. All clean
pieces return the original loan. At the first edit Rust allocates once,
copies the clean prefix and alternates initialized slices for K writes
with copies of gaps. It validates the final UTF-8. K still decides what
to change. Rust handles range checks, output ownership and fallback.

### Two comparisons

[observed] The first experiment compared the whole-window check with
the previous K port and a 64-byte stack alternative. The second added
the revised check, separate Rust implementations and the same two
link orders. We measured both `collapse_normal` and the real Exact3
`Navigation::chrome_item_spec` on synthetic trees at `c412b1a3`. Setup
was outside timing. The M5 Ultra runs used 32 fixtures, two link orders,
six launches and 18 reversed pairs per order. As in the earlier trial,
the 5th through 14th ordered pair changes must clear 3% and the duplicate
noise range in both builds. Every launch median must agree on direction.
An open result leaves parity unresolved.

[observed] Navigation medians below are in microseconds for each link
in the second experiment. Prior K only skipped unchanged ends. Rust
Resume is the independent NEON implementation that emits substrings as
it scans. The final column uses paired time changes. Negative favors K.

| Input | Prior K | Revised K | Rust Resume | Revised K vs Resume |
| --- | ---: | ---: | ---: | ---: |
| Two tabs 3,840 letters apart | 3.930 / 3.953 | 0.442 / 0.453 | 0.408 / 0.398 | +9 / +11% |
| Clean Unicode ends, 4,096 ASCII letters | 3.126 / 3.112 | 0.333 / 0.337 | 0.382 / 0.390 | −14 / −12% |
| Same ends with trailing spaces | 6.869 / 7.044 | 0.443 / 0.453 | 0.388 / 0.397 | +13 / +12% |
| 35 clusters of edits | 4.293 / 4.341 | 1.441 / 1.515 | 0.591 / 0.609 | +142 / +154% |
| Directional controls around spaced text | 6.254 / 6.329 | 0.492 / 0.507 | 4.687 / 4.771 | −89 / −89% |

[observed] For the distant tabs the paired navigation changes against
Resume were +9.3% (5.6 to 13.6%) and +11.5% (9.0 to 13.4%). In
isolation they were +12.5% and +13.1%. Against prior K the revised
version saved 89% in navigation and 92% in isolation. The first version
had left the comparison against Resume open. The two runs used different
sets of alternatives. Only compare implementations timed together.

[observed] Against prior K, 11 cases improved and 21 stayed open in
both the section and navigation. Moving the clean decision inside the
scan saved 89% and 85–86% on the two Unicode-end cases in navigation.
The remaining 30 comparisons with the whole-window check stayed open.

| Revised K comparison | Faster | Slower | Open |
| --- | ---: | ---: | ---: |
| Section vs shipping Rust | 23 | 7 | 2 |
| Navigation vs shipping Rust | 20 | 5 | 7 |
| Section vs Resume | 8 | 22 | 2 |
| Navigation vs Resume | 6 | 18 | 8 |

[observed] The five navigation losses to shipping were short Arabic
labels, directional controls, repeated breaks with controls, trimming
and zero-width cases. The largest two cost 31–36% more. A single-layout
probe of clean 4,096-byte strings found a cost to looking for a gap
where none exists. Relative to checking the whole window first, the
revised section took 4% longer for repeated Arabic letters and about
10% longer for repeated CJK characters and emoji. These are diagnostic
medians, without an integrated comparison. No production distribution
or other CPU was measured.

### What the panel changed

[observed] [Astra](reviews/0038-textgaps.astra.md),
[Fable](reviews/0038-textgaps.fable.md) and
[Neon](reviews/0038-textgaps.neon.md) challenged the pilot. We separated
the gap type, added the revised clean decision and retained the stack
alternative for comparison. The independent [second Astra](reviews/0038-checkgaps.astra.md),
[Fable](reviews/0038-checkgaps.fable.md) and
[Neon](reviews/0038-checkgaps.neon.md) reviews preceded the revised
timings. We then tested later failures, clean text without gaps,
non-inlined Rust helpers and a Rust scan that leaves a terminal space
for scalar processing. That last change reduced Resume's 4.7 µs on
spaced text to about 1.15 µs but slowed the distant tabs to about
1.02 µs. A single Rust reference would obscure these differences.

[observed] The Rust controls also include safe word scans and the same
decomposition with and without an extra ASCII shortcut. Both languages
use vector loads and comparisons on Arm64. The K caller still crosses
the ABI for gap discovery, checking and writing. Its linked loop retains
range guards. Rust can inline calls and recognizes certain UTF-8
sequences directly. These timings cannot assign the remaining difference
to the boundary alone.

[observed] Requested allocation counts and peaks matched shipping on
both passes for all 32 fixtures. Distant edits led to one allocation of
4,098 bytes in the section, seven allocations and an 8,320-byte peak in
navigation. Both implementations retained capacity 65,536 when 65,536
tabs collapsed to an empty string. The revised caller used a 224-byte
stack frame and 260,840 bytes of linked probe text, up 768 text bytes
from prior K. The stack alternative validated narrow pieces separately
and won eight navigation cases against the revision, including the
distant tabs. It lost three, used a 352-byte frame and 262,376 bytes
of linked text. It still checks the whole middle first.

[inferred] Keep the stack implementation as a comparator. Its gains
warrant testing narrow validation with the same delayed decision if
large titles prove important. Repeated crossings on short pieces and
the extra pass over dense text favor trying a fused K scanner first.
Neither result justifies changing the compiler or trust boundary yet.

### Correctness and authoring

[observed] The [Lean model](../examples/line_break/NormalWindow.lean)
now proves composition for a finite plan of gaps and the equivalence of
checking for changes piece by piece. The latter uses non-expansion in
classified cells. Separate lemmas cover class adjacency, the minimum gap
and index arithmetic. The byte-pair lemma uses native `bv_decide`.
There is still no proof connecting every vector lane, the chosen cuts,
the three-state clean test, the emitted bytes or linked code to the model.
The 910 safety sites and 17 existing postconditions all passed. The
ordinary build emitted zero checks and the forced build 619.

[observed] The [tests](../examples/line_break/white_normal_tests.rs.in)
cover repeated gaps, unchanged prefixes before a late edit, borrowing,
control preservation and written bytes. Each native, forced and scalar
vector run matched an independent oracle on 2,097,665 gap inputs and
2,097,281 outer cuts. Ordinary and forced builds each passed 333 release
tests plus three full Unicode tests and 285 debug library tests.
A separate replay saw zero fallbacks on all 87 fixture strings.

[observed] Rust recovered from 23 injected failures including errors
after a clean prefix. It accepted an incorrect valid prefix and a false
in-range gap. A gap hiding a tab between clean pieces can even make
the wrapper borrow an incorrect result. These were injected failures.
The eight implementations in the direct follow-up handled the actual
hidden-tab inputs correctly.

[observed] Inlining `(text.len-1)/16` in the loop header failed a Lean
cutpoint. A named `groups` local passed. Record-field postconditions
on `result.begin` and `result.stop` failed with `LSR0102`. The new result
type produced identical K object files to the first version. Six paired
builds of the assembled K static library took 906 ms clean and 906 ms
after editing an unrelated limit, versus 903 and 898 ms before the new
scan. Paired ranges were −2.5 to +1.1% and −0.9 to +2.1%. These include
verification and omit generation and the Rust application link. Authoring
time was unmeasured.

[inferred] Keep the proof sensitivity as a compiler reproducer. Defer
a language RFC. A field bound alone would accept the injected false
gap. See `Laser-ScanAgain.QM2Iya` for the complete sources, the two review
inputs, `results/{boundary,lazy}/`, `results/pressure.md`, compiler reports
and `src/start.sh` for replay.

## Graphemes in the line engine

[inferred] **Keep the combined experiment and retain shipping Rust.**
The [example](../examples/line_break/README.md#try-it) now uses K for
grapheme decisions throughout the experimental line engine. Set
`LASER_GRAPHEMES=rust` to measure the previous port in isolation.
Combined paragraph preparation beat shipping on seven of eight inputs.
We could not isolate an incremental preparation win from changing
graphemes. Short labels, ASCII and scheduling remain adoption risks.

[observed] The [same K source](../examples/grapheme/kernel.lsrk.in)
drives character stepping, synchronous offsets, scheduled scanning and
the count exported to TypeScript. In a separate trace the scheduled
entry ran in paragraph preparation, CSS and both itemization sites,
including resegmentation at a style split. The [adapter](../examples/grapheme/adapter.rs.in)
uses the existing line scheduler's credit calculation. Rust owns the
input and output, final scheduled endpoint, allocation, suspension
and recovery from short capacity. The checked prefix helper for
synchronous calls still trusts generated store counting and publication.
The scheduled path only lends initialized slices. Neither retains a
native loan across a pause.

### What changed in preparation

[observed] At Exact3 `c412b1a3` on an M5 Ultra, we varied the line
engine and grapheme implementation independently. These are paired
changes in elapsed time for two link orders. Negative favors the
candidate. Each job constructs items, prepares the paragraph with a
unit budget and deterministic shaper, drops the job and drains the
queue. Layout runs separately for correctness. Labels cover 12 strings.
Other rows are single synthetic inputs.

| Preparation | Both K vs shipping | Add K graphemes to K lines | Add K graphemes to Rust lines | Both K vs forced checks |
| --- | ---: | ---: | ---: | ---: |
| Labels | +12 / +5% | 0 / −1% | +2 / −3% | 0 / −7% |
| ASCII prose | −15 / −14% | +1 / −1% | 0 / +1% | −4 / −5% |
| Plain ASCII | −21 / −21% | +2 / +1% | 0 / −1% | −4 / −3% |
| CRLF across chunks | −23 / −19% | +1 / −2% | +2 / +1% | −9 / −4% |
| Mixed scripts | −13 / −15% | −2 / −3% | −1 / −7% | −5 / −4% |
| Combining marks | −12 / −15% | +1 / −1% | −2 / −3% | −2 / −1% |
| Indic | −14 / −13% | −3 / −1% | −1 / −3% | −4 / −4% |
| One long cluster and x | −38 / −38% | −11 / −7% | −3 / −8% | −4 / −4% |

[observed] All three columns on the right remain open. Each link used
18 pairs in reversed executable order. Ranks 5 and 14 must both clear
3% and the duplicate executable's corresponding noise range. All three
groups of six pairs must agree on direction in both links. Mixed
preparation took 614 / 655 µs against 709 / 752 µs shipping, with paired
ranges −16.4 to −11.8% and −21.3 to −10.6%. Labels took 36.3 / 35.0 µs
against 32.7 / 33.0 µs, with ranges +7.5 to +23.4% and +0.8 to +8.9%.
This conservative screen has limited sensitivity. Open includes likely
regressions. It cannot establish parity.

[observed] Three more controls retain K lines. Rust uses the same
property table with the same batching protocol, a fused validating
scanner or Rust characters for scheduled Unicode. All 24 preparation
comparisons stayed open. The section tells a different story.

- [observed] Scheduled mixed scripts, marks, Indic and the long cluster
  were 29–58% faster than shipping but 22–41% slower than Rust with
  matched batching. Each fused alternative won all eight
  scheduled comparisons. Plain ASCII took 2.94 vs 1.07 µs on the first
  link. Stepping through the scalar ABI cost 7.6–7.9 times shipping on
  that input. Rust has a printable ASCII shortcut and can inline it.
- [observed] Synchronous offsets beat shipping on six inputs, lost on
  plain ASCII and left CRLF open. Five losses and three open against
  tuned Rust. CSS won five against shipping, with three open. K CSS
  lost 19–22% on the long cluster against all three Rust controls.
  Ordinary K beat forced checks for synchronous ASCII by 24–33%.
  All eight scheduled comparisons with forced checks stayed open.

### Agreement, cancellation and work accounting

[observed] Offsets, CSS decisions including the two normalized history
words per break, 12 styled splits, runs and printed layouts agreed.
Keeping either line implementation fixed, the grapheme swap preserved
the entire output including poll counts and credit. In the broader
itemizer replay, all six configurations returned the same answers and
request ranges, including 55 matching fault traces. K lines changed
the request poll for 20,404 of 49,632 requests and the remaining credit
in 492 of 672 integrated jobs. The differences were identical with
Rust and K graphemes.

[observed] Restoring just the work charges for the [removed level copy](#shaping-run-boundaries)
in a diagnostic build restored all eight preparation poll totals.
Mixed text went from 697 back to 715 polls. The itemizer still issued
512 requests on a different poll and 334 jobs returned different credit.
The diagnostic retained the current lookahead and batching. It did
not restore the copy. No artificial charges were kept.

[observed] The [retained regression](../examples/grapheme/schedule.rs.in)
polls the original and K paths together, checks cancellation at every
suspension on 51 inputs across all 256 starting balances, and exercises
short hints and non-yielding work. Charging one less ASCII byte in a
throwaway adapter made it fail. Additional tests covered 23,296
completions, 54,468 cancellations and 19,340 suspension positions per
build. Both implementations scan for ASCII before the first yield.
Starting at credit 255 on 8 MiB of ASCII, median time to the first pause
was 80 µs in the combined test build and 81 µs in shipping's test build.
Individual polls can take longer. Work credits give no latency bound.

### Review and follow-up

[observed] [Astra](reviews/0038-together.astra.md),
[Fable](reviews/0038-together.fable.md) and
[Neon](reviews/0038-together.neon.md) reviewed independently. Their
excerpt omitted the forced and grapheme-only rows. The table above
and `results/comparisons.txt` supply them. We added the non-yielding
test, fault injection, latency probe, storage trials and native
comparison after review. Astra's leading linker counterexample is
resolved by the [pinned Unicode 18 rule](0036-exact3-graphemes.research.md#unicode-18-linker-rule).
Lines 179–180 of `GraphemeBreakTest.txt` explicitly join the proposed
pair with and without an intervening mark. Both builds passed the
853 rows, 2,208 resumable scans and all four integrated Unicode suites.

[observed] Grapheme substitution preserved scheduled and preparation
allocation counts and peaks. Combined mixed preparation requested 2,559
allocations including growth, with a 576,740-byte peak against 2,563
and 585,300 shipping. Synchronous mixed offsets changed from 12 calls
and 32,768 bytes to one and 36,872. On the long cluster, the synchronous
output reserved 18,456 bytes against Rust's 32 for three endpoints.

[observed] In a separate single-layout test, counting first cut this
to 24 bytes but added 95% time. Four stack slots also used 24 heap
bytes, then cost 88% extra time on a fifth endpoint. Collecting batches
of 256 in scratch used 32 heap bytes and 2,048 stack bytes for offsets.
It raised the mixed-text heap peak from 36,872 to 48,128 bytes across
six allocations. Keep these as controls. None improves storage and
time consistently.

[observed] The linked K Unicode loop calls `decode` and `advance` per
scalar. Matched Rust emitted neither call. We tested Clang hints only
at the two uses in `resume`, keeping the K inputs and runtime checks
fixed. The first attempted link picked up the original library for
every variant. We rejected those binaries before timing, isolated
library lookup and verified the actual calls in each link. The
unchanged rebuild matched the original native object.

[observed] Inlining both reduced scheduled mixed time by 20.5% and
18.8% (ranges −24.5 to −10.5% and −20.5 to −13.9%) and helped marks
and the long cluster. The latter still lost 21–25% to matched Rust.
No preparation improvement cleared the rule. Grapheme object text
grew from 4,628 to 5,104 bytes, above the [earlier limit](0036.006-multiple-callers.rfc.md#revised-decision).
One hint alone helped only the long cluster with `decode`. These
modified C experiments support inspecting individual calls. They
leave compiler defaults and the earlier RFC disposition unchanged.

### Authoring and verification

[observed] Joining the ports needed no new K syntax. The costs were
the ordered overlay patches, manual edit to the line binding and two
sets of build flags. Standalone K and both directions through Ibex3
with copied and borrowed inputs agreed on 2,007 cases per executable.
The script interface still exposes only `count`. The native probes
linked without Ibex3. Lean approved 910/910 line sites and 63/97
grapheme sites. The grapheme build emitted 35 checks, 77 when forced.
The prefix count bound is proved. Segmentation, the scheduler and
machine code have no end-to-end proof.

[observed] Median clean builds of the verified static libraries took
905 ms for lines and 248 ms for graphemes. Six changes to a limit in
the line engine took 924 ms median, and six changes to the ASCII
threshold in the separate scanner took 256 ms. Rebuilding both in
sequence took 1,180 ms median on edits. These measurements omit source
generation, Rust compilation and application linking. Authoring time
was unmeasured.

[inferred] Defer new language changes. Keep the simpler adapter,
two independently buildable libraries and the Rust control. Address
the remaining scheduling differences and profile the whole preparation
path before another scanner specialization. The local packet
`Laser-WholeText.CkTsQk` includes `src/start.sh`, review inputs,
all paired data, allocation logs, linked assembly and rebuild instructions.

## Scheduling the itemizer

[inferred] **Keep the repair in the combined experiment. Keep Rust in
production.** The [previous mismatch](#agreement-cancellation-and-work-accounting)
disappears on the replay. Labels and frequent changes of run remain
expensive. The broader preparation gains do not establish an advantage
for this particular loop.

### Who pays for a boundary

[observed] Exact3 `c412b1a3` in `text/engine/src/itemize.rs` charges once
for each explicit bidi level before scanning. It also charges for the
first cell *excluded* by a run comparison. After the font service, that
cell costs another step as the start of the next run. The previous K
adapter counted neither the level pass nor that second visit. It could
also spend credit on future runs before a callback.

[observed] The [K job](../examples/line_break/itemizer.lsrk.in) now
reports how much of the scan precedes the next action. Start counting
at the later of the open run's head and this window's first cell. Stop
after the first excluded candidate, or at the end of the available
rows. Pay for an unfinished tail before refilling. A rejected cell that
can close the previous run costs one probe. Never advance past it.

[observed] The [host](../examples/line_break/shaping.rs.in) reserves
the level steps one wrap at a time. K still resolves levels during
the row scan, with no intermediate level vector. After edges or
[font service](../examples/line_break/itemizer.rs.in), the host owes
the entire reported charge. On a fresh fill it already paid the first
step before borrowing, so it subtracts one. Private preview is bounded
by that step and the remaining uninterrupted credit, at most 64 rows.
A later run cannot issue its request early. Rust owns the inputs,
replies, compacted words, typed output, task and counter. The data must
stay fixed while numeric positions are live. Each native loan ends
before yielding. These are logical step guarantees for the tested
paths. Preview can move computation and allocation relative to a yield.

### Evidence at the service boundary

[observed] In the original trace across 1,696 jobs, request
ranges and answers still match. Requests issued on a different poll
fell from 20,404 of 49,632 to zero. Total poll mismatches went from
267 to zero and credit differences from 492 of 672 jobs to zero.
Mixed preparation again takes 715 polls. The 55 isolated failures
and 1,024 isolated balance checks still agree.

[observed] The new full-service replay combines 12 input shapes,
explicit and compact directions, three styles, different limits and
all 256 starting balances. It matches through 6,144 completions and
2,865 cancelled prefixes, including 214,625 requests across replays.
Four seeds exercise every cut. A separate replay injects 11 bad second
responses after a successful call at three run lengths. All 8,448
cases match Rust on request polls, ranges, failure category and
remaining work. In the allocator experiment 5,019 pending drops and
60 completions per revised build matched Rust's cut positions. Live
requested bytes returned to baseline, fragment counts stayed fixed
and release queues were empty.

[observed] A deliberately retained negative control in the evidence
packet pays a buffered charge across a wrap before suspending. The
completed jobs agreed, yet 15 cancelled prefixes had the wrong balance.
The new [drop test](../examples/line_break/shaping_tests.rs.in) catches
it at 249 remaining uninterrupted steps instead of 255. The retained
adapter stops at the wrap. Two malformed-input tests now require
specific failure messages.

[observed] The example passed 336 release tests and four full Unicode
suites on both `c412b1a3` and `3c38ece215`. Both revisions have the same
text engine tree. The no-std library and companion Lean examples
built. The line module went from 910 to 913 checked sites, all approved
by Lean. The first edit added one after narrowing the charge to u32
and left one overflow check. Adding before narrowing fixed it. No
proof connects the charge formula to Rust scheduling or machine code.

### Cost of matching the schedule

[observed] M5 Ultra, release builds, deterministic shaper, the same
eight preparation inputs, two link orders. Changes in elapsed time
for the revised overlay against shipping Rust follow. Negative is
faster. Preparation includes creation through queue drain with a unit
budget. Layout agreement was tested outside the timed region.

| Workload | First link | Reordered |
| --- | ---: | ---: |
| Twelve labels | +10.0% | +10.6% |
| ASCII prose | −15.7% | −17.1% |
| Plain ASCII | −22.9% | −22.7% |
| CRLF across chunks | −21.6% | −23.0% |
| Mixed scripts | −15.1% | −12.6% |
| Combining marks | −17.2% | −17.3% |
| Indic | −16.5% | −15.9% |
| Long cluster | −38.7% | −37.5% |

[observed] Seven wins and one loss under the paired screen in
`Laser-Schedule.WYPzFc/results/final.txt`. Ranks 5 and 14 of 18
reversed pairs must clear both 3% and duplicate noise, with consistent
direction in each third and on both links. The label intervals were
+5.7 to +11.1% and +8.3 to +17.7%. All eight comparisons against the
previous overlay, forced checks and the stronger Rust loop remain
open. An open result gives no evidence of parity.

[observed] Scheduled itemization alone won eight of twelve against
shipping, lost on short text (+25–32%) and brackets (+14–16%) and
left two open. Synchronous itemization lost on the same two (+54–62%
and +25–27%). Some small costs can hide inside the screen. Scheduled
brackets took 2.9 and 5.6% longer than the previous port. On both
links the stronger Rust control reused the font job, advanced the
same monotone edge cursor and specialized uniform styles. It kept
K scripts, edges, graphemes and font replies. Against it the scheduled
K loop won on long uniform text, lost on brackets and accent changes
and left nine open. Batching, validation and crossing costs still
differ. This comparison cannot isolate the language.

[observed] The scheduled future stayed at 1,440 bytes against 1,240
shipping and 1,152 in the stronger control. A 16-cell trial cut this
to 1,248. Long uniform scans took 17–24% longer by median in a noisy
run that left all window comparisons open. Keep 64 for now. Scheduled
peak requested bytes stayed unchanged across the twelve inputs versus
the previous overlay, including 8,868 versus 14,268 shipping on long
uniform text. Combined preparation peaked higher than shipping on
labels (9,580 versus 8,916), plain ASCII and CRLF. Linked benchmark
text grew 832 bytes over the previous overlay on the first link.

[observed] Separate instrumented tests timed individual polls including
512 alternating-style cells and 1,024 coincident empty boxes. For those inputs
the revised p99 was 209 and 1,125 ns respectively against 333 and
1,333 ns shipping. Worst observed revised polls were 750 and 18,500 ns.
These runs include timer noise and different machine load. They give
no upper bound on pause latency.

### Review and follow-up

[observed] [Astra](reviews/0038-cadence.astra.md),
[Fable](reviews/0038-cadence.fable.md) and
[Neon](reviews/0038-cadence.neon.md) recommended retaining an
experiment and withholding adoption. Their concerns led to the
stronger Rust control, full-service sweep, fault, cancellation,
buffer-size and poll measurements above. The first timing table's
identical prose and RTL medians came from distinct samples. The two
central pair sums were 1,155,625 and 1,165,166 ns for prose and
1,157,375 and 1,163,416 ns for RTL. Both have the same average.

[inferred] Named job fields made the accounting change small in K.
The hard parts were the three positional service arguments, deciding
whether the first step had already been paid and keeping validation
order intact. Document the [payment rules](../examples/line_break/README.md#paying-for-each-shaping-span)
and keep the direct regression. No new syntax or compiler rule is
justified here. Profile the repeated crossings on short runs with
real shaping before combining job setup or specializing single
replies. A matched Rust batch implementation, interactive traces and
a complete proof of cancellation remain open. The local packet
`Laser-Schedule.WYPzFc` contains the controls, reviews, raw data and
rebuild instructions.

## Shaped run cache

[observed] Exact3 at c412b1a3 keeps a shaped run so that later line
breaks can reuse its glyphs. The [experimental overlay](../examples/line_break/README.md#shaped-run-cache)
now uses K to decide whether a second table of cluster offsets is needed,
compact adjacent equal keys, combine two columns of safety flags, search
glyphs or keys and decide whether to reuse or reshape. The previous K
overlay kept these operations in Rust. Rust still owns the glyphs, heap
storage, sort for unordered public inputs, queries over arrays wider
than a K view, scheduling, and actual font work.

[observed] The adapter grants a bounded window after paying its first
charge. K returns the position of the first failing comparison so Rust
can charge exactly the inspected prefix. All native loans end before
suspension. The mask builder borrows both boolean slices and first
allocates for nonuniform results above 64 supplied flags. A missing
flag cannot authorize a cut. The original unconditional end sentinel
remains in the explicit table.

[observed] The first four new tests exercise the mask representation, lookups
including reversed and unordered rows, 1,024 line decisions and seven
construction histories at all 256 starting balances. The first test
oracle incorrectly allowed a break at byte 8. Its distinct index was
three and the break flag was set. Fixing the expectation made both
builds pass. Lean approved 932 of 932 check sites in the combined module,
with 0 or 638 emitted checks in the two builds. The checked sites
establish neither cache semantics nor native correctness. The same
policy passed 64 combinations in a standalone K launcher, a TypeScript
caller and a K caller going through TypeScript. Only the policy crosses
the scripting boundary. The combined native text job uses no Ibex.

[observed] Before the final test addition, both release example runs passed 340 tests and four full
Unicode suites, at c412b1a3 and 3c38ece2. Eight layout results including
the recorded suspension counts and twelve split styles matched shipping
Rust. Peak incremental heap bytes and allocation counts matched the
previous overlay on all eight. The section queries allocated nothing.
Building including a cloned reply peaked at 396 bytes for 18 glyphs,
45,056 or 45,312 bytes for 2,048 direct glyphs and 53,252 for the two
repeated-key cases. This excludes the stack, including 1 KiB of scratch
on the compaction path.

[observed] Named boolean fields carried over to TypeScript without glue.
The search was harder to write. The checker left one obligation for the
guarded sum of base and half width, including a widened attempt. The
final code tests for carry after explicit wrapping addition and checks
the index before reading it. Sharing the search between table and glyph
storage also required supplying an unused empty slice for a glyph range.

### Measuring author control

[observed] On an M5 Ultra we compared two release link orders. Each
of 18 rounds used a shuffled order and its reverse. We used the mean
of the two times per arm and median paired percentage change. Ranks
5 and 14 had to clear the larger of 3% and both absolute endpoints
for a repeated K process. All thirds had to agree on direction on
both links. These are descriptive comparisons without a correction
for multiple outcomes.

[observed] Against the previous combined port, creating and dropping
a cache including a cloned reply took 23–75% less time across five
cases. A batch of 128 pairs of cluster and safety queries cost
89–183% more. All eight preparation comparisons remained open.
Preparation included scheduling and draining releases. The untimed
output check also laid out the result. Six preparation cases favored
the combined port over shipping Rust. That comparison also changes
the rest of the text engine.

[observed] [Astra](reviews/0038-glyphcache.astra.md),
[Fable](reviews/0038-glyphcache.fable.md) and
[Neon](reviews/0038-glyphcache.neon.md) independently challenged
the construction comparison. Original Rust paid per glyph and could
rescan flags. We gave Rust the same windowed charging, stack scratch
and one-pass mask construction. Its lookup and policy stayed in Rust.
We also separated the two public searches. The real callers in
`lines/prepared.rs` and `lines/walk.rs` can need only one. This
second run timed preparation **and** layout together. It included
explicit bounds checks on the counts the K adapter consumes.

[observed] Median change in elapsed time against that Rust control,
in percent, with the two link orders separated by a slash. Positive
values mean K took longer. Each query batch here uses 128 offsets.

| Input | Construct | Find cluster start | Test safe cut |
| --- | ---: | ---: | ---: |
| 18 glyphs | +16 / +5 | +98 / +130 | +102 / +106 |
| 2,048 uniform | +15 / +21 | +77 / +88 | +76 / +112 |
| Sparse flags | +27 / +25 | +63 / +87 | +69 / +96 |
| Repeated clusters | +10 / +3 | +106 / +165 | +127 / +148 |
| Right to left | +17 / +2 | +126 / +164 | +126 / +134 |

[observed] All five construction comparisons were unresolved. For
example, the first sparse interval was +9.85 to +54.01% with a
20.43% repeat band. Both searches lost on all five inputs. All
eight integrated comparisons remained open against both the prior
port and the new Rust control. Four favored the combined port over
shipping Rust. The other four remained open, including the short
label at +5.73 / +11.30%. Allocation counts and peak incremental
heap bytes were the same for both versions of the combined port
and the new Rust control on these jobs.

[inferred] Withdraw any attribution of the initial construction gain
to K. It mattered more to give Rust the same algorithm than to
optimize the compiler. A fused request could benefit callers needing
both answers, but duplicating the search cannot explain the losses on
individual calls. The linked Arm64 `laser_cache_key` already branches
on the storage kind before the loop. Conditional selection updates
the base. Carry, index, width and trip checks remain. The code shows
where to look. It does not measure their individual costs.

### What the checks missed

[observed] Astra identified an inherited issue. Given unordered
clusters `[8, 5, 8, 4]`, constructing a cache directly and requesting
`5..8` returned glyphs at `[8, 5]` in both versions. Filtering gives
`[5]`. Sorting offsets alone leaves glyph order and flags untouched.
`ShapeRequest::accepts` rejected this reply. Limit the reuse claim to
valid replies. Keep the public constructor question open in Exact3.

[observed] We added the final suspension to the drop tests. Across
8,455 starts per implementation, shipping Rust, K and forced K matched
the expected poll counts and remaining charges, including 6,663 drops
and 1,792 at the final yield. Net live allocator bytes returned to the
starting value after every attempt. Dropping a charge in a disposable
adapter failed the balance check. This measures observable checkpoints
and disposal. It does not trace every read within a window.

[observed] Following Neon and Fable we checked returned counts before
subtraction and slicing, separated charging from assertions and tested
the synchronous window at 4,095 through 4,098 and 8,194 glyphs. Native
status errors and invalid counts still panic in this experimental
host. The generated default cache functions contained no fuel debit.
The [Lean search model](../examples/line_break/CacheSearch.lean)
makes a rejected probe distinct from index zero. It proves that
33 probes suffice for any u32 length and that a true prefix gives
the exact partition point. The model assumes the intended predicate
and mathematical arithmetic. It does not verify the K translation,
the availability of the host data or compaction. In compaction,
each iteration writes at most one entry, so the number of prior
writes is at most the iteration index. The adapter always supplies
256 entries for at most 256 rows. These are manual arguments.

[inferred] Keep the experiment and keep shipping Rust. Reuse the
[comparison rule](0034-k-systems-architecture.research.md#reviewing-performance-on-a-port).
Next profile single queries inside a real caller. Compare an interval
search in both languages with one shared bound and separate entry
points for glyphs and offsets. Preserve checks until their redundancy
is established. Defer a compiler pass, new syntax and assembly.
These trials did not time authoring or clean builds against Rust.
The first K version already used windows, so the cost of a literal
per-glyph K translation remains unknown.

[observed] The local packet `Laser-GlyphCache.0j3gBR` contains
`protocol.md`, `results/comparisons.txt`, `results/full.txt`,
paired samples, native code, the Rust control, cancellation tests,
exact review input and reconstruction instructions.

## Certifying every cut

[observed] Tracing the [cache experiment](#shaped-run-cache) on eight
inputs with the deterministic shaper found 4,890 interior safety
lookups and no cluster-start lookups during preparation. Only one
immediate query repeated across preparation and layout. Layout made
four safety lookups and requested 1,731 glyph ranges, 1,727 of them
whole runs. A paired search would miss the frequent case.

[inferred] Make the decision once during preparation. For a freshly
built run with no offset table, construction checked that each
cluster offset exceeds the preceding one. If there are as many rows
as bytes and the first and last offsets are zero and length minus one,
each row index must equal its offset. For one such run that spans
the flow, has all flags safe and uses a nonjoining script, every
trimmed break position is safe. The original endpoint rule handles
the final cut. Retain the start check, per-break charges, packing
and edit state. Leave all other paths and public queries alone.

[observed] [K](../examples/line_break/cache.lsrk.in) reads at most
two offsets in the linked Arm64 helper. [Rust](../examples/line_break/cache.patch)
owns the decision to skip later queries. Public cache fields can be
edited, so the shortcut relies on the fresh local construction in
preparation. The [Lean model](../examples/line_break/CacheSearch.lean)
proves the answer at any in-range cut under strict order, endpoint,
size and safety assumptions. It leaves the producer, host and native
translation outside the proof. An early combined guard left one
check unresolved. Splitting the empty and length checks let Lean
discharge all 936 sites in the combined K program.

[observed] The first version captured the shortcut inside the lookup
closure and increased peak requested heap by 16 bytes per job.
Checking once before the two break loops restored the original
allocation counts and peaks on all eight jobs. Both versions removed
2,595 interior queries. ASCII went from 2,559 to zero, CRLF from
32 to zero and labels from ten to six. Combining marks and Indic text
accounted for all 2,289 remaining queries on multi-run preparation.

### Review and decision

[observed] [Astra](reviews/0038-densecuts.astra.md),
[Fable](reviews/0038-densecuts.fable.md) and
[Neon](reviews/0038-densecuts.neon.md) independently challenged a
version with a crate-visible method on a publicly mutable cache. A
caller could keep the endpoints and overwrite a middle offset. Now
[construction](../examples/line_break/cache.rs.in) checks the fresh
value privately before returning it with a separate boolean. Only
preparation consumes that boolean, for a single run after a successful
start check. The value never travels with the cache or across an edit.
The empty-flow test predated the change. A trimmed index maps to a
cell's byte offset or the end of the text in `Flow::byte`.

[observed] The [tests](../examples/line_break/cache_tests.rs.in)
include an edited middle offset and duplicate or descending offsets
around the 4,096-comparison seam. In disposable builds, removing the
all-safe, nonjoining or direct-storage check individually failed the
test. Restoring all three passed. With 11 texts, three wrapping
policies and both edit modes, all 66 comparisons matched the original
poll counts, remaining work, prefix flags, packed breaks and edit
state. Each mode took the shortcut in 24 cases covering 8,332
emergency opportunities. Both native check modes passed the release
and full Unicode suites and built without the standard library.

[observed] The panel saw a template with `ENABLE`. The emitted harness
calls `self.covers_every_cut(bytes)` once per enabled group for K and
matched Rust. It substitutes false for the previous port and shipping
Rust. On 128 probes into 2,048 dense rows, eliminating the searches
left 43–45 ns to check eligibility and count answers, down from
2,754–2,919 ns. Matched Rust took 41–43 ns. This measures work avoided.
On partial flags, repeated keys and right-to-left text, the K groups
still took 82–142% longer than the matched control. Per-query calls
are a candidate cost. The trial did not isolate their share.

[observed] With the final version, overall preparation plus layout
remained unresolved against both the previous port and matched Rust
on every input. The ASCII median paired time fell 13.84% and 10.87%
under the two link orders. A longer follow-up selected after review
fell 9.57% and 10.65%. One endpoint fell 4.83% against a 4.84% noise
threshold. Keep the result open. The complete overlay cleared the
screen against shipping Rust on ASCII, unbroken plain text, CRLF and
a wide cluster. It also includes many earlier changes. Labels took
11–12% longer by median with the comparison unresolved. Seven jobs
used 664 more peak requested bytes than shipping Rust. Mixed text used
44,696 fewer. The shortcut itself added no measured heap cost.

[inferred] Keep the experiment. Leave Rust in production. The
[performance priorities](0000.000-fire-goals.principles.md#performance-priorities-for-k)
favor giving authors control over where work happens. Ordinary K already
emits the two loads. Defer assembly, compiler changes and new syntax.
The split guard is useful verifier feedback. One example is weak
evidence for a language proposal. Next measure how often real shapers
mark cuts unsafe and test batching the remaining multi-run queries
with their original order, joining policy and work boundaries.

[observed] The local packet `Laser-CacheQueries.GuVRzq` contains the
three versions, exact panel input, traces, linked code, test logs,
`protocol.md` and paired samples. On a busy M5 Ultra, each link used
18 shuffled rounds with reversed repeats. Compute each time change
from paired means, then take the median. Require ranks 5 and 14 to
clear the larger of 3% and the duplicate run's absolute endpoints,
with consistent direction in every third on both links. These are
exploratory comparisons on a deterministic shaper. They establish
neither real-font coverage nor parity.

## Rejecting a split grapheme

[observed] On 2026-12-14 the [previous shortcut](#certifying-every-cut)
qualified **zero times in 11,020 shaped runs** with the system font on
an M5 Ultra running macOS 27.2.1. All 271 browser paragraphs laid out
at widths 320 and 165 on both passes. No run carried `AllSafe`. At
width 320 there were 2,579 interior safety queries in preparation and
1,640 in layout. Of those 4,219 queries, 443 concerned `AllUnsafe`
runs. In mixed runs a direct byte position located the glyph in 138
cases. Another 3,574 missed that test and 64 used a separate cluster
table. Of 11,691 glyph range requests, 10,856 asked for the whole run.
These are counts, not time savings. The [author control study](0034.013-specification-driven-optimization.research.md#inspect-the-implementation-that-ran)
draws out the consequence for profiling.

[observed] A separate 6,912-byte input aborted shipping Rust and the
previous K overlay. The smallest reproducer in that input was U+0915
followed by U+0301. The only grapheme boundaries are bytes 0 and 5.
Core Text used `.SFDevanagari-Regular` through byte 3 and `.SFNS-Regular`
for the combining mark. The font service split one grapheme even
though both substrings were valid UTF-8. See `text/engine/src/itemize.rs`
and LLP 1186 in Exact3 `c412b1a3`, and the [platform test](../examples/line_break/coretext.rs.in).
Installed fonts can change the result.

[observed] The experimental [K check](../examples/line_break/font_cut/kernel.lsrk)
rejects an invalid end. The [batch](../examples/line_break/replies.lsrk.in)
checks continuity. The [adapter](../examples/line_break/itemizer.rs.in)
maps bad ranges, split graphemes and incomplete coverage to the existing
`LeafFailure::InvalidReply`. An insufficient service limit still returns
`Unavailable`. Broken internal transitions remain programming errors.
The full input now returns `InvalidReply` with ordinary K, all native
checks forced, and a Rust control with the same error policy. No font
substitution or rendering fix is claimed.

[observed] Just returning the error left new text and old lines in an
editable paragraph. The [edit overlay](../examples/line_break/itemizer.patch)
now commits new style pieces only on success. A local edit saves the
removed bytes on the stack up to 32 bytes and in an owned string above
that. It puts them back on preparation failure. A nonlocal edit works
on a private string. The [retry tests](../examples/line_break/edits.rs.in)
inject failure at each request of a reflow, including after provisional
shaping, and compare the retry with a clean edit and a fresh layout.
Other cases cover styled and plain text, multibyte deletion and the
larger backup. A failed growth can retain capacity. This covers
returned preparation errors, excluding panics and host side effects.

### What callers can rely on

[observed] The same K function runs [from TypeScript](../examples/line_break/font_cut/main.ts)
and [from K through TypeScript](../examples/line_break/font_cut/app.lsrk).
It needs a valid UTF-8 request, an already accepted start and a supplied
successor grapheme boundary. It tests progress and the end, trusting the
start and the supplied table. The end of the request is allowed even for
a bounded prefix of an oversized grapheme selected by the adapter.
This is **one check inside the protocol**. A script supplying its own
offsets cannot use this function alone to establish grapheme boundaries.

[observed] Native K and both script directions in loan and snapshot
mode agreed with hand-specified cases on 95 inputs per executable,
including a 1 MiB input. Both bridge modes rejected a negative,
overflowing, fractional, infinite or NaN record field at runtime.
Both read a subarray at offset one correctly. Replacing the script
answer changed the K caller's result. The standalone build reported
no Ibex dependency. The K body's allocation guarantee stops at the
script bridge. These tests do not measure copying or prove loan lifetimes.

[observed] Lean approved 938 of 938 portable safety sites in the
assembled module. The release builds omitted or forced 642 checks.
These counts do not prove Unicode segmentation, rollback, bridge code
or native equivalence. Putting the load inside `stop < text.len` worked
where excluding larger and equal values first left an open site.
A sibling native import rejected the record signature, so the standalone
entry lives with the function. Both reproductions are in `first/`.
There is no new syntax proposal on this evidence.

### Performance and review

[observed] The public line and prefix results on 15 valid layout cases
and the final text, epoch and lines on three edit cases matched in five
builds. The controls were shipping Rust, Rust with the recovery changes,
previous K, revised K and revised K with checks forced. The revised
K build also passed the release suite without timing hooks, the four
full Unicode conformance tests, a core-only build and the existing
Lean models. The forced build passed the debug library suite as well.

[observed] On the 271 paragraphs at width 320 the median was 44.01 ms
for revised K, 45.65 ms for Rust with recovery and 44.36 ms for shipping
Rust. Paired K changes against those Rust builds were −2.71% (ranks
5 and 14 at −7.36% and +6.52%) and −0.53% (−5.22% and +1.90%).
Each of 18 rounds averaged a shuffled order and its reverse. None of
the eight integrated comparisons cleared the repeat noise and direction
criteria. The comparison includes the rest of the experimental port.
There is no isolated speed claim for the end check.

[observed] The first edit backup cost 96 extra Rust allocations on 96
short replacements. The stack backup removed all 96. Styled replacement
still raised peak Rust bytes from 581,057 to 597,441 over previous K
while old and new pieces coexisted. The matching Rust control peaked
at 605,641 bytes. The meter excludes Apple framework allocations.
Large removals and heavily fragmented styles need separate measurements.

[observed] [Astra](reviews/0038-fontcut.astra.md),
[Fable](reviews/0038-fontcut.fable.md) and
[Neon](reviews/0038-fontcut.neon.md) reviewed the first patch
independently. All found the short singleton issue. The adapter now
fetches bounds for a short single answer so the internal status can
distinguish a short reply from a split. [Boundary tests](../examples/line_break/fallback_tests.rs.in)
exercise malformed entries at indices 1, 16 and 17 and a vector of
5,000 replies. Lookahead uses total byte-to-cell lookups in `Flow`.
The late failures, script probes, stack backup and equivalent Rust
control above followed review. See `Laser-CoreText.vlNTwR` for the
input, earlier measurements, counterexamples, raw timings and replay.

[inferred] Keep the recovery and typed example experimental. Keep
shipping Rust in place. Test combined changes to exclusions, balance
and markers and measure fragmented edits before relying on rollback
more broadly. For the next performance pass, time whole-run requests
in their caller before changing their implementation. A path the
workload never takes merits no instruction tuning.

## Paired glyph searches

[observed] The [Core Text counts](#rejecting-a-split-grapheme)
suggested skipping two searches whenever a line requested an entire
run. The public `CachedRun` exposes mutable glyphs. Its advertised
bounds alone cannot justify returning every row. Even a previously
sorted cache can change. Instead the [K implementation](../examples/line_break/cache.lsrk.in)
asks the existing reuse policy and, on reuse, locates both ends in
one native call. This removes an empty key argument and one crossing
per reuse. The caller still owns the rows and the [adapter](../examples/line_break/cache.patch)
receives only numbers and flags. No suspension occurs during the loan.

[observed] The lower and upper probes advance independent bases.
They share the same sequence of widths because each round discards
half the width regardless of the answer. Left-to-right probes count
keys below each byte bound. Right-to-left probes count keys at or
above it and swap the two ranks. Only reuse consumes the interval.
Only reshaping consumes the extension and join flags. We withdrew a
separate fast path for one and two glyphs. It added code without a
clear improvement over the paired loop on the primary replays.

### What the comparisons establish

[observed] On an M5 Ultra, 271 paragraphs at width 320 produced
12,243 decisions. There were 11,691 reuses, including 10,856 whole
runs, and 552 requests to shape. Of the whole runs, 7,162 contained
at most two glyphs. We also replayed mixed scripts, combining marks
and ASCII. All six builds agreed on the recorded inputs and 16,023
outcomes, including the selected and extended ranges and edge flags.
The replay retains a copy of each run, sharing consecutive equal runs.
It omits font work and measures repeated selection with the result
consumed. The integrated test lays out the text from scratch after a
warm-up and uses no capture hooks.

[observed] Below are median times for one pass. Each of 18 rounds
averaged a shuffled order and its reverse. Compare the medians of
paired changes separately. Sampling a subset changes locality and
order, so the subset times need not add up.

| Implementation | Whole runs, µs | All decisions, µs | Full layout, ms |
| --- | ---: | ---: | ---: |
| K before | 137.56 | 174.59 | 43.87 |
| K with one call and separate searches | 118.47 | 167.09 | — |
| K with one call and paired searches | 110.60 | 151.11 | 43.83 |
| K with checks forced | 116.72 | 153.42 | 44.29 |
| Shipping Rust | 90.12 | 104.64 | 43.23 |
| Rust with paired searches and recovery | 89.51 | 113.75 | 44.85 |

[observed] Against previous K, the whole-run replay took 11.62%
less time (ranks 5 and 14 at −16.33% and −6.54%, repeat band 4.22%).
For all decisions the change was −11.25% (−15.74% to −6.30%, band
8.86%), still unresolved by our rule. Against one call with separate
searches the changes were −5.85% and −4.91%, also unresolved. The
whole-run and all-decision replays took 34.57% and 47.68% more time
than shipping Rust. Paired Rust versus shipping Rust changed by
+1.15% and +3.00%, with both intervals spanning zero. The measurements
cannot assign the gain to pairing alone.

[observed] Full layout versus previous K changed by −0.40% (−5.12%
to +3.61%). Versus shipping Rust it changed by −3.64% (−8.48% to
+1.10%), and versus Rust with recovery by −6.13% (−8.70% to +3.80%).
The repeat band was 6.76%. None establishes parity. Styled edits
favored K over both Rust controls in this run. The
difference versus previous K remained open. The replay loops allocated
nothing on the Rust heap. The full capture job kept the same 48,783
allocations and peak 347,576 extra bytes as previous K. Shipping Rust
used 50,479 and 348,068. These counters exclude Apple allocations.
The combined K object grew by 164 bytes of text. The linked plan
contained no calls to the policy or probe helpers.

### Evidence and limits

[observed] The [Lean model](../examples/line_break/CacheSearch.lean)
equates paired and separate successful probes for arbitrary predicates.
A true prefix gives a rank, including at the largest u32 length.
This does not verify the K implementation, Rust's library algorithm,
ABI, or native instructions. Lean approved 943/943 portable safety
sites. The two builds elided or forced 647 checks. The
[tests](../examples/line_break/cache_tests.rs.in) include all ternary
arrays through length eight, both directions, mutated larger arrays,
inverted queries, maximum offsets and nonreuse. Compatibility on
unordered arrays is specific to the pinned Rust probes. Public `new`
sorts and deduplicates unordered auxiliary keys after construction.
It leaves glyph order alone. A forced wide dispatch tested the Rust
fallback without allocating billions of rows.

[observed] The uninstrumented release example, both debug library
suites, core-only builds and all four full Unicode suites passed.
All five integrated builds matched on 15 layout and three edit outputs.
The [policy](../examples/line_break/cache_policy/kernel.lsrk) passed
all 64 input combinations in native K, TypeScript calling K and K
calling TypeScript. The script examples exercise the policy alone.
The native layout library needs no Ibex.

### Panel and disposition

[observed] [Astra](reviews/0038-glyphpair.astra.md) and
[Fable](reviews/0038-glyphpair.fable.md) recommended revision and
experimental retention. [Neon](reviews/0038-glyphpair.neon.md)
recommended withdrawal given the Rust gap and the extra machinery.
All challenged a guard failure that could look like a valid empty
interval. The revised result distinguishes them. A debug build
asserts on an impossible guard failure and release falls back to
the original search. We injected that condition in a disposable
copy. All nine release cache tests passed, and debug reported the
expected assertion. As before, an ABI error panics. The native
wrapper checks length conversion, borrows the rows and returns a
value. After review we reran with the separate-search control,
compared full input digests and selection results, and expanded the
diagnostic and mutation tests. See `Laser-GlyphPlans.sIZJg4` for
the review packet, controls, raw timings and reproduction commands.

[inferred] **Keep the single-call implementation experimentally and
keep shipping Rust.** The simpler call removes a placeholder slice,
uses one immutable loan and gives a measurable improvement on whole
runs. The internal code still has explicit carry guards and several
flags that apply to only one alternative. A claim that pairing is
generally faster would go beyond this evidence. No new syntax or
compiler pass is justified here. The cost to investigate next is
where a line decides which segments to reuse across several runs.
Measure the caller and the number of decisions it can group before
changing the public cache API or doing more instruction tuning.

## Selecting whole runs

[observed] On 2026-12-14 we tried giving K the decision about how
many adjacent runs a plain line could reuse in one call. The
[previous version](#paired-glyph-searches) already uses K for each
individual decision. The new version stayed in the experiment packet
`Laser-LineChoice.ORuggq`. Exact3 remains on Rust and the active K
overlay retains the previous version.

[observed] At width 320, layout of 271 Core Text paragraphs entered
`check_simple_ltr` 1,386 times. Of the 10,634 segment requests on
this path, 9,593 covered an entire run and 8,095 of those had at most
four glyphs. Counting only requests on lines that eventually succeeded
would omit real work. The separate intrinsic width probe made 29,365
requests, outside the layout timings.

### What could be grouped

[observed] The host kept the style, text, bidi and spacing checks,
including the single-run path. On a line spanning several runs, it
copied bounds, level and up to four current cluster keys per run into
a stack array of sixteen records. K borrowed the array and returned
the length of its contiguous, positive-width prefix at the requested
level with every key inside its own run and the run inside the line.
Missing keys were padded with the inclusive start. The host kept the
existing check for partial cuts, longer runs, unrepresentable bounds
and refused rows. The grouped version made 1,209 prefix calls covering
7,325 accepted runs and 3,309 ordinary calls, or 4,518 calls in all.

[inferred] Neither join predicate can hold at the endpoints of a whole
run. Both cuts are safe there and the plain path requests no hyphen.
The same immutable borrow covers projection and use. Reading every live
key matters because public glyphs can change between calls. The first
and last keys alone cannot establish enclosure.

[observed] In the packet, `CacheSearch.enclosed` proves that the two
modeled searches return the full interval in either direction when
all keys are enclosed, even with duplicates or unordered keys. Lean
accepted 944 of 944 portable safety sites in the assembled module.
The usual build omitted 648 checks and the forced build emitted all
648. Neither result verifies the projection, padding, prefix count,
host integration or machine code. The trial trusts the returned count.
The directed tests supply the edge flags themselves. Public layout
tests also exercise the real caller.

[observed] Both K modes passed 298 release and 299 debug unit tests,
the integration tests, all four full Unicode suites and the core-only
build. The five primary versions agreed on 17 public layout results,
three edits and four replays of selection decisions, including refusals
and slice lists. The four diagnostic variants also matched these 24
digests. The recorded example passed with Core Text and the Lean models.

### What the caller paid

[observed] Apple M5 Ultra, macOS 27.2.1, Rust 1.100.1, Exact3
`c412b1a326ed878e4042d514b50f6d5022315b6f`. The first two rows replay
the selection requests on prepared paragraphs, including the adapter
and disposal of the results. The last row times preparation and layout
together. The alternating Latin and Han paragraph stresses the shortcut.
The Rust control uses paired searches, recoverable edits and the same
short-run rule directly on Rust storage. It pays no projection cost.

| Median per pass | Previous K | Grouped K | Shipping Rust | Rust with shortcut |
| --- | ---: | ---: | ---: | ---: |
| Captured selection | 260.19 µs | 237.66 µs | 225.08 µs | 190.62 µs |
| Alternating selection | 40.40 µs | 27.47 µs | 31.91 µs | 20.58 µs |
| Captured preparation and layout | 38.68 ms | 38.81 ms | 40.48 ms | 40.23 ms |

[observed] We shuffled the versions and reversed each order across
18 paired rounds. Brackets give ranks 5 and 14 of the paired changes.
We require both ranks beyond the larger of 3% and the duplicate K
band and a consistent direction in each third. On captured selection
the change against previous K was −10.80% [−12.03, −4.03], unresolved
with a 7.90% band. The gap to the Rust control was +25.04% [+20.31,
+41.29]. Alternating selection beat shipping Rust by 14.10% but took
31.49% longer than the Rust control. On ASCII the shortcut never ran.
K still took 56.00% longer than shipping Rust in that replay.

[observed] Captured preparation and layout remained unresolved against
previous K (+0.24% [−1.55, +1.96]), shipping Rust (−3.37% [−5.95, −1.24])
and the Rust control (−3.83% [−5.62, +2.84]). In the selection batch
of 14 passes each version made 33,880 Rust allocator requests with 768
incremental peak bytes and zero net bytes. For one full pass the K
versions made 48,783 requests and peaked at 347,576 additional bytes.
The Rust versions made 50,479 requests and peaked at 348,068 additional
bytes. These counts exclude Apple internals and stack. The linked
Arm64 adapter reserved 496 bytes and cleared all 448 bytes of candidate
storage. K object text grew by 168 bytes.

### Review and decision

[observed] [Astra](reviews/0038-wholechoice.astra.md),
[Fable](reviews/0038-wholechoice.fable.md) and
[Neon](reviews/0038-wholechoice.neon.md) independently favored archiving
the projected version. They raised the unchecked count, the cost of
maintaining four copied fields and the difference between proof of the
search model and proof of its caller. If revived, an error or count
beyond the supplied length should reject the whole answer. Clamping
an oversized count would still approve unverified rows.

[observed] In a second, exploratory replay with four times as many
iterations per batch, grouped K took 220.07 µs on captured selection
and previous K took 244.45 µs (−10.15% [−14.01, −8.92]). Reducing the
window to four took 227.40 µs. Checking enclosure in K on the existing
per-run glyph loan took 234.53 µs. In the same overlay Rust scanning
the same projected records took 217.91 µs, unresolved against K.
Applying the rule in Rust directly to the original runs took 193.51 µs.
This also changes grouping and dispatch, so the comparison cannot
isolate the cost of clearing the array.

[inferred] **Withdraw the window.** K expresses the prefix loop clearly.
The Rust arity cases, repeated key checks and padding convention make the
whole change harder to author and audit. The caller shows no clear gain.
No new syntax, ABI or compiler pass follows from this trial. Revisit the
representation when the owner can lend the relevant fields directly and
preserve freshness across edits. Profile the integrated caller before
doing further work on this loop. The [optimization study](0034.013-specification-driven-optimization.research.md#what-a-faster-loop-would-miss)
records what the tooling should make visible.

## Intrinsic run widths

[observed] On 2026-12-14 we moved the cached glyph calculation for
Exact3's minimum and maximum content widths into K. The previous
[experiment](#selecting-whole-runs) copied short runs into an array.
This time the [K function](../examples/line_break/intrinsic.lsrk.in)
reads two existing arrays directly. Both the 20-byte glyph and 8-byte
text cell already have generated layouts. One synchronous call borrows
the run and the visible cells. It returns the new pen position or asks
the caller to paint the segment. No scratch or retained loan is needed.

[observed] The [integration patch](../examples/line_break/intrinsic.patch)
shares the cut-safety calculation with painting. K uses the same
[reuse and interval decision](#paired-glyph-searches). The Rust host
still filters breaks, trims, handles atomic inlines and tabs, builds
the joining flags, invokes the shaper or paint path when needed and
rounds the final width. K does not own the whole width API.

[observed] For LTR, K consumes glyphs from the front. For RTL it reads
from the back, including the order of glyphs tied at one cluster. This
differs from [ordinary painted glyph groups](#cached-glyphs). In one
[test](../examples/line_break/intrinsic_tests.rs.in), adding the advances
2⁶⁰, −2⁶⁰ and 1 in stored order produces 1. Reversing them produces 0.
K sums each cell first, then adds letter spacing and any extra spacing
for a plain space, then adds that subtotal to the pen. Unconsumed ink
before the fit boundary requires painting. A hanging run with no
visible cells can still need reshaping at a cut.

### Evidence for the width calculation

[observed] The [adapter](../examples/line_break/intrinsic.rs.in)
distinguishes measured, paint and unsupported results. After review
we added an explicit size check on both arrays before the ABI call.
Oversized arrays and an invalid native result use the previous
native-width calculation. Unexpected ABI errors surface at the call.
Tests compare unrounded outcomes with a Rust iterator on the selected
rows. That reference shares the cache decision. A separate test uses
Rust partition points, generated glyphs and text cells, both directions,
partial intervals, unordered keys, non-text spacing exclusions and
extreme spacings. It measured 14,635 cases and requested paint in
1,749. Compatibility for unordered input depends on the pinned Rust
probe schedule.

[observed] In each of the ordinary and forced-check builds, 301 release
and 302 debug library tests passed along with integrations, the four
full Unicode suites and a core-only build. The fresh example also passed
the Core Text and model checks. Across 19 public layout comparisons,
six segment traces and six pairs of width workloads, results agreed
for both builds, the prior K overlay and both Rust controls. The
segment traces include refusals and unrounded f64 bits. Of 17,766
segment attempts on the 271 captured paragraphs, 3,769 returned to
paint. Those attempts contain multiple individual run checks.

[observed] A separate build required every K run result to be valid,
disallowed wide fallback and compared it to the Rust calculation.
All 37,969 observations per mode agreed. Of the 29,365 captured
observations, 5,645 were RTL. Every observed cell slice was nonempty.
All 925 observations with nonzero spacing came from the additional
LTR case. Synthetic tests cover RTL spacing and fully hanging runs.
In a disposable copy we lowered the row limit to four and poisoned
the remaining replies. The 15,720 size refusals and 22,249 invalid
results recovered the shipping width outputs. This exercises the
recovery branches without constructing a multi-billion-row allocation.

[observed] The first version checked record fields before initializing
the two cursor variables. Lean approved the safety sites, while the
fast checker still reported two unproved invariant entries. Checking
the cursors themselves and carrying the bounds through both loops
removed those diagnostics and made two explicit index guards unnecessary.
Lean approved 951 of 951 portable safety sites in the assembled module.
The ordinary build omitted 654 runtime checks and the forced build
retained them. Both report `assembly_verified: false`.

[observed] The [independent Lean model](../examples/line_break/Intrinsic.lean)
proves that the cursor visits the selected indices in forward or reverse
order. It also proves that consuming successive matches gives the same
per-cell fold and remaining suffix as taking and dropping the matching
prefix. The proof permits arbitrary addition and spacing operations.
It assumes the selected interval. It does not verify the choice of
that interval, packed cells, actual floating-point instructions, the
fit test, the Rust adapter or correspondence to native code.

### Width performance

[observed] The final run used an M5 Ultra on macOS 27.2.1, Rust
1.100.1 and the pinned Exact3 revision
`c412b1a326ed878e4042d514b50f6d5022315b6f`. The Rust control uses
paired searches, a left and right cursor on native slices and the
earlier edit recovery change. Shipping Rust uses separate loops for
each direction. The overlays also have other differences, so compare
with previous K to estimate the effect of this port.

| Median for 271 captured paragraphs | Previous K | New K | Shipping Rust | Rust control |
| --- | ---: | ---: | ---: | ---: |
| Segment attempts without painting | 1.635 ms | 1.623 ms | 1.397 ms | 1.521 ms |
| Both public widths on prepared text | 4.783 ms | 4.761 ms | 4.463 ms | 4.597 ms |
| Prepare, both widths and layout | 43.843 ms | 44.626 ms | 44.961 ms | 45.275 ms |

[observed] The first row includes break filtering and the fast path
for both widths. The public methods include any necessary painting.
The last row uses a 320-pixel offer. We shuffled and reversed the
orders in 18 paired rounds. Report the median of paired relative
changes separately from the column medians. Brackets give ranks
5 and 14. Require both ranks beyond the larger of 3% and the
duplicate K band, with a consistent sign in every third.

[observed] Against shipping Rust, K took 15.14% longer [12.48, 19.90]
for segment attempts and 7.61% longer [5.42, 10.05] for public widths.
Against the Rust control those changes were +8.43% [4.39, 11.30]
and +4.41% [0.46, 6.16], the latter unresolved. The full pass was
unresolved against both Rust versions and previous K. Against shipping
Rust it changed by −1.72% [−4.40, +1.08], with a 5.47% duplicate
band. Neither the previous K nor forced-check comparison established
a direction on any of these three primary workloads. On the extra
spacing workload K took 31.41% longer than shipping Rust for public
widths. No parity claim follows.

[observed] Segment attempts made zero measured Rust allocator requests.
For both public widths, previous and new K used 24,375 requests and
9,548 incremental peak bytes. Both Rust versions used 31,290 requests
and 9,796 bytes. The full passes respectively used 73,163 requests
and 347,576 bytes versus 81,774 and 348,068. These exclude Apple
internals and stack. The allocation differences predate this change.
K object text grew by 836 bytes. The release build reported 1.22 s
for the complete native line module with Lean, excluding Rust
compilation and final linkage. This single observation cannot establish
relative authoring or compilation speed.

### Review and disposition

[observed] [Astra](reviews/0038-intrinsicwidth.astra.md),
[Fable](reviews/0038-intrinsicwidth.fable.md) and
[Neon](reviews/0038-intrinsicwidth.neon.md) reviewed the initial
adapter and timings independently. All favored retaining the experiment
and shipping Rust. They highlighted a ten-argument interface, manual
cell decoding, repeated invariants and the two status booleans.
Named K arguments and a single loop make both directions easy to
compare. The host still has to order three byte limits and two spacing
values correctly. We made the three outcomes explicit in the adapter,
added host tests for hanging runs and painting, tested the maximum
cluster with a wider fit boundary and reran the checks and primary
measurements.

[observed] The primary implementation calls the same `cache_plan` as
painting. In a diagnostic we called the policy and glyph search
directly and skipped the search for empty cells. On linked Arm64 the
extra call disappeared and the K frame fell from 112 to 16 bytes.
Object text grew another 40 bytes. No comparison against the primary
form cleared the duplicate band and directional rule across the twelve
segment and public width cases. This comparison used the earlier
adapter. The alternative also passed the 31 comparisons and the
expanded test suites.

[inferred] **Keep the shared cache decision experimentally.** Neon
favored the smaller frame. Astra and Fable preferred the shared path,
which keeps one decision for painting and width measurement. The
instruction difference is worth recording. It does not establish
a systematic compiler problem. No new language mechanism is justified
by this case. The next integrated question is how much work is redone
when a segment returns to paint. Preserve the shaper requests and
rounding before attempting to avoid any of it.

[observed] The reproduction packet `Laser-TextWidths.xu1jwy` includes
the reviewed adapter, final source, control patches, raw paired rounds,
disassembly, proof trials and separate forced-recovery experiment.

## Width-only painting

[inferred] **Keep the narrower request in the experiment. Keep shipping
Rust.** A width query can ask for less work when K says a segment needs
painting. This changes the Rust consumer of K, with no new K ownership
or compiler optimization. It tests [which control an author needs](0034.013-specification-driven-optimization.research.md#choose-the-result-before-the-instructions).

### What the caller uses

[observed] For both intrinsic widths of 271 Core Text paragraphs at
320 px, [run measurement](#intrinsic-run-widths) sent 3,769 segments
to general painting. The host filled glyph vectors in 9,817 slots and
produced 10,294 placed glyphs. The caller used only the byte range, a
rounded width and the unrounded advance after subtracting fit excess.

[observed] The [host patch](../examples/line_break/width_paint.patch)
keeps the initial simple-line attempt, shaping, metrics, spacing,
alignment and placement. On the general path the host sums advances
in the same order, skips copying the glyphs into each slot and stops
before visual ordering and emission. Glyph presence affects source ends,
which only emission reads. K still computes placement and final geometry.
The private `Measured` result lets the caller adjust minimum width using
the original endpoints. The slots are still allocated.

[observed] Only eligible cache misses enter this synchronous path.
Tabs, edge contributions, spaced hyphens, places, paint positions and
inline boxes keep full painting, as do preparations with a release
queue. Scheduled work always requests a complete line. The shaper sees
the same calls, including requests for its capabilities.

### Comparison and limits

[observed] On an M5 Ultra with Exact3 `c412b1a3`, five builds agreed on
19 public output dumps, six sets of widths and four replays of individual
misses including contribution bits. Separate diagnostics compared the
ordered Core Text requests and the bytes, typed widths, raw f64 bits
and shaping errors at each fallback. All six traces matched byte for
byte. The 14,793 shape calls on captures include preparation. The 4,123
run-source decisions during fallback include cache hits.

[observed] The [tests](../examples/line_break/width_paint_tests.rs.in)
exercise invalid replies, release queues and negative spacing. The
additional 1,062 segments include 216 soft hyphens and 846 space endings,
with both directions, vertical alignment, justification and advances
near rounding boundaries. None of the captured misses changed width at
placement. A targeted justification case did. Restoring the earlier
advance broke that test. Ignoring the queue guard left 17 release steps
where full painting left zero. Restoring both behaviors passed.

[observed] Ordinary and forced builds passed 304 release and 305 debug
library tests each, integration tests, four full Unicode suites and
the `no_std` build. The standalone example including Core Text and the
Lean models passed. Lean approved 951 of 951 portable K safety sites in
both builds. The ordinary K line object was identical to the previous
one, with 89,636 bytes of text. These checks leave the Rust projection,
shaper, generated instructions and cross-language equivalence unproved.

[observed] Median milliseconds per pass for the captured paragraphs
follow. The first row replays the same misses on prepared text, excluding
their enumeration. The second measures both public width queries. The
third includes preparation, both queries and layout.

| Work | Earlier K integration | Revised K integration | Shipping Rust | Rust with shortcut |
| --- | ---: | ---: | ---: | ---: |
| Misses | 2.847 | 2.171 | 2.771 | 2.010 |
| Public widths | 4.564 | 3.801 | 4.163 | 3.478 |
| Full paragraphs | 40.238 | 39.450 | 40.942 | 40.221 |

[observed] We shuffled jobs and builds over 18 rounds and reversed
the order within each pair. Compare round means. Require ranks 5 and
14 of the paired changes to clear both 3% and the duplicate process
band in the same direction, with all three successive six-round medians
agreeing. For public widths the band was 4.51%. K took 17.19% less time
than earlier K (ranks −18.98% and −12.94%), 8.31% less than shipping Rust
(−11.37%, −5.65%) and 9.23% more than the Rust control (+8.01%, +11.18%).
These are paired changes. The table reports medians separately.
The control shares the shortcut, paired searches, two-cursor fold
and edit recovery. Other engine differences remain. Full capture
comparisons were unresolved against all three.

[observed] Calls to the Rust allocator for both widths fell from 24,375
to 10,781. Shipping Rust made 31,290 and the control made 17,696.
Peak additional live bytes were 9,548, 5,332, 9,796 and 5,580 respectively,
with zero net growth. The full K pass saved the same 13,594 calls,
with the same peak of 347,576 bytes and net 23,551 bytes. The meter
excludes stack and Apple internals. On ASCII the width peak still
exceeded 1.4 MB. Full ASCII improved against earlier K and shipping
Rust. The short label was 5.32% slower than the control.

### Review and disposition

[observed] [Astra](reviews/0038-widthpaint.astra.md),
[Fable](reviews/0038-widthpaint.fable.md) and
[Neon](reviews/0038-widthpaint.neon.md) independently reviewed the first
experiment. All three objected to returning a partial `Line`. We separated
the result types, kept the normal job on complete lines, added the
boundary cases and repeated the comparisons. The numbers above use the
revision. The initial review and raw runs are in `Laser-WidthPaint.SOLp9f`.

[inferred] The panel favored investigating the cache hits before changing
K. The RTL and spaced width cases never entered this shortcut and still
took 7.33% and 17.92% longer than the Rust control. Measure crossing and
loop costs separately on those cases. Compact advance storage could
reduce the remaining peak on misses. A distinct return type was enough
to express the intended control here. No new syntax or general compiler
pass is justified. The ordinary K build reported 1.09 s including Lean
for the line module. We have no matched authoring or build-time result
from this trial.

## Paired cut checks

[observed] Exact3 asks whether the ends of a segment are safe to
cut before it can reuse shaped text. The previous adapter made
22,538 K key calls for 29,365 intrinsic segments on 271 captures.
Pairing 7,587 searches and skipping 2,549 calls for all-unsafe masks
leaves 4,815 single and 7,587 paired calls. This excludes subsequent
painting. No paired search runs on the RTL control.

[observed] The first implementation used the existing pair of
exclusive bounds, widening the two keys before adding one. The two
widenings required two redundant guards for 959/959 safety sites.
Even with fewer calls, direct captured and spaced checks trailed
matched Rust by 43% and 72%. ASCII trailed it by 31%. Whole-run
RTL was 167% slower than previous K with no actual key calls.

[observed] The revision kept the public signature. It compares
`u32` keys directly, checks the candidates in place and returns both
bits. The Rust adapter inlines the whole-run path and falls back
to independent queries on a rejected call. It tests full-width
endpoints before using the same truncation as `safe_at`. This preserves the
pinned implementation’s behavior on mutated rows, including aliasing
of byte positions wider than 32 bits.

[observed] Rust lends live immutable rows and words only for the
call. The wrapper checks both lengths and returns a value. K stores
no borrowed reference. A missing mask word means unsafe. AllSafe
still requires equality. The two searches move independently because
a publicly edited array may be unordered. `[4,5,4]` can select
row zero for key four. The tests compare both bits on every array
of length zero through five over three keys with every safety mask
and 25 ordered query pairs. Other cases exercise single lookups,
side tables, flags, max keys, empty masks and 64-bit word edges.
Lean checks that the direct candidates agree with two independent
modeled probes for arbitrary key and mask functions. The proof
uses the fact that a nonzero base passed its comparison. This is
neither a native-code proof nor a stable Rust duplicate guarantee.

### What improved and where

[observed] On Apple M5 Ultra with Rust 1.100.1 and Clang 22,
the revised line object used 90,024 bytes of text, against 90,148
guarded and 89,636 before pairing. Linked Arm64 disassembly shows
97 instructions in `_laser_cache_cuts` versus 128 guarded, with
no calls in either body. These are static instruction counts.
The regular build with Lean reported 1.29 s on a cache miss. We
did not measure a matched Rust compile or authoring time.

[observed] The final version retained `no_alloc` and `no_trap`.
Lean approved 957/957 safety sites in the combined portable module.
The verifier reported 164/174 functions verified. The normal build
inserted zero checks, the forced build 658. Both still execute
authored branches. In particular the source bounds the loop at 33
steps, checks both additions and both indices, and carries an
invalid result for fallback. `CacheSearch.sameCuts` reports only
`propext` and `Quot.sound`. The [model](../examples/line_break/CacheSearch.lean)
does not link those facts to generated instructions.

[observed] In each mode 306 release and 307 debug library tests
passed, as did integration, four full Unicode suites and the
no_std build. The standalone example also passed Core Text and
the Lean replays. The direct bit tests include 233,275 short
array, mask and query combinations. In disposable copies the
adapter kept the right answers when a result was invalid or the
call reported an error. Swapping the two valid bits failed the test.
All nine main builds agreed on 29 digests, ten raw result streams
and six shaper transcripts. The two additional adapter controls
matched the 29 digests.

[observed] The table gives paired percentage changes for the
direct K revision. Negative favors K. Each cell includes the
fifth and fourteenth ranked differences of 18 shuffled rounds
with reversed repeats. Bold indicates both ranks outside the larger
of 3% and the duplicate process band, with the same direction in
all three blocks of six. Every other comparison remains open.
Timings in microseconds are per pass. The shortest timed cut batch
in this run took 1.35 ms before dividing by its repetition count.

| Workload | K µs | Previous K | Shipping Rust | Matched Rust |
| --- | ---: | ---: | ---: | ---: |
| Captured cuts | 164.95 | **−27.64 (−29.62 to −26.04)** | **+33.24 (+30.40 to +38.73)** | **+33.22 (+28.92 to +35.64)** |
| Spaced cuts | 6.74 | **−39.65 (−40.10 to −38.68)** | **+25.87 (+24.55 to +27.97)** | **+39.44 (+38.62 to +43.19)** |
| Captured widths | 3706.18 | **−6.13 (−8.62 to −4.49)** | **−14.67 (−16.90 to −11.87)** | +4.33 (+3.23 to +7.01) |
| Spaced widths | 45.36 | **−9.76 (−10.49 to −7.21)** | **+19.37 (+18.06 to +21.73)** | **+8.38 (+5.73 to +10.12)** |
| Integrated captures | 40611.73 | −0.44 (−3.22 to +2.45) | −4.46 (−5.34 to −2.62) | −2.27 (−4.73 to −1.16) |
| Integrated spaced | 820.65 | −0.60 (−2.70 to +1.96) | +2.64 (+0.60 to +5.27) | −0.27 (−1.03 to +2.27) |

[observed] Captures used 271 paragraphs at 320 px. Direct replays
exclude preparation. They bind each request to a unique run and
check both answers. Public queries ask for minimum and maximum
widths. The integrated workload prepares, asks for both widths
and lays out. For spaced text the public and cut cases use letter
spacing −3, word spacing +17 and indent +19 in 1/64 px. Integrated
spaced uses default styling. The earlier K port is the one before
paired cuts. Matched Rust includes the previous width and recovery
work and paired comparisons.

[observed] Cut batches allocated nothing on the Rust allocator.
Against shipping, public captured widths took 10,781 vs 31,290
calls and 5,332 vs 9,796 peak bytes above entry. Integrated captures
took 59,569 vs 81,774 calls and 347,576 vs 348,068 peak bytes.
Spaced widths had no allocations. Integrated spaced batches took
2,158 calls each and 357,342 vs 357,334 peak bytes. All six primary
batches matched prior K allocation counts, peaks and retained
bytes. Stack and platform internals are excluded.

### What crossed the boundary

[observed] Against a separate Rust object using the same K binding,
K took longer on spaced checks by +14.37% (+13.67 to +16.74).
Captured checks were open at +5.38% (+2.93 to +9.12). It uses the
same wrapper, slice pointers and lengths, three output bits and
status. Empty Rust slices also supply non-null aligned pointers.
Only this paired operation changes. Code placement and loop
differences preclude isolating an exact cost per crossing.

[observed] Keeping the revised adapter, direct pairs improved on
two separate K queries by 27.25% (25.44 to 29.21) on captures and
39.94% (38.63 to 41.42) on spaced text. Against the guarded loop
with this adapter, spaced improved 9.99% (8.26 to 11.61), captures
stayed open. RTL in this control stayed open against separate
queries and guarded pairs. In the main run its 1.15 µs per pass
was 55.61% slower than the earlier adapter's 0.73 µs even without
a paired call. Public RTL widths were open against previous K and
12.98% slower than shipping. ASCII cuts improved 45.76% against
previous K. The 14.03% duplicate band leaves both Rust comparisons
open.

### Review and disposition

[observed] Independent reviews by [Astra](reviews/0038-cutpairs.astra.md),
[Fable](reviews/0038-cutpairs.fable.md) and [Neon](reviews/0038-cutpairs.neon.md)
challenged the widening, the search order, adapter fallback and
the omitted RTL regression. The revision uses a direct comparison,
pins the duplicate tests and covers both fallback routes. A second
round by [Astra](reviews/0038-cutpairs-revised.astra.md),
[Fable](reviews/0038-cutpairs-revised.fable.md) and
[Neon](reviews/0038-cutpairs-revised.neon.md) supported keeping the
experiment and withdrawing [0038.008](0038.008-widened-bounds.rfc.md#recommendation-after-review)
for this use. The separate-query and guarded-loop controls with
the same adapter followed that review. Inputs, raw timings, code,
disassembly and logs are in `Laser-CutPairs.Es3NC7`.

[inferred] Keep shipping Rust. The extra K loop reduced a local
cost without establishing integrated parity. The [author control
study](0034.013-specification-driven-optimization.research.md#keep-the-contract-while-changing-the-search)
records why direct comparison was worth trying. The explicit
guards, duplicated halving schedule and fallback are still work
for the author. No syntax or verifier change is warranted by this
port. For the next section, measure how much contiguous work can
share one loan before a mutation or shaper callback. Do not carry
cached answers across either boundary.

## Walking a borrowed run

[observed] The [paired cut port](#paired-cut-checks) searched for
safe cuts and then searched again for the glyphs between them.
A strictly increasing sequence lets [K](../examples/line_break/intrinsic.lsrk.in)
use each position twice. The row at the first key greater than or
equal to the cut answers the exact safety question and also bounds
the glyph slice. The left and right positions feed the same sum
as ordinary intrinsic measurement. An absent key cannot be an
interior safe cut even with an all-safe mask.

[observed] The [adapter](../examples/line_break/intrinsic.rs.in)
checks current order with `cache_order`, keeping a shared reference
to that exact run and a row hint. The old stop is usable if it is
in range and its predecessor is strictly below the new left key.
Otherwise K restarts from zero. The [host loop](../examples/line_break/walk.patch)
drops the cursor on fallback, before painting or at query end.
It rechecks order on a different run. The public cache can change
between queries. No hint or validated order persists on it.

[observed] This applies to ordinary direct LTR rows with an
interior cut, a nonempty contained `u32` byte range, both safety
capabilities, usable mask and no join or hyphen flags. Whole
runs, separate tables, duplicates, unordered or wider inputs and
other exclusions keep the earlier path. Both joining modes have
the same cut policy when those flags are clear. A rejected ABI
call retries the prior query. A valid refusal asks the host to
paint. The host still selects breaks and styles, drives callbacks
and rounds the final answer.

[inferred] Cap the upfront order scan at 512 rows for this trial
to bound the cost of a single request before a fallback. This
is an experimental choice. In particular, a large single run can
have many isolated short requests.

### What the loan saved

[observed] Separate instrumented runs counted the actual calls to
measure one run inside public minimum and maximum queries. “Resumed”
counts nonzero hints handed to K. It does not establish that every
hint advanced the search. “Refused” counts only walks asking to paint.

| Workload | Run calls | Old path | Order checks | Rows checked | Walks | Resumed | Refused |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| ascii | 1,281 | 1,281 | 0 | 0 | 0 | 0 | 0 |
| captures | 29,365 | 17,747 | 3,984 | 160,929 | 11,618 | 7,634 | 1,812 |
| marks | 2,435 | 2,319 | 116 | 348 | 116 | 0 | 0 |
| mixed | 2,734 | 2,230 | 216 | 1,369 | 504 | 288 | 0 |
| rtl | 1,229 | 1,229 | 0 | 0 | 0 | 0 | 0 |
| spaced | 925 | 198 | 134 | 2,315 | 727 | 593 | 0 |

[observed] On Apple M5 Ultra, Clang 22 and Rust 1.100.1, all seven
main builds agreed on 31 digests, twelve raw result streams and six
Core Text transcripts. Captures cover 271 paragraphs. The 17,766
captured segment trials matched on the exact unrounded bits of
13,997 successful measurements and on 3,769 refusals. Each primary
used the same break enumeration for all arms. The segment replay
clears on misses and excludes actual painting. Public widths include
it. Integrated trials include preparation, both widths and layout
at 320 px. Spaced segment and public queries used letter spacing
−3, word spacing +17 and indent +19 in 1/64 px. The main integrated
trial used default style. A separate replay used those same offsets
through layout.

[observed] The table gives median per-pass time and paired changes
in percent. Negative favors K. Previous K used separate decisions
and bounds. Matched Rust uses the same bounded walk and the earlier
Rust optimizations. For each of 18 rounds average each implementation's
two times in shuffled then reversed order. Take the median of the
18 percentage changes, with ranks five and fourteen in parentheses.
Bold requires both ranks beyond the larger of 3% and the duplicate
process band with the same direction in each third. Other results
leave parity open. The final row is the separate styled replay.

| Workload | K µs | Previous K | Shipping Rust | Matched Rust |
| --- | ---: | ---: | ---: | ---: |
| Captured segments | 1537.68 | +0.92 (−2.64 to +4.40) | **+8.99 (+7.29 to +12.13)** | +6.32 (+4.33 to +11.41) |
| Spaced segments | 33.87 | **−24.75 (−25.36 to −24.05)** | **−8.25 (−9.13 to −7.34)** | **+9.80 (+6.74 to +13.48)** |
| Captured widths | 3745.84 | −2.02 (−3.19 to +1.35) | **−12.86 (−13.98 to −10.07)** | +5.17 (+2.36 to +7.43) |
| Spaced widths | 34.56 | **−25.59 (−26.46 to −23.96)** | **−9.82 (−12.42 to −8.13)** | +4.11 (+1.77 to +6.32) |
| Integrated captures | 40509.3 | −0.69 (−1.29 to +0.45) | **−5.01 (−6.99 to −4.41)** | −3.27 (−6.40 to −2.30) |
| Integrated spaced, default | 800.97 | −2.84 (−5.55 to −1.30) | −0.48 (−2.77 to +1.39) | +0.58 (−2.30 to +2.35) |
| Integrated spaced, styled | 918.81 | −1.52 (−5.53 to +0.70) | −2.57 (−9.66 to +5.25) | −2.80 (−6.00 to +4.49) |

[observed] No primary segment replay allocated through the Rust
allocator. Public captured widths used 10,781 calls vs 17,696 in
matched Rust and 31,290 in shipping. Peaks above entry were 5,332,
5,580 and 9,796 bytes respectively. The corresponding integrated
figures were 59,569, 68,180 and 81,774 calls and 347,576, 348,068
and 348,068 bytes. Public spaced widths allocated nothing. Styled
layout batches used 12,153 calls and 382,702 peak bytes against
12,681 and 383,306 for both Rust baselines. Retained bytes agreed.
Previous K already had those allocation savings. Stack and
platform internals are excluded.

[observed] In the separate styled trial, reusing order validation
saved 13.32% (11.26 to 15.03) over repeating it on each eligible
spaced width call with the same hint logic. Zeroing just the hint
left the difference unresolved. Both captured controls stayed
open. The ASCII and RTL cases never used the walk. Their segment
trials lagged shipping by 21.92% and 17.54%. Mixed text and marks
lagged matched Rust by 7.67% and 10.72%. These are still important
costs of the larger port. Neither a lower scan limit of 64 nor
[forcing inlining at two wrappers](0034.013-specification-driven-optimization.research.md#two-wrappers-in-the-linked-caller)
showed a clear benefit for either primary public width query.

### What is proved and what to keep

[observed] The [tests](../examples/line_break/intrinsic_tests.rs.in)
cover 49,920 combinations of hints, ranges and endpoint or mask
choices. Additional nonempty cases check 7,524 successful spaced
sums and 5,514 returns to paint for incomplete inputs. Both joining
modes cover unsafe left and right cuts followed by reentry. In
each build mode 309 release and 310 debug library tests passed,
along with integration, four full Unicode suites and no_std.
The standalone example passed Core Text and Lean replay. Its K
line object imported only `memset`. The linked suite contained
the new K walk and no named Ibex symbols or library dependency.

[observed] The first verification left one of 969 sites open.
The diagnostic named a forward call. Moving `intrinsic_sum` before
its callers gave 969/969 portable safety approvals, 168/178
functions verified, no inserted checks in the ordinary build and
663 in forced mode. The line object's text grew from 90,024 to
90,644 bytes. The ordinary build reported 986 ms including Lean
on a cache miss. This is a single module observation. There was
no paired authoring or compilation trial.

[observed] In the [model](../examples/line_break/CacheSearch.lean),
`seekPair` establishes both lower bounds for arbitrary hints on
strictly rising rows. `bothUses` relates each position to the prior
independent bounds and mask searches. Both report `propext`,
`Classical.choice` and `Quot.sound`. The Rust caller must establish
the order premise and supply correct endpoint flags at the exported
ABI. The proofs do not connect `cache_order` to the model, prove
host behavior, or cover the floating-point sum and linked code.

[observed] [Astra](reviews/0038-runwalk.astra.md),
[Fable](reviews/0038-runwalk.fable.md) and
[Neon](reviews/0038-runwalk.neon.md) independently reviewed the
first comparison. The styled layout, separate reset controls, extra
sum and joining tests, and explicit ABI trust limits address their
main concerns. The original draft, raw measurements, revisions,
code, checks and disassembly are in `Laser-RunWalk.7G7SYz`.

[inferred] **Keep the experiment and retain shipping Rust.**
The strongest improvement over prior K is on styled widths.
Whole layout against matched Rust remains open. The earlier
forward-call diagnostic was sufficient. Thirteen positional ABI
arguments are awkward. Try an existing named record before
proposing syntax. No language change follows this slice.

[inferred] Next measure a group of consecutive segments under one
K call. Bring the order check inside that operation, preserve the
running pen across run boundaries and return control at the first
request for painting. Carrying a validated order across callbacks
might also work with immutable prepared data. This trial keeps the
shorter lifetime so it makes no such assumption.

## Grouped intrinsic widths

[inferred] **Withdraw the grouped adapter.** Keep the
[borrowed walk](#walking-a-borrowed-run) in the experiment and Rust in
production. Reducing the number of calls was a poor guide to elapsed
time here. The trial and reproduction scripts are in
`Laser-WidthGroups.CpT4zZ`. Its `initial` directory is the retained
implementation. Its `final` directory is the rejected candidate.

[observed] On 2026-12-14 the trial borrowed an immutable glyph run,
a cell array and a safety mask. For minimum widths, Rust queued up to
eight consecutive requests wholly covered by the same direct LTR run.
It passed indices, a named style record, the initial indent and an
exclusive output slice. K checked strict order and returned a completed
prefix plus a paint flag. A retry or paint left that output slot and
the suffix untouched. The original path kept multi-run accumulation,
including the pen across runs.

[observed] The Rust loop assigns `start = end` after every selected cut.
Selection reads the immutable paragraph, styles, joining settings and
breaks, without calling the shaper. Reading ahead preserves selected
cuts across paint. Only the first cut can start at zero. The caller
discards the scalar cursor before painting and retries the suffix
one segment at a time. A group hit may leave an older cursor. The
next scalar lookup checks run identity and the preceding key before
reusing it. No borrow into K spans a callback.

[observed] For styled text the 727 eligible width calls became 132
group calls and 67 individual calls. A further 198 general calls were
unchanged. Order checks increased from 134 to 199 and rows submitted
for validation from 2,315 to 4,460. Across the captured paragraphs
11,618 walk calls became 2,561 groups and 3,505 individual walks.
Validation grew from 160,929 to 208,198 rows. Of 10,831 queued requests,
7,431 produced widths, 682 requested paint and 2,718 were prepared
again after a stop.

### What the caller paid

[observed] Apple M5 Ultra, Exact3 `c412b1a3`, release Rust 1.100.1,
Clang 22.1.8. Both primaries cover segment attempts without paint,
public widths with paint and integrated preparation, widths and layout.
The styled paragraph uses −3 letter spacing, +17 word spacing and +19
indent in 1/64 px throughout. The table shows median paired changes
in elapsed time for grouped K. Positive means slower. Each comparison
uses 18 shuffled pairs with reversed order. Ranks 5 and 14 must clear
a band of at least 3% widened by duplicate runs, with all three
six-round blocks agreeing on direction. Open comparisons leave
parity unresolved.

| Workload | Previous K | Rust with grouping | Rust with previous walk | Shipping Rust |
| --- | ---: | ---: | ---: | ---: |
| Captured segments | +21.66% | +8.14% | +32.69% | +32.91% |
| Styled segments | +10.62% | +4.37% | +18.65% | +1.70% open |
| Captured widths | +9.39% | +5.69% | +16.09% | −6.79% open |
| Styled widths | +8.52% | +6.12% | +13.64% | +0.63% open |
| Captured layout | +1.10% open | −3.12% open | −2.88% open | −3.60% open |
| Styled layout | +0.54% open | −4.31% open | −3.52% open | −3.68% open |

[observed] Neither primary resolved against groups of two for segment
attempts or widths. Repeating the same preparation but calling K once
per request made the tradeoff visible. The single group call saved
8.77% on styled widths (ranks −9.80 to −7.23). It still cost 9.43%
more than the earlier K walk (+7.75 to +11.93). ASCII formed no
groups, yet segment attempts cost 19.05% more than before (+17.17 to
+20.36). Bypassing preparation in the revised loop also beat grouping
on all three segment replays.

[observed] No primary segment trial or styled width query allocated on
the Rust allocator. Captured widths used 10,781 calls and 5,332 peak
bytes over entry for both K versions, 17,696 and 5,580 for the optimized
Rust versions, 31,290 and 9,796 for shipping Rust. All returned to
entry. Integrated K allocation counts, peaks and net bytes were
unchanged. These counters exclude platform allocations and stack
use. A separate inspection of the linked Arm64 caller found a
432-byte increase in its own stack reservation, from 1,632 to 2,064
bytes. This is exploratory evidence about a single frame.

[observed] Grouping also cost time within optimized Rust. The paired
medians for public widths were +10.05% on captures and +7.29% on
styled text. These are descriptive. There was no duplicate Rust build
for the noise estimate.

[observed] Two further comparisons kept the surrounding K port
and substituted Rust only for the ordered walk and its order test,
or only for the grouped entry. Allocator counts, peaks and net bytes
matched within each pair. The retained K path took 8.12% longer on
styled widths (+4.39 to +9.68) than the Rust walk in the same host.
The grouped version took 8.96% longer (+4.34 to +10.83) than the
Rust group there. Both captured comparisons stayed open. The first
run overlapped inspection work and gave +7.46% and +9.93% on styled
widths. Both runs are saved. Rust could inline its local logic. K
crossed a native interface. This comparison includes both the
implementation and the call.

### Checks and review

[observed] The seven primary builds matched 31 digests and twelve
raw streams of segment answers, refusals and widths. Six instrumented
paint and Core Text traces matched, including 3,769 paint events on
captured text. The four controls matched the digests and raw streams.
For both K check modes, 311 release and 312 debug unit tests passed.
The extra debug test is an existing parent-link assertion. The four
full Unicode suites and `no_std` build passed. Only test builds
assert the previous width at each step. Comparing grouped and single
K entries alone would miss common defects in `walk_window`.

[observed] After review, a stateful shaper varied its answers on
successive calls. In both check modes, each of eight interruption
positions in two successive groups produced the same two requests
and final width as the original loop. Four additional cases with
overlapping, reordered or empty runs or swapped glyphs also agreed.
These cases do not establish a rule for malformed data. The trial
uses the same partition lookup as the scalar loop. Its interpretation
requires partitioned run ends. Checking one neighbor only establishes
where that loop would stop. It cannot certify global disjointness.

[observed] Lean discharged 974 of 974 portable safety sites. Normal
and forced builds emitted zero and 665 checks respectively.
`WidthPrefix.beforeStop` used `propext` and `Quot.sound` to show
that an abstract loop writes exactly the completed prefix and
distinguishes a paint stop from retry or capacity exhaustion.
It assumes a classified result for every request. No refinement
connects that model to the emitted program. Host selection, native
calls, floating-point equivalence and callback replay remain outside
the proof. The standalone binary had no named Ibex symbol or library.

[observed] [Astra](reviews/0038-groups.astra.md),
[Fable](reviews/0038-groups.fable.md) and
[Neon](reviews/0038-groups.neon.md) independently recommended
withdrawal. Their feedback led to the interruption and mutation
tests, separate Rust comparisons, call breakdown and narrower
claims above. The named style record made spacing and endpoints
clearer. Seven source arguments hide multiple machine words,
fifteen internal parameters and repeated preparation in Rust.
Two booleans for a walk result and a separate prefix protocol also
made refusal and retry harder to follow.

[inferred] Defer syntax and compiler changes. The next useful
comparison is a streaming implementation reading existing boundaries
directly, with validation tied to the lifetime of an immutable run.
Profile the general path too. The retained K ASCII segment replay
took 18.02% longer than optimized Rust (+16.35 to +20.23) without
using the ordered walk at all. Require parity on both primary
workloads for the section and integrated result against equivalent
optimized and shipping Rust before replacement. None of these
open comparisons qualifies. See the [authoring lesson](0034.013-specification-driven-optimization.research.md#show-the-cost-of-preparing-a-call).

## Dense run widths

[inferred] **Keep the specialization in the example. Keep shipping
Rust in Exact3.** The [previous walk](#walking-a-borrowed-run) skipped
every lookup in the long ASCII case. A single check of the run now
lets the caller use direct offsets for most of them. This saves about
two thirds of the time on those segment measurements. The gain shrinks
when painting is included, and neither primary workload used the new
path. We still lack evidence of parity.

### What can survive a paint callback?

[observed] On Exact3 `c412b1a3`, an ASCII width query made 1,281
measurement attempts on one 8,064-glyph run. The earlier code restricted
its order check to 512 rows. In this particular run each glyph's cluster
was exactly its index plus the starting byte of the run. An endpoint's
position then follows by subtraction. The safety of a cut still depends
on its bit in the mask.

[observed] [K](../examples/line_break/intrinsic.lsrk.in) checks every
row against that rule, rejecting a cluster below the base before
subtracting. The [host](../examples/line_break/intrinsic.rs.in) requires
direct left-to-right rows, a byte extent equal to the glyph count, an
exclusive end representable as `u32`, the matching mask and capabilities,
and no hyphen or joining edges. Whole runs take the old path. An
interior cut with no corresponding mask word fails. `intrinsic_dense`
calls the existing summation in the same order. An invalid result
retries the ordinary calculation. A valid refusal requests paint.

[observed] Validation belongs to one intrinsic query. Its cursor holds
a shared Rust reference to at most one such large run at a time.
A different eligible large run displaces it. Rejections are remembered
too. The immutable rows live in the shared prepared object through
painting. K borrows them synchronously and retains no address. Paint,
fallback and direct lookup discard the short walk's position. A nested
query starts fresh. If a future cache permits mutation through a shared
reference, this argument must be revisited.

[observed] After `ceil(n / 256)` eligible attempts the next one checks
the run. The final ASCII trace had 33 ordinary attempts and one check,
then 1,248 direct attempts of which 998 succeeded and 250 requested
paint. Discarding the validation state and request count at every
paint produced zero checks and 1,281 ordinary attempts. A separately
instrumented implementation in Rust agreed on the ordered validation
sizes and outcomes, direct lookup sizes, cell counts, validity and
refusals over six inputs and nine synthetic paragraphs. This comparison
does not establish that the two implementations read identical bytes.

### What changed after review?

[observed] [Astra 6.3](reviews/0038-runloans.astra.md),
[Fable](reviews/0038-runloans.fable.md) and
[Neon](reviews/0038-runloans.neon.md) independently reviewed the first
trial. All three advised retaining Rust. The first delay of
`ceil(n / 64)` missed every opportunity on a 6,145-byte paragraph
with a break every 64 bytes. In a separate paired comparison the
original delay took 20.57% longer for both widths than the shorter
delay (ranks +17.25 to +32.69%). At 32 bytes it took 30.71% longer
(+27.84 to +34.06%). On the 32,769-byte paragraph it took 11.07%
longer (+7.05 to +16.42%). We shortened the delay. Checking immediately
still lost on a three-word paragraph.

[observed] We also forced just the Rust wrapper for `intrinsic_dense`
to inline. The linked wrapper symbol disappeared and the native K
archive stayed byte-identical. Neither delay produced a resolved
public width win from this change on the nine synthetic inputs.
Cross-language inlining remains untested. We kept the normal wrapper.

[observed] To remove an ambiguous cursor update, direct lookup now
returns `IntrinsicWidth` and the adapter sets the next position to zero.
The revised [tests](../examples/line_break/intrinsic_tests.rs.in)
alternate large runs and exercise delay, rejection, mutation between
loans, both joining modes, mask boundaries, truncated inputs and the
largest representable exclusive end. They include 93,528 comparisons
of cuts and sums per run. The [nested test](../examples/line_break/width_paint_tests.rs.in)
was registered even though the review excerpt omitted its annotation.
In a diagnostic build the reference query, the outer query and each
of four nested calls separately made three ordinary attempts, checked
641 rows once and made 318 direct attempts with four refusals. Both
normal and forced-check builds produced this sequence.

[observed] With either check setting the measurement harness passed
312 release and 313 debug library tests. The extra test checks a debug
assertion about a decreasing link. The combined example passed 311
release tests. It has one grapheme scheduling test where the harness
has two. The full Unicode suites, Core Text example and `no_std` build
passed. Nine builds agreed on 31 digests, twelve raw streams and six
instrumented shaper transcripts. Seven agreed on all eighteen synthetic
segment and width digests. The linked K suite contained the dense
function and no named Ibex dependency. The line object's text grew
from 90,644 to 90,980 bytes.

[observed] Lean discharged 976 of 976 portable safety sites. Normal
and forced builds emitted zero and 667 checks respectively.
[CacheSearch](../examples/line_break/CacheSearch.lean) proves that
under the offset premise the modeled lookup gives the same rank and
interior safety decision. It also bounds rows visited per scan by 256
times the earlier eligible request count. One request can still pay
for the entire linear scan. The model leaves the validator's relation
to the premise, Rust's handling of the borrow and reentry, floating
point results, native instructions and profitability unproved.

### Revised measurements

[observed] Apple M5 Ultra, Clang 22.1.8, release Rust 1.100.1.
Segments measure break selection and width attempts before painting.
Widths include painting. Integrated runs include preparation, both
widths and layout. The styled case uses −3 letter spacing, +17 word
spacing and +19 indent in 1/64 px. Matched Rust implements the same
delayed validation. Plain optimized Rust keeps only the earlier short
walk. The previous K example is the baseline for the new specialization.

[observed] Cells give median paired change in elapsed time and ranks
5 and 14 of 18 shuffled rounds, each averaged with its reverse.
Negative favors K. Bold comparisons cleared the larger of 3% and
the absolute duplicate-K ranks, with consistent direction in all
three six-round blocks. Others remain open.

| Work and input | K µs | vs previous K (%) | vs shipping Rust (%) | vs matched Rust (%) |
| --- | ---: | ---: | ---: | ---: |
| Captured segments | 1,485.69 | −3.26 [−5.10, +2.81] | +6.42 [+0.07, +8.65] | +6.05 [+2.03, +8.99] |
| Styled segments | 34.73 | −1.91 [−5.81, +3.60] | **−9.48 [−11.72, −5.33]** | +6.95 [+2.54, +10.82] |
| Captured widths | 3,818.84 | +0.97 [−2.76, +7.89] | −12.39 [−13.87, −6.51] | +5.40 [+3.01, +20.67] |
| Styled widths | 35.71 | −0.49 [−2.87, +2.89] | **−9.14 [−10.78, −6.52]** | +1.73 [−1.42, +5.04] |
| Captured integrated | 43,111.22 | +0.06 [−1.09, +2.66] | **−4.58 [−9.91, −3.36]** | −3.51 [−7.93, −1.04] |
| Styled integrated | 915.76 | −1.18 [−4.67, +2.24] | −2.20 [−10.07, −0.54] | −4.51 [−9.39, −1.90] |
| ASCII segments | 30.66 | **−68.79 [−69.56, −67.98]** | **−61.95 [−65.17, −61.43]** | **+18.23 [+14.78, +20.62]** |
| ASCII widths | 1,665.70 | −4.21 [−5.18, +0.27] | **−18.86 [−20.71, −12.87]** | +2.09 [0, +4.76] |
| ASCII integrated | 3,294.78 | −1.61 [−3.01, −0.56] | **−12.28 [−13.17, −11.14]** | −1.03 [−2.98, +0.14] |

[observed] Captured segments took 8.61% longer than plain optimized
Rust (+4.63 to +12.86%). Both primary integrated comparisons with
plain Rust stayed open. Duplicate noise for captured public widths
reached 15.72%. The 4.58% integrated gain over shipping Rust includes
the whole prior port. Direct offsets were never used there.

[observed] On ASCII segments, replacing only the two new K operations
with local Rust in the same host took the median from 30.66 to
27.68 µs. K took 11.00% longer (+7.87 to +14.43%). This includes
body and inlining differences. It cannot price a call alone. Discarding
the validation at paint cost most of the improvement. The retained
version took 68.98% less time (−70.04 to −67.30%).

[observed] Synthetic public widths improved over previous K by
58.94% at 513 rows, 68.89% on many short words and 70.47% on the
longest run. The 512-row and UTF-8 controls stayed open. Versus matched
Rust, K lost 15.96% on many short words (+13.00 to +19.14%) and won
18.54% at 64-byte spacing (−23.39 to −17.11%). Waiting cost 14.36%
versus immediate validation there (+12.95 to +14.72%) and saved
13.00% on three words (−14.04 to −12.13%). No integrated result
follows from these inputs.

[observed] No Rust allocator calls in the segment trials or styled
widths. For captured widths the K, shipping and matched batches
made 10,781 / 31,290 / 17,696 calls and peaked at 5,332 / 9,796 /
5,580 bytes above entry, with zero retained. Integrated captures
made 59,569 / 81,774 / 68,180 calls, peaked at 347,576 / 348,068 /
348,068 bytes and retained 23,551 each. The three-pass styled batches
made 9,115 / 9,511 / 9,511 calls, peaked at 382,702 / 383,306 /
383,306 bytes and retained 33,190 each. Previous K had the same
counts, peaks and net bytes as revised K on all nine rows. These
figures exclude stack, native and platform allocations.

[inferred] Named K arguments help in the sum. The host still unpacks
the mask, passes eleven arguments positionally and interprets two
flags for three outcomes. Try existing records before proposing new
syntax. Defer a language RFC and compiler policy change. The next
useful measurement is where the primary workloads actually spend
time. Captures used 17,747 ordinary attempts and 11,618 short walks.
Styled text used 198 and 727. Separate the cost of finding cuts from
the cost of entering K before changing either. See the
[authoring lesson](0034.013-specification-driven-optimization.research.md#when-validation-can-outlive-a-call).

[observed] Reproduction packet `Laser-RunLoans.vM67tq` includes
`src/start.sh`, final `results/timing.txt`, `results/matrix/`,
`results/same.txt`, `results/interrupt.txt`, linked disassembly,
`panel/runloans.txt`, the first version under `trial/` and the
separate delay and wrapper comparison in `trial/results/matrix/sweep.txt`.

## Short run searches and native calls

[inferred] **Withdraw the short scan and the policy split. Keep the
tests.** The earlier [direct offsets](#dense-run-widths) never ran on
either primary input. We tried to speed up the path they actually take.
Even where we could skip thousands of searches, that change had no
clear benefit. Inlining just the short walk across the language boundary
helped one segment replay. Keep it as a diagnostic. Retain shipping Rust.

### What the caller used

[observed] The prior K port made 17,747 ordinary width attempts and
11,618 short walks on captured text. Of the ordinary attempts 15,299
covered a whole run. The endpoint safety decisions are already trivial
there. Glyph selection still searches both bounds because callers can
edit the rows. On the styled input, all 198 ordinary attempts covered
whole runs. There were also 727 short walks and 134 order checks.
A segment can span several runs.

[observed] One trial separated the reuse decision from the paired
glyph search. A second added a shortcut after reuse was granted.
For up to eight rows, if every key is in the interval, the paired
predicates are constant even with duplicates and unordered rows.
The selected span is then the entire array in either direction.
The existing summation keeps per-cell rounding and the order of RTL
ties. Any failed scan still needs the searches. The same views stay
borrowed synchronously. No callbacks, new storage or retained pointers.

[observed] A diagnostic copy of the generated C recorded the actual
branch at the end of each short scan. On captures all 14,481 scans
took the shortcut. On styled text all 132 did. The six traces agreed
with the independent prediction in the host. No failed scan occurred
in those workloads. We have no timing for the cost of failing late.
The scan reads rows that summation may have to read again.

### What changed the time

[observed] Apple M5 Ultra, Exact3 `c412b1a3`, Clang 22.1.8 and release
Rust 1.100.1. The first series used 15 builds and the follow-up used
12, six of them new. For each workload, average a shuffle and its
reverse before taking the paired elapsed-time change. Entries show
the median and ranks 5 and 14 over 18 rounds. Negative favors the
numerator. A result must clear the larger of 3% and the absolute
duplicate ranks, with the same direction in all three six-round
blocks. The machine was shared. Open results do not establish parity.

[observed] Segments include break selection up to the paint boundary.
Widths include painting. Integrated measurements include preparation,
both widths and layout. In the first series the K shortcut added
260 bytes of native object text over the original 90,980. Splitting
the policy alone accounted for 160 bytes of that. The general K entry
went from 248 to 408 to 508 bytes. Its prologue reserved 144, 64 and
96 bytes respectively. These are function frames, not peak stack sizes.

| First series, K scan vs previous K | Captures (%) | Styled (%) |
| --- | ---: | ---: |
| Segments | −1.82 [−4.57, +2.13] | −1.22 [−3.09, +2.21] |
| Widths | −1.67 [−3.30, +5.43] | −0.12 [−5.12, +4.96] |
| Integrated | −1.09 [−7.53, +1.78] | −1.33 [−6.70, +2.36] |

[observed] All six were open. On captured segments the scan took
5.81% less time than the split alone [−8.93, −2.73], short of the
5.06% noise threshold at the upper rank. In optimized Rust, adding
the same scan changed captured segments by −2.19% [−4.46, +2.87]
and styled segments by +0.88% [−6.64, +5.36]. These last two are
descriptive comparisons from paired samples without a duplicate Rust
process. The K scan stayed open against both optimized Rust versions
at all six primary comparisons. It lost 19.20% [+9.81, +27.66] on
ASCII segments against optimized Rust without the scan.

[observed] We then isolated calls on the previous K source. Marking
the generated Rust wrappers, the C sum, the cache plan or their
combination for inlining under ordinary release linking gave no clear
improvement on either primary. A separate group used the Rust linker
plugin and bundled LLD 23, NEON enabled for Rust, and Armv8-A with
minimum macOS 11 for the line object. The grapheme archive stayed
native. Unhinted ThinLTO brought the general K entry into the host.
The short walk still had a wrapper call and a native call.

[observed] Forcing five pairs of wrapper and K entry points plus the
plan and sum removed the tracked calls and grew the caller from
3,396 to 5,344 bytes. In the first series the plugin object control
took 11.31% longer on styled segments [+6.59, +14.74]. In the repeat
the combined build took 12.52% less time [−18.84, −7.93] than that
control. The two changes have different denominators. The first ASCII
segment gain did not resolve on repeat.

[observed] In the follow-up we also marked just the Rust wrapper and
K entry for `intrinsic_walk`. The caller grew to 3,960 bytes. Unmarked
ThinLTO took 9.80% longer on styled segments [+5.68, +13.08] than
this build. Its comparison with this build on captured segments,
both public widths and both integrated workloads remained open. The
combined hints had no clear advantage over the walk alone. Changes
to body optimization and code placement prevent pricing a call in
isolation.

[observed] The table compares this walk build with shipping and
algorithm-matched Rust under the same plugin and linker settings.
Bold entries cleared the rule. The styled workload includes −3 letter
spacing, +17 word spacing and +19 indent in 1/64 px.

| Walk build | µs per pass | vs shipping Rust (%) | vs optimized Rust (%) |
| --- | ---: | ---: | ---: |
| Captured segments | 1,485.54 | −4.27 [−6.82, +2.15] | +6.12 [−1.45, +10.25] |
| Styled segments | 31.60 | **−18.24 [−24.11, −15.50]** | −2.32 [−9.96, +7.22] |
| Captured widths | 3,888.89 | **−21.07 [−27.11, −17.09]** | +2.76 [−1.68, +7.56] |
| Styled widths | 34.16 | **−14.51 [−19.22, −10.55]** | −3.40 [−6.10, +4.58] |
| Captured integrated | 45,226.19 | −5.65 [−9.21, −3.82] | −3.35 [−10.04, +1.07] |
| Styled integrated | 958.26 | −4.30 [−11.07, +1.79] | −4.97 [−10.99, +3.37] |

[observed] Captured integrated noise reached 7.01% for this comparison
and 18.88% for the combined build. The walk build still lost 14.53%
[+11.55, +20.01] on ASCII segments against optimized Rust. Retained
ordinary K versus ordinary optimized Rust stayed open for all primary
comparisons. On integrated captures it measured −4.87% [−8.01, −2.31]
and on integrated styled text −2.55% [−5.51, +2.19].

[observed] Segments and styled widths used zero Rust allocator calls.
The K builds retained the previous port's allocation profile. The
one-pass captured width batches for K, shipping and optimized Rust
made 10,781 / 31,290 / 17,696 calls, peaking at 5,332 / 9,796 /
5,580 bytes over entry, with zero net bytes. Integrated captures
made 59,569 / 81,774 / 68,180 calls with peaks of 347,576 / 348,068 /
348,068 bytes and 23,551 retained each. Three styled integrated passes
made 9,115 / 9,511 / 9,511 calls, peaked at 382,702 / 383,306 /
383,306 bytes and retained 33,190 each. These exclude stack, native
and platform allocations. The port already avoids constructing some
paint results. A difference from shipping Rust cannot be attributed
to inlining or to the language alone.

### Review and checks

[observed] [Astra 6.3](reviews/0038-widthcalls.astra.md),
[Fable](reviews/0038-widthcalls.fable.md) and
[Neon](reviews/0038-widthcalls.neon.md) independently recommended
withdrawing both search changes. After review we checked the actual
branch, isolated the walk and added matching Rust plugin builds.
`segments_spaced` is the styled segment measurement. The first
packet focused on primaries and ASCII. Raw measurements also cover
mixed, RTL and combining marks.

[observed] All 21 builds matched 31 digests, twelve raw streams and six
shaper transcripts. Ordinary and forced K passed 313 release and 314
debug library tests in the measurement harness, full Unicode and
`no_std` builds. The plugin object, ordinary bitcode and combined hint
builds passed the release and Unicode suites. The retained example
passed 313 release library tests, Core Text, full Unicode, `no_std`
and its Lean checks.

[observed] The [retained tests](../examples/line_break/intrinsic_tests.rs.in)
freeze the probe schedule separately from Rust's standard library.
They check 118,096 combinations around the size limit plus 800 cases
with mutations, equal and reversed intervals, wide endpoints, empty
and multiple cells, cancellation, joins, hyphens and refusal priority.
Ordinary K, the split, the scan and the forced scan passed. Checking
only the first and last glyph in a temporary K variant failed the
test despite passing all 980 portable safety checks. No allocation of more
than `u32::MAX` glyphs was attempted.

[observed] The [model](../examples/line_break/CacheSearch.lean) proves
the paired ranks under the all-in-range premise. The original, split
and scan had 976, 977 and 979 approved portable safety sites out of as
many. Forced checks emitted 668 checks for the scan. This evidence
does not prove the generated code implements the model, that the
native borrow cannot escape, or that floating-point outputs agree for
all inputs.

[inferred] Named arguments made the K arithmetic easy to follow.
Expressing the short test needed a flag and early loop exit where
Rust used `all`. Preserving refusal order was the harder part.
Defer a new language RFC. The useful [author control](0034.013-specification-driven-optimization.research.md#which-calls-should-disappear)
was specific to a public boundary. Editing generated files by hand
is too brittle for everyday use. Before another compiler change,
profile the enclosing layout and measure how much of a frame the
width path can save. None of these changes qualifies for adoption.

[observed] `Laser-WidthCalls.UuDnrl` contains `protocol.md`,
`followup.md`, `src/start.sh`, `results/timing.txt`,
`results/followup/timing.txt`, `results/sites.txt`, `results/hits.txt`,
`results/adversarial.txt`, `results/mutant.txt`, linked disassembly
and `panel/widthcalls.txt`. The annotations were diagnostic edits
to generated files. No compiler default changed.

## Font character maps

[inferred] **Keep the experiment. Leave Rust in production.** On one
M5 Ultra, changing the lookup algorithm saved 7.75% of elapsed time
in a warm layout workload with the earlier ports in place. Giving
Rust the same index put Rust ahead on all four reader workloads.
We could not distinguish the two indexed implementations in any
complete layout workload. This is a useful test of [author control](0000.000-fire-goals.principles.md#performance-priorities-for-k).
The author can change the search, see its effect in a caller and
keep the same host contract. The compiler has no reason to infer
which font data will be reused.

### Where to spend a lookup

[observed] A five-second sample of the preceding line and grapheme
port on 271 captured paragraphs at width 320 put 266 of 3,798
main-thread samples in Rust `cmap_gid` under `covers_char`. In a
separate sample after the change, 17 of 3,774 were in K's lookup
and two more in its directory reader. These profiles locate work.
Use the paired runs below to size the effect.

[observed] The [K reader](../examples/line_break/cmap/cmap.lsrk)
walks the encoding directory and handles format 4 and 12 glyph
lookup, printable ASCII masks and testing text against a mask.
It can search by lower bound after validating strictly increasing,
disjoint ranges. Only the first eight directory positions and
tables with 16 through 65,536 rows are eligible. Other cases retain
the input order, including duplicates. Keep the order of lazy
reads and distinguish an absent field from a real zero. As in
the pinned reader, declared subtable lengths do not constrain the
reads. This code does not validate an entire font.

[observed] The [adapter](../examples/line_break/cmap/adapter.rs.in)
lends immutable CFData without copying and caches the order bits
with it on first reuse-oriented lookup. The two scalar queries
during face analysis use the scan. Rust still owns the face,
mask cache and platform resources, other table checks, shaping and
layout job. Neither Ibex nor a collector runs here.

[observed] The first captured pass had 4,975 scalar queries. Eighteen
used the one-off path, five initialized the order cache and 4,952
reused it. Four initializations produced nonzero bits. The fifth
cached a scan. One mask was built and text was checked eight times.
All 3,375 scalar queries on a second pass reused the cached choice.
The section replay charges validation on all nine table images
when measuring construction. It overstates that cost for this caller.

### What must agree

[observed] The [overlay](../examples/line_break/cmap/coretext.patch)
targets Exact3 `c412b1a326ed878e4042d514b50f6d5022315b6f`.
All eight builds agreed on 19 output digests and their transcripts,
and on a section digest. The 4,976 trace records include **one
mask**. This corrects the initial panel brief's scalar count.
Indexed and scanning K, both normal and with all checks forced,
matched a widened linear Rust reference on 4,096 masks and 61,440
queries per build under structured mutations and truncation.

[observed] One deliberate difference matters. In a synthetic format
12 group spanning 32 through 34 with initial glyph `u32::MAX`, the
extracted Rust reader with overflow checks disabled returned glyph 1
for 34 and set that mask bit. With checks enabled both calls panicked.
The two indexed readers widen the sum. A glyph above 65,535 counts
as absent and a matching group still ends the lookup. There is no
evidence Core Text accepts this font. Keep this policy difference
explicit before adoption. A slice longer than `u32::MAX` cannot
cross this ABI.

[observed] After review, [reader tests](../examples/line_break/cmap/tests.rs.in)
reset the fixture between mutations. They exercise reversed,
duplicate and overlapping ranges, directory positions 7 and 8,
row counts 15, 16, 65,536 and 65,537, truncation after endpoints,
bad offsets and terminal out-of-range glyphs before a later valid
table. [Catalogue tests](../examples/line_break/cmap/catalogue.rs.in)
exercise replacement and failed extraction. Both builds passed 40
Core Text release tests and nine debug library tests. The combined
[example](../examples/line_break/README.md#font-character-maps)
also passed 313 text library tests, the integration suite, four
full Unicode suites, the no-std library build and Lean model checks.

[observed] The map's four exports request `no_alloc` and `no_trap`
with `no_gc`. Lean approved 39 of 39 portable safety sites, with
zero emitted checks versus five forced. Object text was 3,924
versus 4,584 bytes. These checks establish neither glyph answers,
termination, native behavior nor provenance of the order bits.
Forcing a stale bit on a same-length table changed a correct 1
to 0. Use zero or the result for these exact immutable bytes.
The private adapter maintains that relationship. The public low-level
signature cannot enforce it. Rust drop owns CFData release. The
reset test does not count releases.

### Paired reader and layout costs

[observed] Use `Laser-Typeset.Ar4raR/protocol.md`, `results/pairs.jsonl`,
`results/timing.txt` and `results/other.txt`. On macOS Arm64, Clang
22.1.8 and rustc 1.100.1, each of 18 rounds averaged a random order
and its reverse. Entries show median paired percent change in time
for K and ranks 5 and 14. Negative is faster. Independent medians
of the two time columns in the packet need not give the same ratio.
Require the range to clear 3% and both magnitudes of the K duplicate
range, with consistent direction across three six-round blocks.
This covers variation within a build. A repeat build may differ.

| Work with earlier ports in place | vs prior Rust scan | vs indexed Rust |
| --- | ---: | ---: |
| Cached queries | −92.94 [−93.37, −92.59] | +32.56 [+27.91, +38.03] |
| Queries with validation | −90.70 [−91.07, −90.47] | +55.00 [+51.06, +57.84] |
| Nine masks | +44.48 [+41.79, +52.83] | +44.61 [+42.17, +49.54] |
| Five short strings, full mask | +25.38 [+20.87, +31.32] | +14.45 [+10.77, +20.58] |
| Warm captures | −7.75 [−14.21, −5.52] | −0.53 [−6.51, +2.78] |
| Fresh shaper | −6.43 [−10.82, −4.03] | +1.23 [−5.16, +6.21] |
| UI labels | −3.01 [−14.43, +2.70] | +2.11 [−8.01, +5.98] |
| Mixed scripts | −4.49 [−5.64, +2.79] | +1.29 [−1.99, +7.36] |

[observed] Only warm captures cleared the integrated rule against
the prior reader. The fresh result missed the duplicate threshold
of 4.56%. Against shipping Rust the **whole stack** saved 11.41%
[9.42, 16.51] warm and 9.04% [8.00, 11.09] fresh. Labels and mixed
text were open. Swapping just the reader in the shipping engine
left every layout comparison open against both shipping and indexed
Rust. That swap took 23% to 59% longer on the four reader workloads
than indexed Rust in the same engine. The packet name `optimal`
denotes this Rust control. It makes no claim of optimality.

[observed] Median cached replay took 289.47 µs in K, 219.42 µs in
indexed Rust and 4,048.21 µs in the prior scan. Disabling indexing
in K cost 15,825.91 µs. Direct batches allocated nothing through the
Rust meter. Face size stayed 224 bytes. Warm layout with the earlier
ports used 59,569 allocation calls and 347,576 additional peak live
bytes with each reader, versus 81,774 and 348,068 shipping. The
meter excludes the stack, Core Foundation, other native memory
and preexisting buffers.

### What to change after review

[observed] [Astra](reviews/0038-cmap.astra.md),
[Fable](reviews/0038-cmap.fable.md) and [Neon](reviews/0038-cmap.neon.md)
independently reviewed the same code, proposal, measurements and
initial research in `panel/cmap.txt`. All opposed adoption. Astra
and Fable favored revising the index. Neon wanted to defer it given
the unchecked relationship and inconclusive isolated swap. The
extra tests, cache counts, negative control and diagnostic trial
followed review. The panel has not reviewed those follow-ups.

[inferred] Keep the index only in the example for its measurable
effect in the intended caller. Retain the linear comparison. Before
replacement, resolve overflow policy and the stale-hint risk. Test
large malformed inputs, sparse masks, cache lifetime and variability
across builds. Compare parsed descriptors and row reads hoisted out
of mask loops in both languages. Measure Rust across the same
non-inlined ABI and K with cross-language inlining where possible.
The linked K loop already contains `ldrh` and `rev16` and a call to
`laser_directory`. Source byte operations alone cannot establish
dynamic load counts. Inspect the path that ran before adding an
intrinsic or a compiler optimization.

[inferred] Borrowing a whole table and comparing a forced build
were straightforward. Rust's `from_be_bytes` and `Option` were
clearer than sentinels, widening, wrapping operators and manual
offsets. Try shared readers with another consumer before adding
syntax. For the repeated `let count=t.count`, Astra wanted a
narrow trial. Fable and Neon preferred a diagnostic. [Draft
0038.009](0038.009-counted-fields.rfc.md#diagnostic-trial) records
the hint we kept and the automatic rewrite we withdrew.

## Reusing font directories

[inferred] **Keep the fixed-width reads and remember the last visit
per format during a lookup.** Discard the cache of subtable locations
and the mask of repeated positions. Those versions won the isolated
race within K. They also let an additional piece of caller-supplied
state decide which bytes to interpret. The [retained reader](../examples/line_break/cmap/cmap.lsrk)
gets every location from the directory on the current call. Production
Exact3 stays on Rust. There is no evidence of a layout win from this
change alone.

### What was repeated

[observed] Four font tables accounted for 4,118 of 4,975 queries in
the first captured pass. The busiest advertised the same format 4
and 12 tables twice. When no glyph is found, the original directory
walk can search both again. On input copies, changing only the platform
tags of redundant records to make the reader skip them saved 40.12%
[39.63, 40.56] in the prior K cached query batch. Its digest survived
the change. This diagnostic preserved positions, not all input bytes.

[observed] First we packed up to two halfword offsets into the unused
24 bits above the existing eight order flags. The complete directory
had to fit in eight entries and the offsets had to be even and at most
8,188 bytes. The [read experiment](0034.013-specification-driven-optimization.research.md#choosing-the-width-of-a-read)
then replaced two 16-bit reads with one 32-bit operation. In its own
paired run the combination saved 56.08% [54.07, 56.65] against prior K.
Cached queries took 125.95 µs and comparable Rust took 126.72 µs.
That comparison remained open. Do not transfer this result to the
version retained here.

[observed] [Astra](reviews/0038-tablelookup.astra.md) favored keeping
the experiment and improving how K expresses byte order.
[Fable](reviews/0038-tablelookup.fable.md) asked for a mask of
repeated positions before keeping offsets. [Neon](reviews/0038-tablelookup.neon.md)
opposed carrying offsets and wanted library byte reads and a control
using parsed Rust descriptors. All challenged the Rust comparison.
Each reviewed the same `panel/tablelookup.txt`. The subsequent trials
below are my follow-up. No reviewer is credited with approving them.

### An address was too much authority

[observed] In a test copy we changed a Unicode table's platform to a
skipped one without changing its size. Reusing the old packed result
invented glyph 3. The public integer had become a way to select an
offset without reading the directory. In [the regression](../examples/line_break/cmap/tests.rs.in)
the retained implementation returns no glyph with the same integer.
Upper bits no longer matter. The low byte still has to come from the
same immutable data, or be zero. Passing stale low bits can still
select a binary search over disordered rows. The [host](../examples/line_break/cmap/adapter.rs.in)
keeps the flags private with the CFData.

[observed] We also tried Fable's mask in both languages. A bit told
the lookup that an earlier table of the same format and address had
already been validated. This avoided a directory read but gave the
caller another way to skip an entry. In the chosen version the query
remembers the most recent row base for each format in local variables.
Another visit to the same base can only be reached after a miss. A
terminal absence, failed load or actual glyph would have returned.
We repeat the computation on the next call. Validation can also
reuse an earlier successful check within the same pass.

[observed] [DirectoryCache.lean](../examples/line_break/DirectoryCache.lean)
proves this two-slot search gives the linear answer for any sequence
of stable visits from empty slots. Only a continuing miss is reusable.
The result permits a terminal zero. The theorem uses `propext` and
no native decision axiom. It replaces the packed model in the example.
It assumes a stable decoder for each format and base on a given query.
It does not prove the K code implements the model, establish that first
visit, connect binary search to a scan or cover execution budgets.

### Comparing the alternatives

[observed] In response to review, the Rust control can skip the second
endpoint read after a successful lower-bound search. Both languages
use the same validated ranges and widening on format 12 overflow.
A new replay follows the five first-use validations, 4,952 reuses and
18 one-off queries in the recorded order. We checked input lengths
and query positions against the traced calls. The eager batch still
charges all nine images. The last comparison on the M5 Ultra used
18 randomized forward and reverse rounds. Entries show median paired
changes in elapsed time and ranks 5 and 14. Negative is faster.
Apply the [same noise rule](#paired-reader-and-layout-costs) in
each series. Avoid comparing unrelated rounds.

| Work on the earlier K ports | vs prior K | vs corresponding Rust |
| --- | ---: | ---: |
| Cached queries | −45.39 [−46.33, −45.04] | +20.88 [+11.38, +22.06] |
| Eager validation and queries | −46.95 [−48.20, −42.16] | +28.82 [+6.14, +32.43] |
| Actual validation schedule | −46.21 [−47.15, −45.63] | +19.04 [+13.90, +23.09] |
| Masks | −7.08 [−11.60, −4.27] | +32.28 [+20.02, +38.79] |
| Printable scan | −0.47 [−4.43, +6.76] | +18.31 [+9.56, +30.64] |
| Warm captures | −0.58 [−1.99, +2.50] | +0.15 [−2.10, +8.95] |
| Fresh shaper | −1.46 [−4.78, +1.68] | +0.59 [−1.12, +2.45] |
| Labels | +0.31 [−6.53, +8.68] | −1.82 [−9.58, +3.65] |
| Mixed scripts | +0.65 [−2.77, +2.97] | −0.92 [−8.83, +3.71] |

[observed] The cached batch took 158.84 µs, down from 291.94 µs.
Rust took 131.94 µs. K took 145.83 µs with the repeat mask and
124.62 µs with packed locations in this run. The gap on the actual
schedule against Rust missed the duplicate threshold on this engine.
On the shipping engine with only the reader swapped, it was a clear
20.65% loss. All four integrated results on that engine remained
open against both shipping and matched Rust. The earlier ports
together with the revised reader saved 9.97% on warm captures vs
shipping. The other changes in the stack prevent attribution to this
reader. No primary workload can be excused by the total.

[observed] Face size remained 224 bytes. Direct batches registered no
Rust allocations. Warm layout remained at 59,569 calls and 347,576
additional peak live bytes with either reader on the earlier ports.
Native and stack memory remain outside the meter. K object text fell
from 3,924 to 3,264 bytes. The reader kept its four exports and
allocation and trap claims. Lean approved 37 of 37 portable sites.
The forced build emitted five checks. Normal and forced K agreed
with widened Rust on 6,144 masks and 92,160 queries per build,
including malformed tables, aliases and truncations. The tests
also exercise odd offsets, extra tables, reversed storage, missing
last glyphs and supplementary scalars. The [format 12 difference](#what-must-agree)
from shipping Rust remains.

[inferred] Checked fixed-width loads, local byte-order helpers and
the ability to force checks were all useful. Manual shifts and
in-band failure sentinels still obscure the intent compared with
Rust. Defer a language change. Test the same helpers on a second
reader. A parsed Rust descriptor with a different memory budget,
independent builds to study layout sensitivity, a broader font
sample and a proof connecting decoder visits to the implementation
remain open. Further tuning of this lookup alone has little scope
to move the observed whole layout.

[observed] `Laser-TableLookup.Up00eO` contains the frozen review
packet, protocols, paired rounds, linked loops, examples and scripts.
Use `results/live-times.txt` and `results/liveonly-times.txt` for
the last comparison. `load` and `replay` denote the withdrawn packed
candidate, `mask` the repeat mask, `live` the retained version,
`fresh` its Rust control and `kbase` the earlier K reader.

## Script-facing font coverage

[observed] The [two-view experiment](0034.002-typed-ibex-modules.rfc.md#several-byte-views-in-a-native-call)
keeps all index and mask decisions inside the K call. It exposes the
existing reader to a script without copying a label and a font into a
single buffer. The [K entry](../examples/line_break/cmap/app.lsrk)
imports a label policy. The policy can also run as the entry itself.
The Rust Core Text adapter retains ownership and its private caches.
The new interface recomputes the mask. The two byte arguments have
identical TypeScript types. Their positional order matters.

[observed] In the native diagnostic, each length used nine captured
font tables, one truncated table and one empty input. Three accepted
the repeating label. K through the Rust binding took median 79, 85 and
105 ns per call at 2, 32 and 256 bytes. The corresponding optimized
Rust recomputation took 58, 54 and 92 ns. Paired median differences
were +51%, +43% and +24%. The precomputed Rust mask control took 1, 4
and 37 ns, excluding setup and the catalogue lookup. The repeated Rust
control was noisy. See Laser-Views.aiJld3/coverage.txt and the protocol.
These figures exclude script dispatch, allocation of the script label
and layout. The complete reader passed 40 of 40 portable checks. These
do not establish decoder equivalence or end-to-end performance.

[inferred] Keep this as an interop example. Keep Rust in production.
When repeated requests dominate, test one immutable table over a batch
before adding a persistent script-visible cache. The public interface
cannot accept stale caller hints. The native adapter must continue to
enforce the existing same-owner rule.

## Font coverage cache

[observed] The [K reader](../examples/line_break/cmap/cmap.lsrk) now
computes and remembers two independent answers for one retained font
table. A computed order of zero requests the ordinary scan. The mask
distinguishes a failed read from a valid empty mask. Both distinguish
those results from a cold cache. The [adapter](../examples/line_break/cmap/adapter.rs.in)
is the owner. It constructs a cold record from the generated default,
borrows immutable Core Foundation bytes and replaces the whole record
with the table. A missing table is still cached in Rust. K alone writes
the fields. The adapter can serve a known mask without touching the
font bytes or crossing the ABI. Script imports expose neither stateful
operation. One-off certification still scans.

[observed] The first version also cached individual glyphs. On the
trace used to choose the capacity, a simulation predicted 2,938 hits
in 4,957 eligible calls using 32 slots. The replay took 82 µs warm
against 158 µs for the previous K reader. Against indexed Rust with
slots, the paired median was 18.85% slower. Another link of the same
Rust reader took 82.56 µs instead of 68.58 µs, comparable to the gap.
The slots added 128 bytes per face and 2,048 peak bytes on fresh
captures versus the same K state without slots. No integrated comparison
against that smaller version cleared the noise filter. Reading a cached
mask through the ABI was 123% slower than reading the old field.

[inferred] [Astra](reviews/0038-fontowner.astra.md),
[Fable](reviews/0038-fontowner.fable.md) and
[Neon](reviews/0038-fontowner.neon.md) each recommended revising the
ownership split and withdrawing the slots. Removed the slots, named
the cold constructor, kept the warm mask local, added same-length
replacement tests and repeated the study with a new multilingual
input. The catalogue needs a single place to replace the table.
Rust can provide that too. K makes the two mutation sites explicit
with `edit`. Three booleans are less expressive than Rust's optional
results. The removed slot lookup needed a redundant guard to prove
a masked index. Neither issue warrants new syntax on this evidence.

[observed] The revised trial on M5 Ultra compared an optimized Rust
reader with lazy masks and order flags in the same experimental engine,
the preceding K overlay, and unmodified Exact3 at `c412b1a3`. Values
are paired median elapsed changes in percent. Negative means faster.
Brackets show ordered changes 5 and 14 of 18 shuffled forward/reverse
pairs against indexed Rust. The threshold was the larger of 3% and the
absolute repeat-control endpoints, with all three blocks required to
agree in sign. See Laser-FontOwner.ezTWAr/retest/results/final-time.txt
for all intervals, medians and allocation counts.

| Workload | Indexed Rust | Previous K | Shipping Rust |
| --- | ---: | ---: | ---: |
| Warm glyph trace | +20.16 [−3.62, +23.22] | +1.16 | −96.17 |
| Cold glyph trace | +12.78 [−6.07, +23.05] | +0.61 | −96.21 |
| Warm masks | −4.87 [−12.86, −2.38] | −2.85 | −7.32 |
| Cold masks | +29.35 [+20.99, +53.28] | +1.41 | +31.72 |
| Captures | +0.29 [−4.62, +4.68] | −1.97 | −10.78 |
| Fresh captures | −0.65 [−5.71, +1.99] | −1.75 | −9.78 |
| Labels | +4.03 [−3.63, +10.93] | +2.98 | +14.80 |
| Mixed | −0.38 [−11.19, +8.15] | −4.04 | +0.06 |
| Multilingual | −0.69 [−12.09, +10.59] | +5.64 | +6.53 |
| Fresh multilingual | −1.91 [−11.40, +6.36] | +0.54 | −0.16 |

[observed] Cold masks lost to both Rust controls. All six integrated
jobs against indexed Rust or previous K remain unresolved. Only fresh
captures cleared the filter against shipping Rust across these six.
The whole engine differs there. Shipping Rust scans glyphs directly.
The indexed comparison retains Rust inlining and its shortcut past
a redundant range-end read. Section replays exclude Core Foundation.
A face measured 216 bytes against 224 in all three controls. The Rust
global allocator saw zero section allocations and 76,709 calls with
1,307,878 peak additional bytes on fresh captures against 76,709 and
1,308,006 for indexed Rust. Stack, OS and framework allocations outside
that allocator are unmeasured.

[observed] All five retest builds matched on 20 layout transcripts,
the glyph digest and 12 job totals. Both normal and forced K agreed
with widened Rust and indexed Rust on 6,144 generated tables and
92,160 scalar queries. The [tests](../examples/line_break/cmap/tests.rs.in)
alternate equal-sized tables with different valid ordering and masks.
A separate test-only Core Foundation fixture put both through the real
catalogue. A mock counted 128 replacements and drops. Deliberately
reusing state with new bytes through the raw ABI returned the old
mask. All 43 portable checks passed. These cover traps and allocation,
leaving correct decoding, lifetime pairing and native execution outside
the proof. The four mixed-language builds agreed with Rust on 14 inputs
each and rejected imports of the two private operations.

[inferred] Keep the smaller experiment. Retain production Rust. The
current boolean and optional host APIs still collapse ABI failure to
no coverage. An independent error channel would require an explicit
caller policy. Do not turn that into a claim about a font. Before
adoption compare more builds, larger font catalogues and independent
traces. Test reusing the validated end from search and batching scalar
calls with equal call boundaries. Keep checked loads and the single
owner invariant.

[observed] All 37 text patches applied unchanged on both the pin and
Exact3 `4069962b88` after 356 first-parent updates. The entire `text/`
tree had the same Git object ID. On each snapshot, 415 tests passed
including four explicitly rerun Unicode suites. Three others remained
ignored. The supplemental Core Text foreign-code audit failed on both.
It expects 53 unsafe blocks in `ffi.rs` and counted 55. The same audit
failed identically on both unmodified archives. The audited source
and test were byte-identical to the originals. The extra CFData
replacement fixture ran in a separate scratch copy. See
`results/unmodified.txt` and the paired logs in the evidence packet.

## Styled paragraph edits

[observed] The [source transformation](../examples/line_break/style_book/styles.lsrk)
now runs in K for ordinary styled paragraphs in the experimental build.
It chooses the insertion point among nested markers, inherits the style,
splits and shifts overlapping ranges in stable order and projects partial
windows. Four u64 words encode the source bounds, style and marker token.
The [Rust owner](../examples/line_break/style_book/adapter.rs.in) holds
UTF-8, marker payloads, committed rows and disjoint scratch. A staged edit
borrows it exclusively. Shaping may read the candidate. Only [success
publishes it](../examples/line_break/style_book/edit.patch) by swapping
the buffers. A dropped edit may retain capacity. Even deleted marker
payloads live until paragraph drop. Oversized inputs use the original
Rust code. Plain paragraphs bypass this path.

[observed] [Astra](reviews/0038-stylebook.astra.md),
[Fable](reviews/0038-stylebook.fable.md) and
[Neon](reviews/0038-stylebook.neon.md) independently recommended revision.
In the initial 96-run metadata test K took 783 ns versus 595 ns for the
same storage in Rust. Shipping Rust took 1,730 ns. Checking Exact3
`4069962b88` in `text/engine/src/edit/source.rs` resolved a question about
equal allocation counts. Shipping drains the local pieces. The rollback
overlay clones them. Both grow temporary partition vectors.

[observed] The revision shares a classifier between counting and writing,
checks payload indices, lends the rows directly for a full projection,
uses a 32-row page for partial windows and reserves four spare rows on a
nonempty initial book. Isolated compilation exposed a dependency on an
iterator helper from the whitespace port. The constructor now uses the
stock iterator. The [recipe](../examples/line_break/README.md#styled-paragraph-edits)
specifies the prior rollback patch needed in isolation.

[observed] The [differential tests](../examples/line_break/style_book/tests.rs.in)
exercise 880 generated edits with staged windows, abandoned updates,
overlapping ranges, exact capacities, short loans, page edges, invalid
inputs and atomic marker deletion. The fallback test forces the wide
representation. It does not allocate a book at the 2,147,483,640-word
threshold. The combined recipe at `c412b1a326` passed 419 tests including
four explicitly rerun Unicode suites. Three remained ignored. The text
tree at `4069962b88` was identical. The isolated run there passed 48
tests. The combined forced-check and indexed Rust controls each passed
332. Each control and isolated run ignored two. See the evidence packet
under `results/logs/{full,finalsolo,reforcedfinal,rustfinal}.log`.

[observed] Lean approved 55 of 55 sites across five portable functions
with no allocation or trap under entry assumptions. The verifier rejected
the attempted record-result postconditions. The final result contains
zero functional postconditions. Content, lifetimes, native lowering and
the Rust boundary still rely on checks, tests and host invariants.
See `results/first-verify.json` and `results/revised-verify.json`.
A preliminary forced-check arm lacked its flag. Exclude the entire
`pre_capacity` timing series and `before-capacity.txt`. The rebuilt arm
emitted all 45 checks. The ordinary build elided all 45. Both build
records are in `results/abi`. The final comparison reran all arms.

### Paired results for the revised owner

[observed] On the M5 Ultra, eight release variants matched across 16
workloads on transcript hashes, totals and per-edit work. The comparison
uses the combined K overlay, its equivalent indexed Rust, forced K,
the prior overlay, shipping Rust, and the three isolated variants with
rollback. The Rust control allows inlining. For each job one warmup
preceded 18 shuffled rounds, each averaged with its reverse order.
The table reports median nanoseconds and median paired percent time
changes. Brackets give the fifth and fourteenth ordered changes.
Require both endpoints beyond the larger of 3% and the absolute endpoints
of a duplicate K run, plus matching direction in three six-round blocks.
There was one build per variant. See `src/retest.py`, `results/revised.txt`
and `results/retest/` in the Laser-StyleBook.pik5lQ packet.

| Work | K ns | Indexed Rust ns | K vs indexed % | K vs prior overlay % | K vs shipping % |
| --- | ---: | ---: | ---: | ---: | ---: |
| Construct 96 | 1462.46 | 1453.95 | 0.07 [-9.87, 9.3] | -26.69 [-34.39, -18.11] | -29.74 [-39.04, -21.55] |
| Change 96 | 803.1 | 719.34 | 13.49 [3.9, 17.7] | -64.88 [-66.94, -61.89] | -65.38 [-68.69, -63.62] |
| Change and project 96 | 4334.31 | 4213.54 | 3.63 [-2.97, 10.4] | -29.78 [-32.74, -27.93] | -29.95 [-34.66, -21.92] |
| Partial window 1,024 | 18558.85 | 17484.9 | 2.17 [-3.96, 19.21] | 23.92 [8.9, 31.75] | 16.75 [13.04, 38.2] |
| Reflow 96 | 328875.02 | 309434.94 | 3.82 [-0.76, 13.97] | -5.59 [-10.11, 11.67] | 0.64 [-8.22, 5.95] |
| Reflow 1,024 | 91882.81 | 84169.31 | 1.23 [-8.02, 17.68] | -8.84 [-20.55, 2.25] | -15.02 [-24.01, -5.08] |
| Aligned reflow 1,024 | 93820.31 | 91231.75 | 3.67 [-9.77, 15.39] | -11.08 [-20.7, -0.87] | -16.58 [-24.8, -11.43] |

[observed] The warmed 96-run change and full projection comparisons
beat both prior and shipping storage. The metadata change alone was
13.49% slower at the median than indexed Rust, with a 7.45% repeat
band. The 1,024-run partial window was 23.92% slower at the median
than the prior overlay, with a 16.86% band. Both comparisons remain
open. No integrated reflow cleared the band against indexed Rust or
the prior overlay. Only the aligned long case did so against shipping.
The deterministic shaper revisited two lines per middle edit on the
long paragraph and fifteen on the shorter one. Moving the edit to
match nearby script retained the difference. Paragraph length alone
predicts little about the work reused.

[observed] Per 1,000 warmed 96-run metadata edits, both indexed versions
made zero heap allocations versus 15,000 for both older owners. Across
12 integrated edits, K used 24,762 allocation calls and 163,662 extra
peak bytes versus 24,942 and 196,430 on the prior overlay. For four
1,024-run edits it used 1,944 calls and 103,894 peak bytes versus 2,028
and 393,711. Starting live bytes increased from 2,191,388 to 2,207,964
in that case. Counts come from a separate Rust global allocator run.
They exclude the 1 KiB stack page and allocations outside that allocator.

[inferred] Keep the experiment and leave Rust in production. The main
gain comes from changing storage. The comparison with equivalent Rust
does not establish parity. Profile the two passes and partial projection
on real edit traces, including retained payloads and the cost of calls.
The explicit edit loan and named arguments read well. Repeated offsets,
wrapping arithmetic and row guards are harder to audit than Rust's
`chunks_exact`. Reuse the existing work on spans and result contracts
before adding syntax. This trial warrants no new language RFC.

## Balanced line selection

[observed] The optional `exact-text-balance` crate in Exact3
`4069962b88` selects a fixed number of lines by minimizing total
squared slack. The [experimental search](../examples/line_break/balance/balance.lsrk)
owns candidate enumeration, scoring, ties and reconstruction. The
[adapter](../examples/line_break/balance/search.rs.in) owns the budget,
measurement callbacks, storage and row transitions. It uses the same
public selector and supports the checkpointed and synchronous callers.
The [recipe](../examples/line_break/README.md#balanced-line-selection)
runs independently on shipping text or alongside the other K modules.
The combined build also needs the earlier glyph and script table edits
outside the engine. The isolated trial needs no other port.

[observed] Row k has N minus L possible endpoints for N opportunities
and L lines. The index pair (p,c) represents the line from k−1+p to k+c.
Before asking for widths, K spends at most the remaining share of a
256-transition charge. This includes unreachable starts. The adapter
finishes the page before advancing the search. Previous costs remain
immutable and distinct from mutable results. A strict comparison keeps
the first parent on equal cost. The shaper supplies f64 measurements.
The host passes Exact3's fit allowance. Overflow on an indivisible line
is permitted. An unreachable final cell returns the original greedy
breaks. Tables too large for the flat u32 loan use Rust.

### Review and revision of the search

[observed] [Astra](reviews/0038-balance128.astra.md),
[Fable](reviews/0038-balance128.fable.md) and
[Neon](reviews/0038-balance128.neon.md) independently reviewed the first
implementation, tests, Rust sources and timings. All recommended revision
and retaining production Rust. The 32-request version beat shipping on
dense search by 20.11% while losing to equally batched Rust by 8.43%.
It trailed shipping on sparse search by 12.15%. The panel highlighted
unreachable columns, persistent scratch, dropped jobs, the wide fallback,
ABI costs and possible drift in the duplicated tolerance. Fable also
identified variation between builds with the same search code.

[observed] The revision records the last column improved in each page
and combines these extents over a row. It omits the infinite tail of that
row on the next pass. It charges skipped positions arithmetically, even
when credit runs out inside a gap. Internal holes still require a
finiteness test. The same optimization runs in matched Rust. In the
exploratory sweep from 8 to 128 entries, 64 reached the best sparse time
and came within 1% of the best dense time in K. A synchronous search now
uses a local page. A suspended measurement saves it once and reuses it.

[observed] The first stack implementation lost the page on callback
unwind. After 116 replies a caught panic retried (1,2) in place of (3,7).
A Rust drop guard now preserves the cursor, requests and completed replies
on both suspension and unwind. The [tests](../examples/line_break/balance/parity.rs)
check this retry and its charges, every interruption position in a full
page, cancellation, 512 generated cases, large and empty inputs, the
adjacent floating values around the fit boundary at nine offers, and
63 paragraph configurations in synchronous and scheduled modes. A
65,536-by-65,536 table exercises real fallback dispatch for one paid
prefix. Completing that enormous table was outside this measurement.

[observed] Lean discharged all 26 portable safety sites. The ordinary
build omitted 26 checks and the forced build emitted all 26. The earlier
Tier 1 diagnostic reports two of three functions with no residuals.
The Lean result covers the portable no-allocation and no-trap claims
under entry assumptions. Functional postconditions are empty. The ABI,
effects of Rust callbacks, ownership, floating-point lowering, optimality
and replay equivalence remain outside this proof. Named loans and a
cursor result worked well. Packing two offsets and justifying reverse
index arithmetic took extra care. Explicit guards and indexing from the
row end let us use checked arithmetic in the planner. One wrapping sum
in reconstruction is immediately checked for wrap.

### Cost of balancing

[observed] In the Laser-Balance.84O4ZT evidence packet, use
`results/kept.txt`, `src/summary.py` and runs 4 through 6. The
earlier three builds lack the unwind fix. Three clean release builds
on the same M5 Ultra used the same Rust toolchain, K release C with
Lean, and the deterministic Exact3 shaper. For each build and job,
one warmup preceded 18 shuffled pairs, reversing execution order in
each pair. The ten jobs agree on untimed hashes of callback pairs,
width bits, charges, ends and paragraph outputs across eight builds per
round. Timed checksums also agree. The first five jobs exercise only
the search. Each of the last five calls the real selector. The last
includes preparation.

[observed] Times are medians in ns. Percentages are median paired
time changes, with negative values favoring K. Brackets give ordered
values 20 and 35 of 54. Require both beyond a band of at least 3%
and consistent direction in all three build medians. The band covers
the absolute endpoints for both duplicate processes and, on isolated
search, identical algorithms linked to different text engines. These
ranges summarize one host and workload. They do not model hardware
or input variation. Matched Rust uses the same adapter, page size,
prefix bound and flattened parent storage with inlining allowed.

| Work on stock text | K ns | Shipping ns | K vs shipping % | K vs matched Rust % | Band % |
| --- | ---: | ---: | ---: | ---: | ---: |
| tiny | 299.2 | 259.96 | 15.45 [13.13, 18.0] | 5.8 [3.6, 7.33] | 11.16 |
| dense | 5401.79 | 7507.29 | -27.73 [-28.13, -27.22] | 13.67 [13.41, 15.34] | 3 |
| sparse | 194496.88 | 195445.3 | -0.01 [-0.97, 0.61] | 18.67 [17.7, 19.79] | 3 |
| paused | 11339.84 | 11866.41 | -5.38 [-6.25, -4.24] | 12.8 [11.85, 13.61] | 3 |
| limit | 41.56 | 39.55 | 3.88 [1.79, 5.45] | 5.71 [3.22, 7.24] | 51.09 |
| heading | 4304.92 | 4564.64 | -5.85 [-6.62, -5.21] | 0.37 [-0.19, 0.78] | 3 |
| features | 268220.83 | 268707.3 | -0.38 [-0.61, 0.26] | 0.68 [0.24, 1.09] | 3 |
| scheduled | 273597.61 | 273361.61 | 0.08 [-0.66, 0.67] | 0.39 [-0.54, 0.79] | 3 |
| long | 1007430.56 | 1044602.42 | -3.53 [-3.82, -3.24] | 0.3 [0.0, 0.76] | 3 |
| whole | 274652.5 | 275774.59 | -0.21 [-0.69, 0.38] | 0.83 [0.36, 1.52] | 3 |

[observed] The Rust control exported behind the same generated C ABI
in a separate, non-inlined benchmark adapter took 8.06%, 9.11% and
6.07% longer than inlinable Rust on dense, sparse and paused searches.
K took a further 5.98%, 8.34% and 6.29% longer than the ABI control.
Separate builds and code layout can affect these estimates. The
crossing accounts for only part of the measured difference.

| Combined engine | K ns | K vs prior overlay % | K vs matched Rust % | K vs shipping % |
| --- | ---: | ---: | ---: | ---: |
| heading | 4969.79 | -2.94 [-3.68, -1.71] | 1.49 [0.8, 2.74] | 9.59 [8.43, 10.33] |
| features | 254958.16 | 0.34 [0.09, 0.73] | 1.23 [0.84, 1.73] | -5.2 [-5.64, -4.99] |
| scheduled | 264637.2 | 2.27 [1.97, 2.96] | 1.56 [1.23, 2.24] | -3.24 [-3.65, -2.47] |
| long | 873536.46 | -1.88 [-2.45, -1.15] | -1.09 [-1.71, -0.61] | -16.27 [-16.54, -15.88] |
| whole | 257268.34 | -0.29 [-0.81, 0.38] | 1.27 [0.54, 2.01] | -6.76 [-7.32, -6.34] |

[observed] No combined paragraph case cleared the band against the
previous K overlay or matched Rust. On the stock engine, headings
and long paragraphs improved relative to shipping. In combination
the heading lost 9.59% to shipping. A comparison against the whole
shipping engine includes all earlier ports. The apparent sparse win
before the unwind correction disappeared across the final builds.

[observed] The object shrank from 664 to 160 bytes. Shipping uses 152.
The 64-entry scratch takes another 1,032 bytes locally. Suspending a
measurement also retains a heap copy. Separate Rust global allocator
measurements exclude the stack. Sparse search used 160 calls across
20 jobs and a peak 9,104 bytes above baseline, versus 220 and 10,880
in shipping. Paused search used 640 calls over 80 jobs and 2,536 bytes
versus 720 and 2,384. Across 35 scheduled paragraphs the combined
engine used 129,710 calls and 18,500 bytes versus 129,780 and 17,672
with the previous selector. All measured loops returned to their
starting live bytes. See `results/run6/*.counts` for every workload.

[observed] At `4069962b88` the independent recipe passed all 15 tests.
At the combined recipe's `c412b1a326` pin, 434 tests passed including
four explicitly rerun Unicode suites. The remaining two streaming tests
and the walk benchmark passed separately, bringing the total to 437.
Both recipes built with `exact_core_no_std`. All eight comparison builds
also dropped 1,024 searches immediately after a callback consumed credit
and suspended. Every search returned to its initial live allocation
count in bytes. Peak growth was 3,424 bytes in the new implementations
and 3,312 in the original ones. See `results/logs/` for the full,
isolated, control and extra runs. The text tree is identical at both
pins. These counts cover the selected test suites in the recipe.

[inferred] Keep this port as an independent experiment. Retain shipping
Rust. Dense and paused search beat shipping but trail matched Rust.
Tiny searches regress, sparse search remains uncertain and the combined
engine has a heading regression. The 51% control band on the line-limit
shortcut makes the timer inconclusive there. A later optimization pass
should profile page planning separately from scoring and compare a
contiguous reduction that preserves the first winner with the same
floating-point operations. Also check smaller storage for suspended
paint calls. Defer a callback ABI, new syntax and compiler work until a
second use shows a shared need. The next independent port can proceed
with this evidence.

## Shape exclusions

[observed] The third independent port implements the two band queries
in Exact3 `layout/shapes` at `4069962b88`. The [K source](../examples/shape_exclusions/exclusions.lsrk)
projects square and rounded rectangles, circles, ellipses, mask runs
and polygon slabs. K clips and rounds exclusions outwards, applies wrap
policy, writes gaps in place and selects the next edge strictly above
the cursor. The [host](../examples/shape_exclusions/query.rs) owns the
public shape types, result storage, sorting, polygon slab partition,
i128 determinants, floating intersections and hypot. This remains a
mixed implementation. The [recipe](../examples/shape_exclusions/README.md#try-it)
uses a disposable archive and requires no other K ports.

[observed] Layout coordinates are finite signed integers in units of
1/64 px. K clamps before signed conversion, uses nonnegative truncation
for floor and explicit saturating ceil. Large radii use defined
modulo conversion to u32 via f64_to_js_i32. The two-limb comparison
finds the least q with (q ry)² ≥ rx² (ry² − d²) for d below ry.
For 32-bit inputs q ry, rx² and ry² − d² each fit 64 bits.
Products fit 128 bits. Splitting into base 2³² digits, a partial
product plus one carry of at most 2³² − 1 fits u64. The estimate
must pass an exact bracket test. Bisection needs at most 32 steps.
Margins on ellipses retain the Rust arc search order and stop rule.

[observed] Seventeen inline words include one reserved for the final
gap. The host hands K a disjoint output suffix. The next mask call
after growth starts at the first uncommitted run. The descriptor and
input bytes remain immutable. Word counts and the next offset are
checked before continuing. A short polygon write retries the slab
with a fresh loan. Oversize representations or the gap error sentinel
take the Rust path. No K call retains pointers. The port still depends
on Rust allocation, valid foreign entry and the platform FP state.

### Shape review and revision

[observed] Before implementation [Astra](reviews/0038-chord129.astra.md),
[Fable](reviews/0038-chord129.fable.md) and
[Neon](reviews/0038-chord129.neon.md) requested revisions. We kept the
original crossing order and first representative of each equal group,
distinguished the determinant from intersection rounding, checked
saturation and bounded row access and used an independent integer
reference. The new [square root RFC](0038.010-binary64-square-root.rfc.md#square-root)
pins the FP assumptions. A probe rejected the fallback to an ordinary
compiler builtin on Linux.

[observed] [Astra](reviews/0038-shapes129.astra.md),
[Fable](reviews/0038-shapes129.fable.md) and
[Neon](reviews/0038-shapes129.neon.md) reviewed the same first
implementation, measurements and revised draft independently. They
flagged full mask retries, control quality and shared polygon code.
The first mask batch took 42.2 µs versus shipping at 15.7 µs. The
revision scans opaque runs together, resumes after overflow and
skips rows that cannot contribute the next edge. Both implementations
specialize square corners. We removed a finite sentinel, guarded gap
failure, tested additional rounding inputs, emitted one compiler
feature check and inspected the full geometry assembly.

[observed] The first Rust control cast through u128 before multiplying.
K appeared 18% faster on integer ellipses. Narrowing the operands to u32
and widening the u64 pair product in Rust reversed this result. Compare
`results/trial.txt` and `results/kept.txt` in Laser-Exclusions.XZWate.
The revised control uses the same scratch, caller, resume protocol,
estimate, bracket, fallback and pruning. A further control disables Rust
kernel inlining. It still uses Rust calls and cannot isolate ABI cost.

### Exclusion evidence

[observed] Lean accepted all 115 portable safety sites in 30 functions.
A first skip after a run left an unproved increment. Removing that
redundant skip retained the bounds checks and the certificate. This
evidence covers neither geometry equivalence nor the linked machine
code. Normal and forced native builds each matched 1,075,658 integer
oracle cases. The [additional tests](../examples/shape_exclusions/parity.rs)
compare 30,000 individual shapes and 6,000 groups with the fallback,
exercise signed extremes and tied windings and check resumptions with
canaries. Because the fallback shares the polygon partition, we also
ran 8,192 thin-band queries with large, nearly coincident or repeated
edges and both fill rules against unmodified Rust. All seven executable
outputs matched byte for byte. See `src/polygons.rs` and `results/logs/v2-*.log`.

[observed] The generated C passed 5,688 additional mask comparisons in
each mode under AddressSanitizer and UndefinedBehaviorSanitizer. Each
call used a fresh output allocation which was freed before resuming.
See `src/loan.c`, `results/loan.log` and the bindings in `generated/`.
Compiler testing covered laser-ir, laser-pilot and laser-emit-c, 104
tests in all. The shape, balance and block suites plus the separate
hourly restart check passed 174 tests in isolation and 186 with the
line, cluster, style and balance overlays. Counts include three ordinary
tests repeated by a disposable copy of the block test file. The
standalone recipe ran the five new checks, seven original shape tests
and seven standard block checks. The usual ignored tests are excluded.

[observed] The ignored incremental layout comparison failed on seed 1
in the original seven builds. The hashes for both sides were identical
across builds. The first difference was SpaceId(11) versus SpaceId(0).
To see past this failure, a separate instrumented copy printed all four
trees for each of 128 seeds. Shipping, isolated K, previous overlays and
combined K agreed on all 512 corresponding hashes both before and after
revision. Within each build incremental disagreed with fresh on 3 seeds,
uncached on 128 and rehydrated on 13. See `results/contrast.txt`,
`src/trees.py` and `results/kept/*.trees`. This is a baseline failure.
We have not established which fields should agree. The original
assertions remain unchanged and the ignored comparison remains open.

### Cost of shape queries

[observed] The measurements below use two release builds of the revised
adapter and the same optimized K object on Apple arm64. Each job makes
16 band queries, 16 edge queries or one fresh layout with two floats,
a deterministic shaper and line readback. Block uses the existing
`tests/common/policies.rs` solver. Curves uses an additional experimental
policy with two ellipses. The latter measures integration and makes no
claim about current product usage. Every build matched unmodified Rust
on all dumped endpoints, next edges and line summaries. See `src/extra.in`,
`src/timing.py` and `results/run{3,4}.txt`.

[observed] Each build drops one warmup and runs 18 paired rounds in
random and reverse order. Negative percentages favor K. The first two
pairs below give the median change in each build against stock and
matched Rust. Brackets give the fifth and fourteenth ordered changes
for the second build against stock. The full files include both ranges,
medians by job, a duplicate-process band of at least 3%, forced checks,
a non-inlined Rust control and allocation counts. The ranges describe
within-run variation. They do not establish parity.

| Workload | K vs stock % | K vs matched % | Stock comparison range % | Peak bytes K / stock |
|---|---:|---:|---:|---:|
| Square | -31.1 / -30.1 | +24.7 / +27.7 | [-35.5, -26.5] | 16 / 64 |
| Rounded | +3.8 / +3.8 | -0.8 / -1.1 | [+2.6, +3.9] | 16 / 64 |
| Circle | -37.8 / -40.0 | +25.4 / +24.8 | [-41.1, -37.9] | 16 / 64 |
| Integer ellipse | -34.4 / -34.8 | +32.2 / +29.5 | [-36.1, -33.2] | 16 / 64 |
| Offset ellipse | +2.4 / +2.1 | +3.2 / +3.2 | [+1.9, +2.4] | 16 / 64 |
| Polygon | -3.7 / +0.6 | +0.2 / -0.8 | [-0.1, +2.6] | 1,664 / 1,024 |
| Mask | -9.6 / -9.6 | +3.3 / +2.8 | [-10.2, -9.2] | 536 / 512 |
| Alternating mask | -22.3 / -23.3 | +8.2 / +8.8 | [-23.7, -22.4] | 9,224 / 9,216 |
| 25 insets | -19.8 / -19.9 | +53.4 / +51.1 | [-20.8, -18.3] | 264 / 256 |
| Next edge | -86.8 / -87.3 | +66.9 / +65.1 | [-87.5, -86.9] | 0 / 0 |
| Block | -1.6 / -1.0 | -0.8 / -0.9 | [-1.9, +0.4] | 111,584 / 111,584 |
| Curves | -2.9 / -0.9 | -2.2 / -0.5 | [-2.9, -0.5] | 111,584 / 111,584 |
| Tied polygon | +4.8 / +6.8 | -1.5 / -2.1 | [+4.2, +8.6] | 1,216 / 800 |
| Combined block | +11.1 / +12.1 | +0.2 / -0.1 | [+10.2, +13.4] | 111,608 / 111,584 |
| Combined curves | +9.4 / +9.7 | +0.4 / -0.1 | [+8.1, +11.2] | 111,608 / 111,584 |

[observed] Peak counts are additional live Rust allocation requests
in bytes during each batch. They exclude the stack, allocator overhead
and process baseline. Block used 1,084 calls per job in isolation,
1,082 combined and 1,090 in stock. The instrumented runs ended with
zero net growth. Relative to the previous overlays with Rust shapes,
combining this port changed block by +0.52% and +0.02%, and curves by
+1.24% and −0.88%. All four comparisons remain open. The substantial
end-to-end gap with stock was already present in the other overlays.

### Exclusion decision

[inferred] Keep the experimental K implementation and the narrow
square root primitive. Retain Rust in Exact3. The initial mask
regression was actionable and the new scan reduces it substantially.
Revisit the extra polygon storage and repeated calls before drawing
conclusions about language speed. Profile the combined text path
first. A faster circle calculation cannot close a block gap already
present with Rust shapes.

[inferred] Named arguments help distinguish local coordinates.
Record loans let the caller keep control of storage. The host still
passes long positional argument lists, packs continuation state and
unwraps status values. Keep status handling for length and ABI checks.
Revisit generated argument records, explicit wide products and named
numeric conversions when another independent workload provides
evidence. Defer a new callback interface and automatic optimizer work.
The most promising next experiment within shapes is a batch of insets
on one loan, with identical Rust batching and the same cost accounting.

[inferred] These three examples can build separately and together on
a shared source pin. That supports a small parallel trial with disjoint
owners, a common integration build and one owner of compiler changes.
The experiment has not measured concurrent agent throughput or merge
cost. Require agreement on inputs and outputs before combining ports.
Keep recording baseline failures separately. Resolve the integration
gap and establish workload parity before any switch.

## Painting boxed text

[observed] The previous [three-port comparison](#shape-exclusions)
lost 11–12% to shipping Rust on two block layout workloads. In
Laser-Layout.P3MSuT, `results/map.txt` isolates the earlier line
overlay with Rust graphemes, styles, balance and shapes. It reproduces
a +11.1% time difference with floats and +10.6% with curved exclusions.
Sampling pointed to repeated paint steps. A separate instrumented run
counted 2,384 line wrapper results on the 400-character block, including
400 placement and 369 glyph emission calls, each with one input. A box
member ends the placement window for the ancestor walk.

[inferred] Keep two changes in the experimental Rust host.
[Slots](../examples/line_break/slot_glyphs.rs.in) hold one glyph inline,
promote on a second, reserve for a bulk append and retain vector capacity
when clearing trimmed text for a possible hyphen. The pending iterator
loans a prefix to K, then advances after the loan ends. Exhaustion
publishes the gap on its own step. [Dispatch](../examples/line_break/painting.patch)
inlines the shared step into line and width callers. The scheduler,
generated bindings and K source stay the same. No new syntax or proof
rule is warranted. This saving is available to Rust too.

### Painter review and revision

[observed] [Astra](reviews/0038-paint130.astra.md),
[Fable](reviews/0038-paint130.fable.md) and
[Neon](reviews/0038-paint130.neon.md) independently reviewed the
same draft, alternatives and measurements. They challenged the Rust
comparison, storage lifetime, duplicate code, single-element path and
suspension tests. The revised representation uses standard iterator
traits. Keeping the owning vector iterator preserves its drop behavior.
The [tests](../examples/line_break/cells_tests.rs.in) compare the
batched and scalar steps, force a vector on the reference side and
discard both painters at every cut for 0, 1, 2, 3, 16 and 17 glyphs.
The emission tests check advance bits, source, placements, pen and gap.
The storage tests exercise every split through 40 glyphs and capacity
reuse. This exercises cancellation paths without proving release timing.

[observed] A fresh [line build](../examples/line_break/README.md)
at its documented pin passed 437 tests including 45 CoreText cases
and the four complete Unicode files. Three other ignored cases remain
outside that run. All 37 painter tests also passed with forced line
checks. The verifier accepted 976 of 976 portable line sites and
reported 170 of 180 functions verified. This covers neither host
ownership nor the linked binary. The wider build at `4069962b88`
passed debug and release text units, release text, balance, shapes
and block suites, an explicit bounded cancellation and restart test
and the text and balance no-std build. That run preceded the additional
cut test and removal of an unused production import. Relevant text
sources and the shaper interface match across the pins.

[observed] On arm64, a slot grew from 152 to 160 bytes. Phase stayed
200 bytes and PaintJob 1,056. Linked benchmark code grew from 1,660,056
to 1,662,360 bytes with Rust shapes. With K shapes it grew from
1,674,008 to 1,676,312. The extra hint on the batch wrapper added
256 bytes over the single step hint. With inline storage, block
instructions per job were 2.85M with no hint, 2.86M with the batch
hint only, 2.64M with the step hint only and 2.66M with both. These
are three-launch medians including process setup amortized across
each batch. The call to K remains. The count does not measure cache
misses.

[inferred] Withdraw the separate one-row placement path. Its incremental
range crossed zero on all nine jobs in `results/wide2pairs.txt`. Keep
the [public inlining deferral](0035.002-native-boundary.rfc.md#opt-in-bitcode-archives).
ThinLTO alone removed one of five target calls and gave no consistent
time gain. Marking generated wrappers and bodies eliminated the direct
calls but still lost on curves and tiny text in the broad comparison
with similarly linked Rust. The diagnostic used existing hinted libraries
through aliases. It did not isolate the wrapper from the body. No edited
generated code ships with the example.

### Integrated painter measurements

[observed] Exact3 `4069962b88`, native release on one Apple M5 Ultra
host with the deterministic test shaper. Each job constructs a fresh
tree, runs layout, reads line summaries and drops the job. Separate
runs compare canonical fragment trees and line summaries and measure
Rust allocator calls including reallocations and peak additional
requested bytes. The timed checksum is a weaker guard. The final
comparison includes the style, grapheme, balance and shape overlays
with line layout. The tuned Rust control uses the same slot storage
and forces its own paint step inline. It retains the Rust algorithms.

[observed] After warmup each of 18 paired rounds randomly orders
the jobs and arms, then reverses arm order. Compare per-round means
of the two directions. The table reports medians and ordered values
5 and 14, descriptive ranges only. A directional result requires both
bounds beyond the greater of 3% and the duplicate line baseline's
absolute bounds, with matching signs in each six-round group. Two
short runs overlapped builds. Two more had substantial host noise.
The longer run below used the same binaries and eight times the work
per batch. All runs are retained in `results/comparisons.txt`.
Negative differences favor the revised port. Counts compare the
previous and revised combined port per job.

| Workload | µs | vs prior % | vs shipping Rust % | vs tuned Rust % | Calls | Peak bytes |
|---|---:|---:|---:|---:|---:|---:|
| Floats | 131.8 | -8.4 [-10.9, -4.9] † | -1.2 [-5.9, +1.1] | +7.5 [+3.5, +13.2] † | 1,082 → 713 | 111,608 → 111,608 |
| Curves | 139.1 | -8.0 [-9.8, -6.0] † | +0.5 [-2.8, +3.9] | +5.0 [+3.8, +8.7] | 1,082 → 713 | 111,608 → 111,608 |
| Direct | 56.9 | -3.2 [-5.6, +0.7] | -13.0 [-15.6, -11.7] † | -14.7 [-19.9, -13.2] † | 181 → 181 | 65,080 → 65,080 |
| Mixed directions | 203.9 | -3.4 [-6.3, -0.4] | +2.5 [-2.2, +4.7] | +7.5 [+6.2, +10.9] † | 1,635 → 1,321 | 158,710 → 158,630 |
| Balance | 26.7 | -4.6 [-9.3, +0.6] | +2.6 [-0.7, +11.5] | +9.6 [+5.2, +14.2] | 303 → 257 | 36,880 → 36,880 |
| Tiny | 6.4 | -4.3 [-9.3, -1.4] | +8.7 [+1.6, +14.1] | +9.7 [+6.1, +11.5] | 145 → 142 | 23,166 → 23,166 |
| Budget one | 84.5 | -9.2 [-10.6, -7.0] † | -3.6 [-8.1, -0.7] | +5.4 [+0.6, +7.9] | 919 → 775 | 79,156 → 79,100 |
| Long | 502.8 | -11.7 [-13.8, -7.1] † | -5.0 [-6.0, -3.7] † | +4.9 [+3.6, +7.1] † | 2,952 → 920 | 409,604 → 407,028 |
| Nested | 129.5 | -7.7 [-11.1, -4.5] † | -6.0 [-10.2, -4.1] † | -1.2 [-5.2, +5.2] | 1,036 → 755 | 123,868 → 123,316 |

† Cleared the timing rule within this run. Other comparisons remain open.

[observed] Two pairs of host rebuilds after touching the painter took
3.79 and 3.64 seconds for the prior release text crate, 5.37 and
4.10 seconds for the revision. Rebuilding the dependent example took
8.31–8.66 more seconds. These Cargo numbers on a busy machine exclude
K compilation and do not measure an all-K edit cycle.

### Painter decision

[inferred] Keep the two host changes in the port. On the longer
batches they improve five workloads over the previous combined port.
Against shipping Rust the combined port clears the timing rule on
direct, long and nested text. Only direct clears it against tuned Rust.
Floats, mixed directions and long text lose to the tuned control.
The shorter runs have wider variation, and some flip sign. Leave Rust
in production. A single architecture and a synthetic shaper are
insufficient to generalize to app text or hardware font fallback.

[inferred] The next text experiment should reduce the number of K
calls at box boundaries. Test several cells with the same ancestor
path in a single loan. Preserve the order of box publication, work
charges and cancellation at every cut. Give Rust the same batching
opportunity and time a real shaper. The fact that one adapter explains
most of a combined regression argues for one person or agent measuring
the combined build while separate agents work on disjoint modules.
This trial does not establish how many simultaneous ports we can sustain.

## Shared box runs

[observed] In the [previous painter](#painting-boxed-text), an inline
box ended a visual window. With the same 400-character float paragraph,
one fresh combined job returned through 2,384 line wrappers, including
400 placements, 369 glyph emissions and 400 box walks. After this pass
the counts are 1,678, 63, zero and 400. For 2,080 characters they are
7,717, 296, zero and 2,080, down from 11,533, 2,080, 2,032 and 2,080.
These are separate counter builds. The timed binaries omit counters.

[observed] The [K loop](../examples/line_break/cells.lsrk.in) outputs
the unrounded endpoints for each row, independently of the rounded
glyph origin. A glyphless box also requires defined bounds. The
[host](../examples/line_break/cells.rs.in) uses up to eight consecutive
cells with the same innermost line member. Every complete singleton
costs one placement, its full ancestor count, one glyph and a separate
exhaustion step. K computes the rounded advance and next gap while it
still has the row. A path deeper than eight, an incomplete credit, a
text range, an atomic or a different glyph count uses the resumable
tail. An unboxed prefix can still have a boxed tail. The loans end
before Rust publishes any fragments. K still traverses each path.

### Review of shared box runs

[observed] [Astra](reviews/0038-run131.astra.md),
[Fable](reviews/0038-run131.fable.md) and
[Neon](reviews/0038-run131.neon.md) independently recommended revision.
They called out partial publication, ancestry work, the lifetime of
singleton vectors, malformed inputs, scratch size and weak controls.
The [revision](../examples/line_break/shared_boxes.patch) counts
ancestors as they are observed. An intermediate version accumulated
depth in the slot. Exact3's duplicate-observation test caught it
charging three ancestors on a two-deep path. Now the observation
cursor owns the running count and only publishes it at the root.
Saturation can only disable the fast path. A repeated step restores
depth along with the old cursor.

[observed] The private publishing phase prevents resuming after an
interrupted window. During a walk the interrupted-member sentinel
serves the same purpose. A reused glyph buffer remains live through
the push. In an instrumented build, interruption after adjacency
mutation, before taking storage, before the push and after the push
on each of eight rows caused a subsequent poll to fail. Dropping
the job drained the same number of releases in all 32 cases.
This tests observable cleanup, without proving every drop.

[observed] The [cut tests](../examples/line_break/boxes_steps.rs.in)
compare 1,728 combinations of input, depth and first credit with
single stepping. They compare phase payloads, membership adjacency,
fragments, source, pen, gap, charges, alignment lookups and final
lines. They cover depths 1, 2, 4, 7, 8 and 9, RTL, selection extensions,
snapped edges, reused vectors, spills and culled boxes. Separate cases
cross sibling boxes, test unboxed prefixes and compare the retirement
queue on abandonment at 100 cuts. New output lengths and undefined
box endpoints are checked separately. The step comparison shares
publication logic. Shipping Rust is an independent integrated oracle.

[observed] The [recipe](../examples/line_break/README.md#try-it) on
`c412b1a326` passed 441 tests including CoreText and all four full Unicode
files, with three unrelated ignored cases outside the run. The new
private placement signature requires rebuilding the generated bindings.
Lean accepted all 978 checked sites in the portable line module and
reported 170 of 180 functions verified. This does not prove geometry,
the Rust scheduler, mutable contents or native execution. The final
combined test build at `4069962b88` used identical line K, emitted C,
bindings, painter and painter tests. Both default and forced line
checks passed 325 release and 326 debug text unit tests.

### Box run costs

[observed] Laser-BoxRuns.bjC8CC includes the input, revisions, raw
runs and replay. The cross-check uses optimized Arm64 binaries on one
Apple M5 Ultra. A 160-byte slot, 200-byte phase and 1,056-byte painter
retain their previous sizes. Linked benchmark text grew from 1,676,632
to 1,678,424 bytes. The two new columns occupy 128 bytes. Linked
prologues reserve 2,352 bytes for the old poll and 2,240 for the new
poll plus 832 in its new box visitor. These static frame sizes are
not whole-program stack peaks. The Rust controls have smaller poll
frames. See `results/stack.txt`.

[observed] Compare the revised combined port with the previous combined
port, shipping Rust, Rust with the same inline glyph storage and forced
step inlining, and the identical mixed port with just the new placement
kernel written inline in Rust. The last comparison isolates that kernel
and its boundary. It is not an all-Rust system. The separate Rust loop
control merely continues through successive emit steps. Another arm
disables boxed batching while retaining the new ABI and scheduler.
Complete jobs include fresh tree construction, layout, deterministic
shaping, readback and destruction. Separate canonical tree dumps
include line summaries. Memory counters include Rust reallocations.

[observed] The final run uses five times the short batch sizes after
one warmup. Each of 18 rounds shuffles jobs and arms, then reverses
arm order. Values are median percentage changes in paired mean time.
The interval against tuned Rust shows ordered changes 5 and 14.
A mark requires both bounds beyond the duplicate-process noise band
of at least 3% and matching signs in all three groups of six rounds.
Negative favors the revision. The final three rows vary only width
and per-poll credit relative to the narrow case. These descriptive
ranges on a shared machine cannot establish parity for a noisy tie.

| Job | µs | Previous % | Stock % | Tuned Rust % | Rust window % | Calls / peak B |
|---|---:|---:|---:|---:|---:|---:|
| Floats | 143.9 | -7.5 | -4.2 | +4.9 [-2.0, +10.6] | +2.5 | 713 / 111,608 |
| Curves | 155.1 | -3.6 | -1.8 | +5.4 [+1.6, +9.9] | +1.8 | 713 / 111,608 |
| Direct | 64.1 | -0.6 | -8.8 † | -6.5 [-12.9, -1.6] | +0.2 | 181 / 65,080 |
| Mixed directions | 217.9 | -7.3 | -3.8 | +3.2 [-2.7, +5.7] | -1.4 | 1,321 / 158,630 |
| Balance | 28.4 | -5.4 | +0.2 | +3.9 [+0.6, +8.2] | +0.1 | 257 / 36,880 |
| Tiny | 7.1 | -2.3 | +8.3 | +10.2 [+3.9, +15.4] | -3.5 | 142 / 23,166 |
| 69 px / 1 | 101.4 | -3.0 | +1.2 | +7.1 [-0.6, +12.5] | +3.8 | 775 / 79,100 |
| Long | 520.1 | -8.3 | -7.4 | -1.0 [-3.8, +2.4] | +1.5 | 920 / 407,028 |
| Nested | 151.4 | -5.3 | -11.6 † | -6.7 [-11.8, -3.9] | -1.3 | 755 / 123,316 |
| 69 px / 64 | 93.2 | -6.5 | +0.5 | +6.7 [-2.0, +11.8] | +1.7 | 775 / 79,100 |
| 240 px / 1 | 67.1 | -6.0 | -3.3 | +7.6 [-1.1, +16.7] | +2.0 | 354 / 60,716 |
| 240 px / 64 | 67.1 | -4.3 | -1.9 | +7.9 [+1.6, +9.6] | +3.4 | 354 / 60,716 |

† Cleared the directional rule in this run. Other comparisons remain open.

The larger repeat keeps 12 times the short batch sizes and drops the
diagnostic arms. It uses the same binaries with a fresh randomized
ordering. The repeat was added after inspecting the first run.

| Workload | vs prior % | vs stock % | vs tuned Rust % |
|---|---:|---:|---:|
| Floats | -4.2 [-9.7, +1.6] | -3.8 [-5.3, +1.6] | +9.1 [+4.2, +14.8] |
| Curves | -2.7 [-9.2, +2.1] | -2.3 [-5.9, +0.9] | +7.7 [+2.6, +9.8] |
| Direct | -0.1 [-2.3, +2.1] | -7.5 [-9.0, -4.3] | -4.3 [-8.0, -1.1] |
| Mixed directions | -3.6 [-7.8, +1.1] | +0.0 [-2.7, +6.6] | +4.7 [-0.0, +7.7] |
| Balance | -2.9 [-6.1, +4.2] | -1.9 [-6.2, +5.4] | +4.4 [-0.8, +13.7] |
| Tiny | -3.4 [-9.3, -0.5] | +6.3 [-4.7, +11.1] | +7.2 [-0.0, +11.4] |
| 69 px / 1 | -1.0 [-4.4, +4.9] | +2.4 [-1.1, +8.2] | +9.3 [+6.1, +13.9] |
| Long | -8.7 [-11.6, -6.9] † | -7.6 [-9.8, -4.2] | +2.2 [-4.4, +7.2] |
| Nested | -5.5 [-9.8, +1.0] | -11.0 [-14.3, -8.3] † | -4.4 [-8.3, +1.1] |
| 69 px / 64 | -3.8 [-6.6, +0.4] | +3.8 [-6.0, +7.8] | +6.8 [+5.1, +10.4] |
| 240 px / 1 | -4.7 [-6.7, -0.2] | -2.4 [-5.8, +0.9] | +9.2 [+2.8, +12.4] |
| 240 px / 64 | -7.5 [-10.7, -3.4] | -4.8 [-8.7, +0.5] | +4.0 [+1.8, +8.1] |

[observed] In the ten-arm run, the paired improvement over the same
build with boxed batching disabled cleared the rule on floats (8.8%),
long text (11.2%) and 240 px with budget 64 (8.3%). This isolates
batching from the geometry and scheduler changes. No comparison with
the inlined Rust window cleared the rule. Direct text makes no use of
the new boxed grouping. A win over stock there is inherited. Rust
allocator calls and peak live bytes matched exactly across the previous,
revised, batching-disabled and Rust window versions for every workload.
The new version retired 5.9% fewer instructions than the previous port
on floats, 7.8% fewer on long text and 3.4% fewer on nested text. The
differences from the Rust window were within 0.5% on those three jobs.
Instruction counts are medians of three process launches including
amortized startup. They cannot establish elapsed-time parity.

[observed] The separate poll instrument compared 31 traces per arm
on eight cases. All return kinds and spent credits matched stock on
every step, including 300 narrow and 154 wide steps at budget one.
For the narrow case the sampled 99th percentile went from 5.71 to
6.04 µs, and for wide from 6.50 to 6.88 µs. This clock brackets each
step. It excludes delivery and tree construction and affects very
short polls. It does not establish a tail-latency improvement.

[observed] The release text, balance, shapes and block suites, the
bounded cancellation and restart test, full Unicode and no-std
text and balance build passed. This does not cover every ignored
case or performance with the real CoreText shaper. The shared
packet and the first comparison preceded the depth and publication
changes. The final checked artifact is a local experiment.

### Shared box decision

[observed] In the longer repeat, long text cleared the rule against
the previous port (8.7% less time) and nested text against shipping
Rust (11.0% less). Nested text also cleared against shipping Rust in
the first run. No comparison against tuned Rust cleared in either
run. On floats K took a median 4.9% and 9.1% more time than tuned
Rust in the two runs. Small budgets remain a weak point. At a budget
of one even a single boxed glyph needs more credit than the caller
has supplied. Grouping cannot help that step.

[inferred] Keep batching in the experimental port. Leave Rust in
production. The paired switch and instruction counts support the
change for longer runs. They do not justify a general speed claim.
Measure actual shaping and the stack cost of nested calls before a
replacement decision. Profile the 400 remaining walks on the float
case. If they matter, try sharing only the immutable ancestor path.
Recompute adjacency for every cell in visual order. Require the same
credit, cleanup and intermediate observations at every pause, and
give the matched Rust control the same opportunity.

[inferred] Writing the math in K was straightforward. Tracking five
mutable output slices, their length checks, the integer flags crossing
the ABI and the invalid result by hand was the awkward part. Look for
another independent example before proposing a language change. Try
grouping equal-length outputs and naming the validity state with the
existing types first. A useful abstraction must retain distinct loans,
express which outputs are initialized and avoid extra copies or stack
growth. No new syntax or compiler change follows from this trial.
