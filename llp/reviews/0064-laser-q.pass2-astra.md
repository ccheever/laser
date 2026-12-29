# LLP 0064 design review, pass 2 — Astra 6.3

**Reviewer:** Astra 6.3 (`gpt-6.3-astra`), OpenAI Codex CLI, xhigh reasoning effort, a new session that was given its [first review](0064-laser-q.astra.md)
**Date:** 2026-12-21
**Redactions:** None in the review. In what it was sent, personal names, link targets to local files and the "Related" line were removed.
**Method:** One pass, read-only, on private copies of LLP 0064 and LLP 0063 as revised after the first review. It did not see the prototype's code or the repository. The session ran to its end.
**Outcome:** LLP 0064 was revised again. Its [Review](../0064-laser-q.rfc.md#review) section says what changed. Nobody has reviewed that last revision. This review does not accept the Draft.

What it was sent, SHA-256

- LLP 0064 as sent · `9876e913ae313263c89210aa2c6dad9a70b96441763eee243faf4372094275cb`
- LLP 0063 as sent · `6a1aac28e67433c44248049838b947aacd58b9921367084376dc2429f9a46fb1`
- The request · `e5619acf82a3c762eaffc71498a36676e224513fcc6f9605432ceee792b413d7`

The request, in full

> You reviewed an earlier draft of this design. Your review is in REVIEW1.md. Q.md is the revised design and LESSONS.md is the evidence behind it, also revised. Links were removed. Read all three fully, and write nothing to disk.
>
> The project is an experimental systems language and its tools. The people who write code in it are mostly AI agents. The owner will decide whether to run the first stage of Q.
>
> 1. For each of your five problems, say whether the revision resolves it: yes, partly or no. If not fully, give the concrete case that still fails.
> 2. Name at most three new or remaining problems, worst first. Give a concrete case for each. Look hardest at the rules for black boxes, effects and batches, at what counts as an answer, and at whether stage 1 can tell its groups apart and would end the idea if it deserves to end.
> 3. Would you run stage 1 now? Answer in one sentence.
>
> Skip praise, wording and formatting. If you are unsure of something, say so.

The numbers after "Q" and "LESSONS" are lines in the two documents as
sent, and no longer match. The unabridged review follows.

---

## 1. The five earlier problems

1. **Opening example and proof — partly.** `usize` fixes the example, stopping laws now fail, and new entry assertions count as behavior changes. But the proposed checker still checks “one round and nothing else” (Q 436–438). Two XOR folds initialized to `0` and `1` preserve equality whenever their accumulators are equal. That relation fails initially, and the empty input distinguishes them. Require initiation and every exit explicitly. I cannot tell whether the prototype already checks them.

2. **Black boxes and effects — partly.** Fresh replies and ordered requests address the original read and sync examples. The revised ticket types still admit `A.write(s) → Unsure(h)`, followed by `B.look(h) → Err(s2)` and `A.write(s2)`. If A committed and B found nothing, the record is saved twice without copying anything. Bind tickets to the issuing log and logical operation. I cannot tell whether the full example enforces this dynamically (Q 337–350).

3. **Stage 1 testing the value of proof — partly.** The control report may disclose the verdict. If successful proofs become `600 runs agree` while unsuccessful ones retain `open` and its explanation, an agent can infer `same` from the missing explanation (Q 101, 546–552). Hide the entire proof channel from controls. Also guarantee timely disclosure on some judging tasks. A 285-second proof arriving after every decision still permits an uninformative rejection of the idea.

4. **Stop rules — partly.** The overriding stop and stages 4 and 5 address the earlier cases. Stage 2 remains ambiguous. Suppose 60 of 100 edits yield immediate `differs` and none of the 40 intended refactorings gets `same`. That clears 40%, fails the second continuation condition and falls outside the stated 20–40% intermediate range (Q 591–599). Specify the disposition and a separate minimum for useful proofs.

5. **Strongest alternative — yes, as an experimental design.** Typed P with optional checking now competes directly with Rust, with the same library of ready-made loops. The evidence still establishes no language winner.

## 2. Three problems, worst first

### 1. Stage 1 can reward a worse policy

**Q 558–582.** On 50 good and 50 bad rewrites, suppose controls accept all 50 good ones and six bad ones. Proof users send everything back immediately. They eliminate wrong merges and save time. They win both criteria while making 50 wrong decisions against six. LESSONS 119 already records this failure mode.

Pooling languages can also select a losing combination. Suppose the times are:

| Language | Runs alone | Proof disclosed |
|---|---:|---:|
| P | 40 s | 50 s |
| Rust | 100 s | 55 s |

Proof saves 25% overall, and P wins overall. The resulting choice, P with proof, loses to P alone.

Randomize matched tasks within agent model, score both kinds of error, require correctness to hold before crediting speed, and require proof to earn its place in the language selected. Predeclare which task results govern continuation. None of the four groups tests the separate claim that comparison beats refusal.

### 2. Matching effects must preserve every observable interruption

**Q 291–310, 354–373.** Move a deterministic black-box division from before a log write to after it. On zero, both versions stop. Only one writes. Treating the division as an unknown function and comparing successful effect traces misses the difference.

Likewise, two durable writes to disjoint blocks can commute and return identical replies. A crash after the first exposes different blocks. Permuting replies alone cannot establish that the same recovery states are reachable.

Require matching observable prefixes through failures and crashes. Share each unknown reply across matched occurrences, and require a realizable device history before reporting `differs`. Two arbitrary replies from a device whose value is latched could otherwise manufacture a difference.

### 3. A law and an equivalence claim ask different questions

**Q 120–121, 160–163, 195–200.** Consider:

```rust
fn clears(x: &mut u8) -> bool {
    clear(x);
    *x == 0
}
```

If `clear` always writes zero and returns, the law holds. Comparing it with `true` under Q’s definition gives `differs` whenever the initial byte is nonzero. The same problem arises for laws that issue requests.

Laws need an explicit rule that checks successful return of `true` while allowing the behavior being tested. A proof that no check fails also leaves divergence unresolved.

## 3. Would I run stage 1 now?

No, I would first close the disclosure leak, guarantee some timely proof exposure and make the decision rule reject policies that save time by doing less correct work.
