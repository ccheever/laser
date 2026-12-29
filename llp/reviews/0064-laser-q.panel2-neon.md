# LLP 0064 second panel review — Neon

> **Changed on 2026-12-29, before publication:** the name of a private project is replaced by [our SQL database]. Nothing else is changed.

**Reviewer:** Neon (`google/gemini-4-neon` through OpenRouter), xhigh reasoning effort, a new session in an empty folder
**Date:** 2026-12-22, 04:03 to 04:09 local time
**Redactions:** None in the review. In what it was sent, personal names, reviewers' names, link targets to local files, the "Related" lines, LLP 0064's own Review section and the author's recommendation were removed.
**Method:** One pass, on a new question: what to do with Q after stage 1. Every seat got the same message and saw no other seat's answer. It had the two documents, the rules of the count and its printed numbers, and no access to the repository, the edits or the saved sessions.
**Outcome:** It chose **F**, which it calls a reshaped version of B, 75 out of 100. LLP 0064's [Review](../0064-laser-q.rfc.md#review) section says what changed. This review does not accept the Draft.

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

### Fundamental Issues

#### 1. Stage 1 tests proofs on the wrong question and sidesteps Q’s strongest case
- **The issue:** Stage 1’s go/stop gate evaluates equivalence proofs as a *bug-finder on routine refactors* ("wrong edits that runs miss in 10 s"). Document 1 already shows runs win that job: compiled random/guided runs caught 68/68 line-break mutants and 24/24 seeded regressions in LLP 0006.003. When routine edits yield zero caught bugs, Row 1 becomes `0/0` (undefined) and Document 2 concludes proofs "had nothing to add." That misses the actual economic case for Q’s `same` verdict, which Document 2 mentions in passing and never tests: **shipping aggressive, unreviewed AI optimizations against a readable `plain` reference** (inheriting its laws automatically), and **eliminating human/agent diff review** on an AI-authored codebase.
- **Why it is fundamental:** You cannot measure the value of a proof harness by counting falls while cautious agents do mechanical syntax migrations. In Stage 1, only **1 of 210** edits was purely labeled `faster` (with 27 mixed `faster, shorter or for P's checker`). Deciding to kill or keep proofs from Stage 1 answers whether strong agents break routine migrations (mostly no), not whether `same` proofs unlock faster algorithms/layouts that agents otherwise won't risk or humans would otherwise have to audit.
- **What to do instead:** Stop using "bugs missed by runs on routine edits" as the criterion for proofs. Judge proofs strictly against their real value proposition: a narrow optimization test (Stage 4’s core idea, e.g., Exact3’s line-breaker or one hot kernel with a `plain` twin) asking whether agents with `same` ship measurably faster unreviewed code than agents with runs alone.

#### 2. Neither the `0/210` wrong rate nor the `40%` proof rate is believable as a general result
- **The issue:** Both headline numbers are artifacts of a narrow, skewed sample and porous settlement rules:
  - *Sample skew and tiny independent N:* 179/210 edits (85%) are in [our SQL database], 138/210 (66%) in [our SQL database]’s SQL engine, and **137/210 (65%)** are one mechanical, type-checked syntax migration (`typed records, slices and try`). Another ~33–40 are pure annotations (`14 promises only`), header/form tweaks, or micro-patches to appease P’s checker. They span just 4 days, 78 commands (95% upper bound: 4.6% wrong), and **11 sessions** (upper bound: **28.5%**).
  - *Porous settlement and selection:* **21 edits (10%)**—disproportionately disk/storage code, where real bugs concentrate—could not be run or proved by any tool and were declared right solely by two LLMs reading diffs. **68 edits (32%)** rested on runs capped at 60 s (not the preregistered 1,000 s) plus two LLM readers. **24 edits** actually showed differences and were manually explained away—including ~16 dismissed on unverified caller/file-open preconditions (bad tags, unsorted keys, damaged tables) and 2 dismissed as memory left behind after a refusal (the exact bug class in LLP 0064’s opening `apply` example). Meanwhile, the same-file/same-name filter excludes structural rewrites that split, merge, or rewrite functions, 134/210 edits touched functions the author had already audited (77 used to mend the prover), one edit (`pair`) was relabeled after runs differed, and a real optimization bug in the 12-mistake table (Bun’s shortcut breaking `RegExp.$1`) fell outside the sample because it hid in an unmodeled host side effect.
  - *Inflated proof rate:* The prototype barely cleared its 40% threshold (`84/210`; 38% on functions new to it) only because [our SQL database] SQL’s syntax migration proved at **48% (66/138)**. Outside `typed records, slices and try`, the proof rate drops to **26% (19/73)**; outside SQL it is **25% (18/72)**; across storage/persistence (`[our SQL database] storage`, `10M rows`, `checkpoint`, `file`, `store`) it collapses to **12.5% (6/48)**; and only **21/78 commands (27%)** had every edit proved.
