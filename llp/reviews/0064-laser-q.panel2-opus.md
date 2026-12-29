# LLP 0064 second panel review — Opus 5.6

> **Changed on 2026-12-29, before publication:** the name of a private project is replaced by [our SQL database]. Nothing else is changed.

**Reviewer:** Claude Opus 5.6 (`claude-opus-5-6`), Claude CLI, xhigh reasoning effort, a new session with no tools in an empty folder. **The same model designed Q and did the count**, so this seat is the least independent of the three
**Date:** 2026-12-22, 04:03 to 04:04 local time
**Redactions:** None in the review. In what it was sent, personal names, reviewers' names, link targets to local files, the "Related" lines, LLP 0064's own Review section and the author's recommendation were removed.
**Method:** One pass, on a new question: what to do with Q after stage 1. Every seat got the same message and saw no other seat's answer. It had the two documents, the rules of the count and its printed numbers, and no access to the repository, the edits or the saved sessions.
**Outcome:** It chose **B**, 80 out of 100. LLP 0064's [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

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

I have five concerns. The first and third bear most on the choice. I am the same model as the author (Opus 5.6), so count my agreement with these documents as weak evidence.

## Issues

**1. Stage 1 measured whether strong agents break refactorings, not whether proofs are worth having.**
- **Why it is fundamental:** With no wrong edits, every detector scores zero and the first gate has no value. "Going on takes both rows", so the fixed rule does not license A.
- **The second gate is weaker than "exactly 40%" suggests.** It is 38% on edits new to the prover and 15% on [our SQL database] storage. Only 21 of 78 commands (27%) had every edit proved, and that figure decides whether anyone can skip reading a diff.
- **What went untested:** a proof's distinct value is shipping a fast version that nobody has read, or attempting one that nobody would otherwise risk. A sample of edits already made cannot show edits that were never tried.
- **Instead:** if proofs are revisited, go straight to a small version of stage 4. Have agents generate many fast versions of one hot function. Count those that pass the runs but are wrong, and those that are proved.

**2. The zero is believable for pure, local P edits, but not as a statement about behavior-preserving changes.**
- **Two near misses sit outside it.** The Bun shortcut "with the same result" changed `RegExp.$1`. The shared recovery sync looks like an optimization meant to keep the same guarantee, but it is labelled as meant to change something.
- **Selection favors easy edits.** Requiring the same function name in the same file drops splits, merges, moves and replacement by a new function.
- **Settlement is weakest where the mistakes were.** 21 edits rest on two readers alone, and most unreadable edits reach the disk. The rules promised runs 100 times as long, or "not settled". The edits got 60 seconds, and the report says "not settled: 0".
- **Four dropped syncs were judged harmless without naming a disk**, although the text says the answer depends on the disk. Check whether the shared-sync edit is among them. If it is, the claim that the zero also holds by the second reader's labels is false.
- **Clustering matters.** By session the upper limit is 28.5%, which the prose omits.
- **Instead:** report zero wrong among the edits a tool could settle, list the 21 as not settled, and name the two near misses beside them.

**3. The runs missed more than the text admits.**
- **The evidence:** the two breakdowns of harmless differences do not match.

| Reason | All tools | Runs |
| --- | ---: | ---: |
| Page with unsorted keys | 4 | 2 |
| Memory left after a refusal | 2 | 1 |

- **What follows:** the other categories reconcile, so the runs appear to have missed 3 of 25 differences that another tool showed. That is 12%, with an interval of roughly 3 to 31%. This is my inference from the printed categories.
- **Among edits meant to change something**, the runs also showed nothing for four that accept more inputs and one that adds a check. Having a reason not to show a difference is not the same as having none.
- **Why it is fundamental:** 68 of the 210 rest on runs plus readers, and option B rests on runs. An edit that accidentally loosens a validity check could land in "no difference found".
- **The limit of this point:** the three misses were judged harmless, so this does not rescue proofs.
- **Instead:** publish the cross-table of tools, say which tool found the three, and add damaged and newly accepted inputs to the runs.

**4. The twelve mistakes justify one bounded step, not a new direction.**
- **Why it is fundamental:** they have no denominator, come from a few days, and concentrate on durable storage. Reviewers found six, which may reflect where reviewers were pointed.
- **Coverage is thin.** Several are in the host or its concurrency, such as the locked writer and the commit confirmed before readers can see it. A harsher disk under `steps` and `state` would not obviously reach those. It is shown to catch the first row, and P's crash trial already catches the second.
- **A harsher disk can also refuse right programs**, which is the fault the research holds against checkers.
- **Instead:** replant all twelve and see which ones the explorer catches before committing further. Give each disk a name and a stated basis.
- **Decide one case now:** the repaired SQL engine still fails when an interrupted write ruins its block. Either that disk is declared unsupported or the engine needs a fix.

**5. The split between "Q" and "failures" is partly false, and it hides Q's best case.**
- **Why it is fundamental:** the text says no older version shows these mistakes. For the shared sync one did. Under the harshest disk the kept version passes and the shared one fails.
- **What the explorer really is:** Q's first question, asked by running, with device replies and crashes as inputs. Q's own table lists recovery as a use that was never tried.
- **Instead:** extend the existing comparison and crash trial to take device replies as inputs, rather than starting a separate line of work. This needs no solver.

## Short answers

**1. Which option?** B, with confidence 80. I am surer about stopping proofs (about 85) than about failures being the best next subject (about 55). I would amend B in two ways: make the disk work a bounded test against all twelve mistakes, and keep the frozen prototype as a test oracle for P. D is poor value, because even if weaker agents make more wrong edits, runs would probably catch most of them.

**2. What would change my mind?**
- **Towards C:** one of the three differences the runs missed turns out to be reachable by a real caller. Another would be a set of generated fast versions where several wrong ones pass strong runs and the prover rejects them, while it proves a useful share of the right ones.
- **Away from failures as the next subject:** the harsher disk catches only the shared sync out of the twelve.

**3. What is undersold?** Q found P giving a wrong answer. P accepted a `fold` inside an `if` and returned 7 where the text says 0. It came to light because a second, independent reading of P disagreed with the compiled program. For a language that sells proofs, that matters more than the 40%. It is a single case, and the reader may have earned the credit rather than the solver. I would keep that reader running against P's compiler on real edits, whatever happens to Q.
