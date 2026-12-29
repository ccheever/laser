# LLP 0064 panel review — Astra 6.3

**Reviewer:** Astra 6.3 (`gpt-6.3-astra`), OpenAI Codex CLI, max reasoning effort, a new read-only session in an empty folder. It had not seen its own two earlier reviews
**Date:** 2026-12-21, 21:34 to 21:54 local time
**Redactions:** None in the review. In what it was sent, personal names, link targets to local files, the "Related" lines and LLP 0064's own Review section were removed.
**Method:** One pass. Every seat got the same message and saw no other seat's answer. It had the two documents, ten example programs and the saved results, and no access to the repository.
**Outcome:** It chose **B**, stage 1 with a change, 89 out of 100. LLP 0064's [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

What every seat was sent, SHA-256

- LLP 0064 as sent · `136950bbb639e2f06cb9761e7689c794983a9b98f50aed188f1657d4c8cea5bc`
- LLP 0063 as sent · `5ee031253ae897330eb2f90f8d240144c610a6e17e461f57772706fc03ccec34`
- The programs and results as sent · `2c85b4798d0eb496a8df913bb49cf6181df166ff497fa219598e9777f3871986`
- The request · `2a3ff2f2d283699a23eb0354f8c83c017a40e0e53bde9efbbe81a5d2558eeb41`
- All of it, as one message · `1f3a39b18d70188fde1898f557169128a836486c8648edd18d8612a33936ed5c`

The programs were `apply.rs`, `in_place.rs`, `apply_fast.rs`, `law.rs`,
`locked.rs`, `locked_fast.rs`, `locked_bits.rs` and `save.rs` from
`examples/q/tour/`, `value.rs` and `value_wrong.rs` from `examples/q/typed/`,
and `examples/q/replay.txt`.

The request, in full

> You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
> commands, or edit files. Read only. Everything you need is in this message, so do
> not look for other files.
>
> The project is an experimental systems language and its tools. The people who
> write code in it are mostly AI agents. Earlier versions are called K, O and P.
> Document 1 is a draft design for a different direction, called Q. Document 2 is
> the evidence it builds on. Document 3 holds the example programs and the saved
> results that the other two refer to. Links to local files were removed, and so
> was a section of document 1 about earlier reviews, so that you judge for
> yourself. The design was written by an AI, Claude Opus 5.6. The other reviewers
> get exactly this message and you will not see their answers.
>
> The decision is whether to run stage 1, which would use sixty AI authors. The
> options are:
>
> - A. Run stage 1 as written.
> - B. Run stage 1 with a change. Say what the smallest worthwhile change is.
> - C. Do not run it. Put the two questions into typed P, without its refusals.
> - D. Do not run it. Build only the random comparison of two versions.
> - E. Do not run it. Keep developing P as it is.
> - F. Something else. Say what.
>
> <document number="1" title="LLP 0064, Laser Q, draft RFC">
> (LLP 0064)
> </document>
>
> <document number="2" title="LLP 0063, what Laser O and Laser P taught us, research">
> (LLP 0063)
> </document>
>
> <document number="3" title="Example programs and saved results">
> (the files listed above)
> </document>
>
> Report only fundamental issues: wrong problem, wrong approach, a load-bearing
> assumption that does not hold, a materially simpler design, a constraint that
> breaks it. At most five, most serious first. For each: the issue, why it is
> fundamental, and what you would do instead. Give a concrete case where you can.
>
> Look hard at three things. Does the evidence in document 2 support the choices
> in document 1? Can stage 1 tell its five groups apart, and would it end the idea
> if the idea deserves to end? Is a stronger alternative missing, or treated
> unfairly?
>
> Do not report nitpicks, naming, edge cases, or details that implementation will
> surface. If you have no fundamental concerns, say so. That is a useful answer.
>
> Finish with three short answers:
>
> 1. Which option would you choose, A to F, and with what confidence from 0 to 100?
> 2. What result would change your mind?
> 3. What is the most valuable thing here that the draft undersells?
>
> Skip praise, wording and formatting. If you are unsure of something, say so.

The unabridged review follows.

---

## 1. Stage 1 can manufacture a win for proofs

The judge tasks favor provable correct rewrites, deliberately elusive bugs and proofs available immediately. In the extreme, an author who accepts `same` and rejects everything else scores perfectly. That author has recreated P’s refusals.

The draft supplies its own counterexample. `locked_bits` is correct and gets `open`. How often authors encounter such programs, and what they do with them, could determine the entire result.

**The smallest worthwhile change** is to select the primary tasks before trying the prover. Restrict them to types both readers support, include correct rewrites that remain `open`, and deliver results when they actually arrive. Keep the precomputed judge tasks as a separate experiment measuring the best case. A win there alone should never advance Q.

## 2. The evidence supports having an independent answer more strongly than it supports equivalence checking

Consider changing `apply` to implement the locking rule. With slot zero initially zero and edits `[1]`, both `locked` and `locked_fast` differ from the original in exactly the intended way. Q can stop at that first difference in both cases. The bug on `[0, 0]` emerges when somebody supplies the correct new interpretation.

Several of document 2’s strongest results depended on somebody doing precisely that work. The cost of obtaining the second answer is missing from the experiment.

I would distinguish preservation tasks from rule changes. For the latter, give every arm the same independently written reference or charge for producing it. Include compiled, value-directed random comparison and shrinking in the baseline. That deserves particular attention given the 68/68 and 24/24 results.

## 3. The decision rules can select a product that loses to current P

Suppose all arms make equally few mistakes, with narrow timing intervals.

| Arm | Seconds |
|---|---:|
| A | 50 |
| B | 35 |
| C | 60 |
| D | 50 |
| E | 25 |

Proofs earn their place in Rust. Rust beats both versions of advisory P. Q advances even though existing P with the shared runs is substantially faster than Q.

E needs to participate in the final comparison. I would also preserve P’s mandatory safety and order guarantees while testing whether inconclusive proofs should become advisory. Sixteen refused drafts passing hidden tests is useful evidence. The order checker catching all 26 planted commit faults is useful counterevidence against a general policy of removing enforcement.

## 4. The proposed stopping rule confuses insufficient information with a negative result

The number of independent decisions per author is unspecified. If each author makes one decision and the underlying error rate is 10%, even doubling to 24 authors gives expected error counts of 2.4 versus 1.2 for the proposed halving. A single additional mistake can also veto a substantial timing gain.

Use repeated matched tasks, account for variation across authors and tasks, and report bad merges separately from rejected correct changes. Predeclare the comparisons and handling of the second look. An inconclusive result can justify stopping expenditure while leaving the research question open.

## Three answers

1. **B, 89/100.** Keep the five groups. Make independently selected tasks with actual proof latency decisive.
2. **What would change my mind?** I would choose D if sufficiently precise comparisons in both languages excluded worthwhile gains over directed random comparison, even on behavior-preserving work.
3. **Most undersold:** Property transfer through equivalence. The two-loop `apply` inherits a law and freedom from failed checks that the prototype cannot establish directly on it. Reusing one verified reference across many optimizations may be the strongest economic case for proof.