- **Why it is fundamental:** Option B treats `0/210` as proof that refactorings don’t fail, while Option A/C treats `40%` as proof that the engine reaches real edits. Both conclusions rest on an unrepresentative benchmark that simultaneously suppressed error risk and inflated proof coverage.
- **What to do instead:** Do not base a permanent language decision on these numbers, and do not simply repeat the same passive count (Option D) on another four days of syntax tweaks. Any future benchmark must separate mechanical migrations from behavioral-preserving optimizations/rewrites, prohibit clearing unrunnable code by LLM inspection alone, and measure completion at the *commit/boundary* level rather than per-function.

#### 3. Even for Q’s strongest case, the prover hits three load-bearing architectural walls
- **The issue:** If the payoff of `same` is shipping unreviewed optimizations or removing diff review, Q’s current engine breaks on three constraints:
  1. *Soundness TCB:* Shipping unreviewed code requires near-zero false `same` verdicts. Yet the prototype has already had **40+ wrong `same`s** (~25 from Rust MIR text, 3 from misreading "small" P), all five external attack sessions were cut short before a clean pass, nothing independently checks the Python engine, recipes, or solver answers, and both P and nightly `rustc_public` are moving targets.
  2. *Expressiveness on actual optimizations:* Lockstep one-step alignment leaves **early exits, loop fusion, counting down, 2-at-a-time strides, multiplication, bitmask summaries (even the locked 1-bit-per-slot `apply` example in LLP 0064), SIMD/machine intrinsics, and disk/heap code** `open` or `not read` (60/2,661 functions, or 2.3%, in Laser’s Rust). A single 118-line parser took **473 s** and **10,092 solver queries**, and another run hit **36.7 GB RAM**.
  3. *Wrong comparison granularity:* Comparing private functions in isolation gave runs a **100% false-positive rate (24/24)** on the 210 harmless edits (unreachable tags, unsorted pages, co-changed callers, ignored error buffers) and caused 5/5 false alarms from the prover on [our SQL database] SQL. The right unit is the **module/API boundary** (and multi-call conversations for streaming code), where call depth and state blow up even further against the prover’s 100 ms Stage 3 target.
- **Why it is fundamental:** Advancing to Stage 3 (Option A) or embedding the prover into P now (Option C) invests in an engine that is currently too unsound to trust without review, too narrow to prove the optimizations that actually beat Rust, and aimed at the wrong granularity.
- **What to do instead:** Keep the prover out of P and out of Stage 3 for now. Move differential execution to the **API/module and multi-call conversation boundary** (where compiled runs have no soundness TCB and scale to real programs). If proofs are ever pursued for hot kernels, build the small independent certificate checker *first*, require a clean external audit, and scope it strictly to pure kernels with `plain` specs rather than general code.

#### 4. The 12 mistakes do not justify pivoting the whole roadmap to "post-failure write/sync assumptions"
- **The issue:** Document 1 and Option B extrapolate from 12 mistakes in 4 days to propose focusing next on "what a program may still assume after a write, a sync or a call has failed." Look at `count.py`: **30 of 36 behavioral-change edits (83%)** during those 4 days were in `[our SQL database], storage`—a crash-recoverable database engine. Naturally, bugs from building a storage engine involve syncs, pages, and recovery. Even within those 12, only **3** are strictly post-failure write/sync/cancellation assumptions (shared last sync, second sync after failed sync, cancelled I/O leaving writer locked). The broader pattern across 10+ of the 12 is **new code violating unmodeled host, environment, or protocol contracts**: 16 KiB host page aliasing, stale cached page mask, unwiped freed leaves, redo bit-pair colliding with torn-write markers, host skipping equal writes, old-reader format incompatibility, reader visibility vs. commit confirmation, and JS `RegExp.$1` side effects.
- **Why it is fundamental:** Adding the 167-line harsher disk explorer to P’s `file crash` is an obvious, cheap tactical win—but elevating N=12 single-domain bugs into the project’s next major verification thesis confuses a storage-engine workload with a universal language problem. Notice too that even the repaired SQL engine failed the corrupted-interrupted-block disk because its design assumed a different disk contract: the real missing piece is *explicit, configurable environment/fault contracts* for new code, not one hardcoded harsher disk.
- **What to do instead:** Immediately land configurable, named fault models (including rollback-on-failed-sync and block-corruption-on-torn-write) in P’s `file crash`. Do not narrow the broader verification agenda solely to failed writes; attack the real pattern—unmodeled host/spec assumptions in new code—via executable environment models and multi-agent/oracle differential testing.

