# LLP 0064 design review — Astra 6.3

**Reviewer:** Astra 6.3 (`gpt-6.3-astra`), OpenAI Codex CLI, xhigh reasoning effort, no conversation history
**Date:** 2026-12-21
**Redactions:** None in the review. In what it was sent, personal names, link targets to local files and the "Related" line were removed.
**Method:** One pass, read-only, on private copies of LLP 0064 and LLP 0063. It did not see the prototype's code or the repository. The session ran to its end.
**Outcome:** LLP 0064 was revised afterwards. Its [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

What it was sent, SHA-256

- LLP 0064 as sent · `cc9c2d24ff91505c68c7ee2e609a5029631bded2398da896b7307362e359ff3c`
- LLP 0063 as sent · `32bd03c44e93f33b44c7dfc33739ac4750397c1cca4260b25149d4d4b9a6f815`
- The request · `e2b6155d53ec40bb47ed7f22babbed7f2dd6b44befe1e20aaa75b5f3aa97e268`

The request, in full

> Review the draft design in Q.md. LESSONS.md holds the evidence it builds on. Links were removed, so judge what is written. Both files are in this folder. Read them fully, and write nothing to disk.
>
> The project is an experimental systems language and its tools. The people who write code in it are mostly AI agents. Several earlier versions exist, called K, O and P. This draft proposes a different direction, called Q. The owner will decide whether to run its first stage.
>
> I want the most serious problems, not a balanced view. Give at most five, worst first. For each one say which claim or decision it is about, why it fails with a concrete case, and what you would do instead. Test the reasoning: does the evidence support the conclusion, is anything claimed that cannot work as described, does a rule for black boxes, effects or promises let a wrong "same" through, would the stop rules really stop it, is the first stage able to tell the two arms apart, and is a stronger alternative missing or treated unfairly.
>
> Then answer three questions in a sentence or two each.
> 1. Would you run stage 1 as written? If not, what is the smallest change that would make its result worth having?
> 2. Which alternative would you choose, and what evidence would change your mind?
> 3. What is the most useful thing here that the draft undersells?
>
> Skip praise, wording and formatting. If you are unsure of something, say so.

The numbers after "Q" and "LESSONS" are lines in the two documents as
sent, and no longer match. The unabridged review follows.

---

## Five problems, worst first

### 1. The opening example contradicts a claimed proof

**Q 46–59, 117–135, 180, 255–257.** On a 64-bit target, give `apply` a slice containing `u32::MAX` valid edits followed by one invalid edit. The expression `i as u32 + 1` overflows. Q explicitly keeps overflow checks on.

Both implementations can legitimately be `same` because both panic. But `refused_changes_nothing` also panics on that input, so it cannot be equivalent to `true` under the definition in LESSONS 334–336.

I cannot tell whether the prototype silently bounds lengths, ignores failures when proving laws, or returned a false verdict. Resolve that before trusting its results. Use `usize` for the position and retain the original as a regression case. Require the checker to establish the initial relation, preservation and all exits, including failures. An added entry `assert!` must be checked against the old input domain. Assuming both versions’ promises would hide a newly rejected caller.

### 2. The black-box and effect rules lose observable behavior

**Q 269–281, 295–338.** Consider two implementations that both call an opaque `read()` twice. One returns the first reply and the other returns the second. The calls and their order agree. Treating identical arguments as giving identical results proves a false `same` when the device replies 0 then 1. Rust signatures alone cannot identify that hidden state.

The batch rule has a more direct hole. A write followed by a sync and a sync followed by a write have the same request set and potentially different durable states. Unordered replies do not establish interchangeable requests.

Even the ticket example proves too little. After `Unsure`, retain the `Hold`, reserve another `Space` and write the same record again. No moved value was reused.

Model opaque effects as state transitions with a fresh reply per matched occurrence. Preserve request identity, multiplicity and order unless independence is proved. Give outstanding logical operations an identity that governs retries. Return `open` when those conditions cannot be established.

### 3. Stage 1 could discard the idea without testing its distinctive benefit

**Q 195–200, 499–512. LESSONS 141–147, 347–365, 375–389.** Guided random comparison already found all 68 observed regressions and all 24 in October. The 144 rule changes needed zero solver questions. Merges currently use execution alone. Meanwhile, the parser proof took 285 seconds.

A trial could therefore finish with almost nobody receiving a useful `same` before deciding. A tie would tell us little about the value of having one. Twelve pairs also offer little evidence about rare mistakes.

Randomize access to the proof verdict while holding runs, inputs, shrinking and diagnostics constant. Include held-out correct rewrites that the prototype can prove and plausible faulty alternatives. Measure what agents do after receiving a verdict, including redundant work avoided and wrong submissions. Record how often a proof arrived in time. Predeclare a worthwhile improvement and an inconclusive outcome.

### 4. The stop rules permit known failures

**Q 511–554.** Suppose stage 2 reaches two of 100 edits, answers both and produces one wrong `same` on the hidden changes. It fails the continuation criteria but escapes the explicit stop rule. The intermediate policy permits retaining it. Conversely, a corpus dominated by detectable behavior changes could meet the answer target with almost no successful proofs.

Stage 4 also permits missing four known database faults because P’s order contracts missed them too (LESSONS 116–117, 298–301). Stage 5 permits losing on every measured productivity and correctness outcome provided no application-specific trusted code was added.

Make a false universal verdict an overriding stop for the affected checker until repaired and independently retested. Measure useful proofs over **all** sampled edits separately from differences found by running. Require the combined effect checks to catch all known faults and accept clean controls. Give stage 5 an actual performance and correctness threshold.

### 5. The evidence does not select Rust over the strongest alternative

**Q 464–492. LESSONS 92–105, 159–181, 202–223, 345–351.** The draft compares Q with P retaining the very refusal policy Q proposes to remove. Subtracting refusal time brought the earlier medians to 45.0 and 44.8 seconds. That subtraction is an imperfect counterfactual, but it makes the missing experiment obvious.

Typed P subsequently removed 45% of handwritten subscripts and 73% of proof hints. The prototype already compared 164 P pairs. Yet the alternatives omit **typed P with optional equivalence checking**, retaining its order contracts, checked lowering where available and safe runtime fallbacks for unresolved obligations.

Run that comparison on matched changes before choosing a language. Also give both arms the rules-only generators that produced the strongest author-time results. Otherwise the experiment risks optimizing the cost of writing code that could have been eliminated.

## Three answers

**1. Would I run stage 1 as written?** No. The smallest useful change is to randomize disclosure of an independently checked `same` on matched, proof-capable tasks with identical differential testing, and measure whether it changes agents’ decisions. Treat twelve pairs as a pilot.

**2. Which alternative would I choose?** Keep typed P and Rust, build a shared differential comparison tool, and add optional proofs where they earn their cost. I would switch to Rust-first Q if it won a matched author trial against that combination on unfamiliar real edits while preserving the effect guarantees.

**3. What is most undersold?** Using two independent agents’ disagreement to turn an ambiguous brief into a concrete decision and a permanent regression example. October’s smaller witnesses in 22 of 24 cases give that idea an empirical starting point even if universal proof never pays for itself.
