# LLP 0008 improvement loop — Grok directional review, pass 2

**Reviewer family:** Grok (xAI)
**Provider / runtime:** Grok CLI; `grok -p -m grok-4.7 --reasoning-effort xhigh --permission-mode dontAsk` (second attempt; the first, in plan mode, exited on a shell command a headless session could not approve and produced no review)
**Reported model:** grok-4.7
**Date:** 2026-10-23 (Pacific); started 2026-10-23T09:46:37Z, finished 2026-10-23T09:54:33Z
**Redacted:** no; final response preserved in full
**Method:** cli-runner; mutually blind; pass 2 on the revised RFC; tool prompts auto-denied in the repository at a15993497a9fc7a97539515190dc60b0b5f4b8d2
**Runner exit:** 0
**Launch PID:** not recorded (foreground child of a harness-tracked background shell)
**Input SHA-256:** `789e51bf6d37c2b3966886edd00aad87def81766586a492c3cf24d9600a09662`
**Response SHA-256:** `2594eaf85d75ba942a7f6fe330b6db298d0b06c184f65c096e5e0cff0753a5b1`

[observed] Independent second-pass review of the [frozen packet](0008-improvement-loop.panel2-input.md): LLP 0008 as revised after pass 1, with read access to the corpus and the pass-1 reviews. The seat did not see the other pass-2 responses. The response below is unabridged and advisory; it ratifies nothing.

---

I'll read the revised RFC against the sequencing decisions, stop conditions, and the first-pass reviews, and report only if the direction itself is unsound.The revised direction has two fundamental problems. Both sit in the success rule, so a competent run that follows the text will steer on the wrong evidence.

**1. The adoption rule cannot accept the work that moves Laser toward the six targets.**

Adoption requires a targeted metric to move toward the incumbents on a reference task, and only that movement decides adoption (§3.9, §6.1). The reference set is the four v0.1a slices, growing by at most one program per retrospective. A build ends under that same rule and is pushed or reverted (§4). Capability evidence is kept apart from the score.

The work rungs 2–10 exist to do — objects, generics, cursors, async, fallible allocation, leases — is what a database, TigerBeetle, a game simulation, and a compiler are blocked on. Landing it grows the size vector and usually the compile-time ratio, and it does not move the subscription client, the key encoder, or the data module. Those three already run. `examples/subscription/client.lsr` is 340 lines, the key encoder 122, the data module 107. A flat reference ratio is the expected result of a successful build. The retrospective then sees three rungs with no reference-ratio improvement and is required to change the process (§9.5).

§4 also says a build succeeds when the next program gets written. That contradicts the adoption sentence. The summary resolves the contradiction in favor of the reference ratio. Followed literally, the builds that approach the six targets fail adoption and are reverted. Followed charitably, they can be kept only by naming a regression, and they still never count as improvement, so the process-change rule fires anyway.

Keep the four slices as a regression suite: a regression there is reverted or explicitly accepted. Count a win on any program whose spec and incumbent arm are frozen and which is re-run unchanged across the toolchain change. Adopt a build when the program it was meant to unblock now runs and its withheld fixtures pass. Re-run, every rung, only the regression suite.

**2. The statistic that drives adoption, the stop, and the retrospective does not measure the language.**

Change-task authoring is the primary signal, three trials, and it decides adoption when it moves. On these artifacts it will not move for reasons this corpus already measured. The learnability pilot ran 124 trials and hit a ceiling on small tasks. The prior-art repair study's apparent effect, across 24 sessions, was a grader artifact. Three trials cannot establish a band under an effect of that size. The machine this RFC cites was at load average 35–96 while the numbers were taken, so authoring wall-clock also moves with the box.

§3.3 then compares those examples with the real exact2 and snapback4 modules. One side is a teaching program written by the compiler's authors to the implemented subset. The other is a production module the models have already seen. Completion and wall time on that pair track familiarity and artifact size. §1.2's recommendation to stop and invest in incumbent tooling reads those two numbers directly. The friction classifier never enters that sentence. The designed outcome of a stored view, a span index (`E_VIEW_STORED` in LLP 0001.018 §7.2), can also be scored as the index-plumbing symptom, because the §7.0 copy budget that gives "over budget" a denominator was never produced.

That is the error signal for every keep, revert, stop, and process rewrite. Flat or backward ratios are what it produces while the language is still the v0 subset. The first retrospective is required to treat that as a failed process or as a reason to stop. The written loop therefore does not survive as itself for ten rungs.

Calibrate before any authoring ratio can adopt or revert anything: one frozen change, one model, an unchanged toolchain, enough trials to publish the noise band. Until a later effect clears that band, authoring stays in the diary. Fire the second stop only on matched programs — both arms written to one frozen spec, or both the real module behind the same tests — and only after the Rust-shaped slice runs on native. Fix the §7.0 budget before the first stop is allowed to call a representation index plumbing.

These are the only fundamental concerns. The cadence split, withheld fixtures, the size vector, and rungs 0–2 as the v0.1a plan are sound.

**Confidence: 58** that this loop, run competently for ten rungs as written, leaves Laser measurably closer to the six targets than ten further iterations of the kind LLP 0007 records. The build cadence and the forced parser slice are real work that ad hoc iteration has been deferring, which keeps this near even odds. It stays below the first pass's "about 80 if the findings are adopted" because the adoption sentence and the stop read a statistic that does not move when the language gets more capable.