#### 5. Q bundles three independent bets together, while ducking the unresolved P-vs-Rust split
- **The issue:** The proposal and options A–E package three separable mechanisms as one project:
  1. **Non-blocking verification ("remarking P"):** Turning unproved bounds into runtime checks + remarks while keeping order contracts blocking. In trials, refusals were the *entire* time gap against Rust (26/26 refused drafts were right; removing refusal time moved P’s median from 74.3 s to 45.0 s vs. Rust’s 44.8 s), and 4 days of real work still hit 89 refusals (median 1 min, 75th percentile 4.2 min). This needs **no equivalence prover** and **no new language**.
  2. **Compiled, trace-seeded differential execution + shrinking:** High reach, zero soundness TCB, works in both P and Rust, and addresses what agents already do by hand (13 messages across 6 sessions spending 1.5–4 min writing ad-hoc harnesses).
  3. **Unbounded equivalence proving (`same`/`never`):** High complexity, unproven ROI, breaches the scope fence (SMT/SAT solver).
  Separately, Document 2 pivots Q from Rust to typed P purely because the Python prototype reads 85/127 [our SQL database] P functions vs. 60/2,661 in Laser’s Rust—an implementation artifact of the prototype, even as Document 1 shows P’s syntax has converged halfway to Rust while adding trusted translation steps and failing to clear its predeclared speed win over Rust.
- **Why it is fundamental:** Bundling these three causes Option B to discard "remarking P" and better boundary differential tooling alongside the prover, while Options A and C smuggle an unproven prover into a moving compiler (P) whose notation advantage over Rust is still unproven.
- **What to do instead:** Unbundle them cleanly. Ship the cheap, language-independent wins inside P (and reusable for Rust where applicable): test remarking P vs. blocking P in a small, targeted trial; upgrade differential runs to module/conversation boundaries and new-code oracles; keep the prover separate and dormant unless a narrow optimization pilot proves its worth.

---

### Final Answers

1. **Option and confidence:** **F** (a reshaped version of B), with **75/100** confidence.
   - *Specifically:* Stop Q as its own language/tool and do not integrate the prover into P now. Immediately add configurable, named fault models (the 167-line explorer’s harsher disk modes) to P’s `file crash` as a tactical win, without over-pivoting the entire roadmap to failed-write semantics. Upgrade P’s differential run comparison from private functions (24/24 false alarms) to **module/API boundaries, multi-call stateful conversations, and new-code two-agent/oracle checks**. Run a small, decoupled test of **remarking P vs. blocking P** (bounds as runtime checks + remarks, order contracts still errors). Keep equivalence proofs on ice unless and until a narrow `plain`-vs-`fast` optimization pilot (with a small, independently audited checker built first) proves agents ship faster unreviewed code than Rust.
   - *Uncertainty:* Confidence is 75 rather than higher because I have not seen the raw edits or refusals, and if [our SQL database] storage durability is currently the project's single top operational priority, Option B’s narrower focus is practically reasonable even if its statistical rationale is weak.

2. **What result would change my mind:**
   - *Toward C (bringing the prover into P):* Both (a) a controlled optimization trial (e.g., Exact3 line-breaking or a [our SQL database] hot path against a `plain` spec) showing agents with `same` ship code that clears the predeclared speed win over Rust (or catch >5–10% of subtle wrong optimizations missed by boundary differential runs), *and* (b) a small, independent certificate checker passing a complete, uncut external adversarial audit with zero wrong `same`s while proving ≥50% of real *optimization* commits at module boundaries.
   - *Toward pure B (pivoting the roadmap to failed writes/syncs):* Bug data from 2–3 non-storage applications showing post-failure partial-effect state—not just domain-specific database durability—is the dominant source of escaped bugs there too.

3. **Most valuable thing the documents undersell:**
   - **Differential execution as a general *specification, host-contract, and compiler* oracle for *new* code—not just an old-vs-new refactoring check.** Ten of the 12 real mistakes were in new code where `old` vs. `new` cannot help, yet three zero-proof applications of the exact same compiled differential-run machinery are buried as side notes and dropped from the stages/options: (1) pitting two independent implementations or an implementation against a small executable model/second reading of an ambiguous spec to expose unmodeled host/protocol assumptions before they ship; (2) automating trace-seeded, multi-call boundary harnesses (replacing the 1.5–4 min ad-hoc harnesses agents wrote 13 times across 6 sessions and catching refill/Nth-call bugs); and (3) continuously cross-checking P’s own rapidly growing compiler and trusted translation steps (which already caught P’s silent `fold`-in-`if` miscompilation and three reader bugs).
