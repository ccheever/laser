# LLP 0068 panel review on what is missing: Opus 5.6

**Reviewer:** Opus 5.6 (`claude-opus-5-6` through the Claude command line), extra high reasoning effort
**Date:** 2026-12-23, 08:49 to 08:53 local time
**Method:** One pass on a question of direction: what keeps Laser S from being the best systems language by its seven goals. All three seats got the same message and saw no other seat's answer. They could read the repository at eb3625e724 and nothing newer.
**Outcome:** Look at the C that we emit first, as it and not Clang takes the time (0.85). Then one typed core (0.8), generic records and functions with a map (0.8), laws for all lengths (0.7), x86-64 and then assembly for a block (0.65). No code generator of our own (0.9). This review does not accept any Draft.
**Redactions:** Headings have another level here, and links to files are relative. The message named the owner and folders on their machine, which earlier rounds had replaced. That should not have happened.
**SHA-256 of the answer:** `16a9c290cc52b048efa37815fcba52da9834565964f925203e20b7ec2a43a485`
**SHA-256 of the message:** `a8d1c154747fb9078d8b41716878b9b9d2fa5aea58f35393d63effbfe69b2fea`

The numbers for 5,000 functions and for 1,000 in Zig that the message gives for other compilers were measured on a busy machine, once each.

## The answer

**Two of the questions are framed wrong.**

- **C:** by your numbers the front end takes about 1.6 s of the 12 s at 1,000 functions. Clang therefore spends about 10 s on *our* C against 2.6 s on comparable C, and over 290 s against 13 s at 5,000. That points to the C we emit, not Clang's speed (0.85).
- **Tokens:** program size is the wrong measure. The guide is 35 KB, which I estimate at 9,000 tokens, and S saved 5,200 on the storage engine. Measure tokens until an agent is done, guide included.

I could not run a profile here, so causes below are inferred from the source.

### A. Gaps, ranked

| | Build | Gate |
|---|---|---|
| 1. Compile (0.85) | See C | One body edited in 1,000 functions: running in 0.3 s. Clean optimized build at most 1.5 times Clang on equivalent C, linear to 5,000 functions. Cache has a size cap |
| 2. One core (0.8) | One typed core for the whole language. `build`, `stops` and blocks all start from it | `--many-turns` is on by default through the Lean step. A fresh attacker finds no wrong answer caused by two translations that disagree |
| 3. Reuse (0.8) | Generic records and functions, one copy per type, no traits. Then a map and an id pool written in S | One map serves three key types. Fresh agents repeat the JSON task with at most 1 detour per 100 lines and fewer total tokens than Rust |
| 4. Laws for all lengths (0.7) | See D | Of 8 laws picked beforehand from JSON and the database, 5 are shown, each with at most 3 extra fact lines and 60 s |
| 5. x86, then assembly blocks (0.65) | See B | The same 8 kernels at most 1.02 times C with intrinsics on x86-64 |

On 3: LLP 0068.002 allows one detour per 100 lines and says generics come first if that fails. The JSON author logged about 14 in 640 lines. An independent reader should confirm the count, but it looks failed.

### B. The lowest floor

**Choose (i) now and a narrower (ii) after it (0.75). Reject (iii) (0.9).**

Eight of eight kernels already match C with intrinsics, and your own table says naming registers gained nothing or lost 3 to 6%. A code generator of our own would have to beat Clang everywhere to win almost nowhere.

For (ii), **let assembly replace a block, not a function**: `fast find 16 arm64:`. The question to the solver then has no loop, and the Lean theorem about loops around blocks can be reused. What is new is a model of perhaps 60 instructions, each tested against the hardware. If it isn't proved, the plain body ships.

Two larger limits on the ceiling come first:

- **Blocks can't carry vector state between blocks.** Long `count` is 4.3 times slower than the hand-written version because the solver can't add many lanes. Build the "sums" half of the checker.
- **Atomics can't be expressed at all.** Don't add raw atomics, because they would break "nothing changes here" for every loan. Offer a few sealed types (counter, queue, once), labelled as trusted (0.6).

### C. Compile cost

**Cached C units first (0.85), but not one per function.**

1. Run `-ftime-trace` on the 5,000-function program. `library()` emits one unit in which everything but the `pub` doors is `static`, so I suspect runaway inlining (0.6).
2. Split into units of about 100 functions, keyed by content hash and compiled in parallel. `inline fn` bodies travel with their callers. You measured 0.6 s for 100 functions, so this should bring 12 s to about 3 s without a new back end.
3. Use `-O0` or `-O1` for development, and keep the whole-program build as a release option. Accept the split if the kernels and JSON lose at most 2%.
4. Cache parsing and checking per file, because Python is then the bottleneck.

Rewrite the front end in S after generics and maps exist. It will be a good test of the language then, and a painful one now. Consider our own back end only if step 3 misses 0.3 s.

### D. Proofs

**Don't let today's `stops` remove checks (0.95).** Two hunts found twelve wrong answers that thousands of random programs had missed, and the Python that writes the question is unverified.

Let `stops` *find* the facts and let Lean *judge* them. Prove one theorem: if the facts hold at entry and each turn keeps them, the loop without the check does the same. The remaining word-level questions go through the certificate checker you already have. Facts taken from a callee's `gives` need certificates too. Do this only for hot loops, and after the single core, since the known prize is 8% on one engine.

**Cheapest way to laws for all lengths (0.75):**

1. **Let `stops` accept laws.** Today it takes only `fn` and `pub` (`r/laser.py:302`). A law is just a caller that may use each `gives`.
2. A function that changes nothing gives equal answers for equal arguments.
3. Generalize the prefix trick behind `count` to any fold the author defines, unfolded only at the places touched. That gives sums.
4. A lemma is an ordinary function with a loop and `keep`, left out of `build`.
5. For "there is", return the index as a witness. No new quantifier is needed.

### E. Change now

1. **The meaning of S lives in several places (0.85):** C for `build`, a different C for the prover, and `lower.py` into the Lean core. Many of the wrong answers came from such translations. Each new feature multiplies this, so do it before generics.
2. **The single C unit (0.9).** It blocks goals 1 and 6.
3. **"No proof ever takes a check away" (0.8).** It contradicts goal 2. Make it "no check goes without a judged certificate".
4. **Record facts must hold after every single write (0.7).** The JSON author copied nodes out and back, and wrote all new nodes twice. Allow a marked block in which a fact may be broken, and check it at the end.
5. **Features are outrunning the test (0.8).** LLP 0068 says nothing is added before the three-component comparison with Rust. Lanes, cores and the JavaScript boundary were. Without that test, "best" stays an opinion. Run it after gaps 1 to 3.
