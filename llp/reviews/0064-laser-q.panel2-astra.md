# LLP 0064 second panel review — Astra 6.3

**Reviewer:** Astra 6.3 (`gpt-6.3-astra`), Codex CLI, max reasoning effort, read-only sandbox, a new session in an empty folder
**Date:** 2026-12-22, 04:03 to 04:06 local time
**Redactions:** None in the review. In what it was sent, personal names, reviewers' names, link targets to local files, the "Related" lines, LLP 0064's own Review section and the author's recommendation were removed.
**Method:** One pass, on a new question: what to do with Q after stage 1. Every seat got the same message and saw no other seat's answer. It had the two documents, the rules of the count and its printed numbers, and no access to the repository, the edits or the saved sessions.
**Outcome:** It chose **B**, 88 out of 100. LLP 0064's [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

What every seat was sent, SHA-256

- LLP 0063 as sent · `f2c8a84b3c29a48b7cbe20770076890df08189fce5c839ce3adfb9a025bb8edd`
- LLP 0064 as sent · `debf87510a270ff28069a4facedf27063ad690163e562d75f0bd27aebd83b9cc`
- The rules and the numbers as sent · `afcdf7b0dcd956447f7f0c7e01e640902b45341179531746e735ba38f7628f6f`
- The request · `58cf04c16982ba4b49c97ebb3081196b16bd9973c0b8f81e086d07cb4f74c129`
- All of it, as one message · `8d9adbc7cab9695a3040678fb7c0df74c866e495024a01159fa2d84bf8995231`

The documents are those of commit `7aed27d42d`.

The request, in full

> You are one reviewer on a panel. Do not spawn agents, clone anything, run remote
> commands, or edit files. Read only. Everything you need is in this message, so do
> not look for other files.
>
> The project is an experimental systems language and its tools. The people who
> write code in it are mostly AI agents. Its working version is called P. P proves
> bounds and ranges, and refuses a program when it cannot. Earlier versions are
> called K and O. Q is a design for a different direction. It asks two questions
> about ordinary code: does every caller still get the same answer, and can any
> input make this stop? It runs both versions first. If the runs show no
> difference, it tries to prove that there is none.
>
> The first stage of Q has now been done. It took 210 real edits to P programs that
> were meant to change nothing, and looked for wrong ones. Document 1 is the
> research, with the result under "What real edits get wrong". Document 2 is the
> design, with its stages and the limits that were fixed before the count. Document
> 3 has the rules of the count and its numbers.
>
> All of this was written by an AI, Claude Opus 5.6, which also designed Q and did
> the count. Its recommendation was taken out, and so was a section about earlier
> reviews of the design, so that you judge for yourself. Links to local files were
> removed, and reviewers named in the documents are not named here. The other
> reviewers on this panel get exactly this message, and you will not see their
> answers.
>
> The decision is what to do with Q now. The options are:
>
> - A. Build Q as a language or a tool of its own, and go on to stage 3 with proofs.
> - B. Stop Q as something of its own. Keep the comparison by runs, which P already
>   has as a command. Look next at what a program may still assume after a write, a
>   sync or a call has failed, and start with a harsher simulated disk in P's crash
>   trial. Proofs wait until somebody wants to ship a faster version that nobody has
>   read.
> - C. Put the prover into P, beside the comparison by runs, and develop it there.
> - D. Do not decide yet. First repeat the count on harder material, such as weaker
>   agents, other applications or larger rewrites.
> - E. Go on to stage 2, the trial with authors.
> - F. Something else. Say what.
>
> <document number="1" title="LLP 0063, what Laser O and Laser P taught us, research">
> (LLP 0063)
> </document>
>
> <document number="2" title="LLP 0064, Laser Q, draft RFC">
> (LLP 0064)
> </document>
>
> <document number="3" title="The rules of the count, and what it printed">
> (the rules and what `count.py` printed)
> </document>
>
> Report only fundamental issues: wrong problem, wrong approach, a load-bearing
> assumption that does not hold, a materially simpler design, a constraint that
> breaks it. At most five, most serious first. For each: the issue, why it is
> fundamental, and what you would do instead. Give a concrete case where you can.
>
> Look hard at four things. Is the zero believable, or could the way the edits were
> picked, labelled or settled have hidden wrong ones? Does it answer whether proofs
> are worth having, or some other question? Do the twelve mistakes support looking
> at failures next, or are they too few and too much of one kind? Is the strongest
> case for Q missing, or treated unfairly?
>
> Do not report nitpicks, naming, edge cases, or details that implementation will
> surface. If you have no fundamental concerns, say so. That is a useful answer.
>
> Finish with three short answers:
>
> 1. Which option would you choose, A to F, and with what confidence from 0 to 100?
> 2. What result would change your mind?
> 3. What is the most valuable thing here that the documents undersell?
>
> Skip praise, wording and formatting. If you are unsure of something, say so.

The unabridged review follows.

---

## 1. The stage 1 gate could approve a prover that finds no additional mistakes

Suppose runs miss 11 of 100 wrong edits, all involving disk operations the prover cannot read. The prover establishes equality for 40% of correct edits. Both thresholds pass. The prover has prevented zero mistakes.

In the actual sample, the first fraction is undefined. Neither its continuation nor its stopping threshold was met.

I would measure independently confirmed mistakes caught **only by adding proofs**, against runs given the same computing budget. Measure the value of certifying correct changes separately. These are different reasons to build a prover.

## 2. I believe the zero as a count of discovered mistakes. The upper bounds are much less convincing

The predominance of mechanical rewrites, the examination of subsequent repairs and the second reader's judgments make zero plausible.

But the method of establishing correctness depends on the tools being evaluated. Of 210 edits, 84 rest on the prototype's own proofs, 68 on runs that received substantially less than the planned search budget plus two readers, and 21 on readers alone. The 95% bounds assume reliable detection and independent observations. Neither is established.

The most revealing cases are the differences dismissed because callers discard the output after refusal. That is precisely the kind of difference that makes the RFC's opening `apply` example wrong. Whether it matters depends on the caller's obligations.

I would independently audit the dismissed differences against explicit caller guarantees and retain an unresolved category. I would not commission another general census. Even with zero misses, establishing a miss rate below 5% under the stated interval convention requires 72 independent **wrong** edits.

## 3. The failure experiment justifies the next investment, even if the twelve mistakes are unrepresentative

The twelve mistakes are too concentrated in storage and too dependent on what reviewers happened to investigate to establish a general distribution of errors.

The stronger evidence is the controlled experiment. A known bad recovery passed 29,076 trials. Each additional fault in isolation still let it pass. Their combination exposed it and distinguished it from the retained implementation.

There is a deeper problem with Q's proposed `Unsure` remedy. Looking at a record after a failed sync can establish that it is visible while revealing nothing about whether it will survive a crash. The second lost-commit example illustrates why that distinction matters.

I would extend P's crash trial with explicit device guarantees, repeated failures during recovery, and an independent account of which acknowledged and uncertain operations may survive. Keep the fault profiles separate. The repaired SQL engine's failure under a harsher disk may identify a deployment requirement rather than a defect.

## 4. Q's strongest economic case is barely tested by the sample

Proof could change **which programs agents attempt to write**. Agents who must justify every optimization themselves will select relatively conservative transformations. Measuring their historical mistakes tells us little about what they could achieve with inexpensive certification.

The most promising arrangement is one reviewed plain implementation carrying its laws across many independently generated fast implementations. Runs and benchmarks discard most candidates. Proof is spent on the promising survivors. Even fairly narrow proof coverage could pay handsomely there.

Conversely, 84 proved functions amount to only 21 of 78 commands with every edit proved. The current evidence offers little reason to expect widespread elimination of review.

I would preserve the prototype and Exact3 experiment for a direct test of this proposition when a real optimization effort arises. That experiment should measure what ships under equal total budgets, including validation and review.

## Three short answers

1. **B, 88/100.** Keep the comparison in P and pursue failure semantics next. The opportunity cost decides this for me.
2. **What would change my mind?** A controlled optimization trial in which independently checked proofs let agents ship materially faster implementations than runs and ordinary review permit under the same budget. I would then favor C.
3. **Most undersold result?** The `fold` disagreement. An independent account of program meaning exposed a compiler defect. Preserve that independence even if a future prover consumes P's checked lowering. Agreement between tools sharing the same mistake is cheap.
