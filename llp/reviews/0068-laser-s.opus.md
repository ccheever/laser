# LLP 0068, 0068.000 and 0068.001 panel review: Opus

**Reviewer:** Opus (`claude-opus-5-6`), extra high reasoning effort
**Date:** 2026-12-22, 19:31 to 19:34 and 19:46 to 19:49 local time
**Method:** Two passes, the second on the revised drafts. All three seats got the same message each time, and saw no other seat's answer. They had no access to the repository.
**Outcome, first pass:** Good enough for a test, not for building more first (72). A checker yes, but over blocks (75). The JavaScript rules are not enough (88).
**Outcome, second pass:** The number is wrong (80). The restriction is right, the proof and stage A are not enough (85). The JavaScript rules nearly, its measurement not (75). This review does not accept the Drafts.
**Redactions:** None in the answers. Headings are two levels lower here. In the message, names of people were replaced by "the owner", and in the second one the author's model by "an AI agent".
**SHA-256 of the answers:** `776277a538f803715b48eb600f8da849519df98d720a210504a56ebdd6ca443d`, `655bc85413d1f271ae3c0baded44b881d547c6ef230f97a7a0a7181c059f3533`
**SHA-256 of the messages:** `0be634a4450cb20a3d891ee994589cb594db4adc5c62151b5c3ad937c263ff7d`, `7e69f7a3b97f3a0f94fc1ed874881c4c308762cca7dd23f72e15148cfd7ce969`

The drafts have changed since, and got new names: Laser became Laser S, and LLP 0068.001 "JavaScript objects as records".

## First pass

I have five fundamental concerns. The first two change what should be built next.

#### Fundamental issues

**1. Document 1: the test that decides everything comes last and is too weak to decide.**

*Why it is fundamental:*
- **Order.** Steps 1 and 2 build the two reasons that have the least evidence. Neither clearly needs a new language:
  - A Rust function generic over a row-view trait, with a derive macro, also gives one source for native records and heap objects.
  - A proved checker over a small core doesn't care which language produced the core.
- **`stops`.** Its advantage may be smaller than stated. As I recall, Kani has an experimental mode that generates harnesses automatically. Check that before relying on "needs a harness for each".
- **Noise.** With two authors a side, both Laser authors beat both Rust authors by luck one time in six. Suppose there are four independent measures and "loses" is defined the same way. Then a language with no advantage passes about 28% of the time.
- **Scope.** Without growing memory, floats or generics, the component will be picked from what Laser can already express.

*Instead:*
- Run step 3 now, with plain bodies.
- First build the Rust side properly: laws, models and planted mistakes as a library. That is the real competitor.
- Use three components, about eight authors a side, and one main measure fixed beforehand.
- Until that passes, claim only "a language for leaf components beside Rust". That is what the evidence covers.

**2. Document 3: reading in place is lazy and copying is eager, so the caller can see the difference.**

*Why it is fundamental:* "The caller sees no difference except time" is the whole promise, and it fails on ordinary inputs.
- **Unread fields.** `total` never reads `id`, and reads `price` only if `active`. A row with `id: "x"`, or an inactive row with `price: 1.5`, gives a sum in place and an error when copied.
- **Early exits.** A function that returns or stops at row 3 never sees a bad row 10. Copying would have raised an error there, or run its getter.
- **Stops with `edit`.** The RFC doesn't say what a stop becomes in JavaScript. If it is an exception, the caller sees a half-written typed array. `fast adds` writes everything before `assert not over`, while the plain body stops at the first overflow. So the bytes left behind depend on which body ran.
- **Overlap.** Two typed arrays over one buffer stop at the door in place. Copies wouldn't overlap.
- **Other threads.** Rule 1 covers only this thread. Shared buffers, or a collector that runs concurrently, would break it if Ibex3 has either.

*Instead:*
- Check every declared field of every element first, in copying order. Nothing can change afterwards, so the body then needs no tag checks.
- Define what a stop and an overlap do at this door, and copy or refuse shared buffers.
- Measure again, because the prototype's times may not include the full check.

**3. Documents 1 and 2: rule 2 is broken in more than one place, and document 2 doesn't close the others.**

*Why it is fundamental:*
- **The 64-turn loops.** `build` rewrites plain loops into blocks of turns. By the README this is "tested with random loops, not proved". A mistake there ships a wrong answer in a function that has no fast body at all.
- **The lowering.** "A mistake in the lowering changes both bodies" isn't true for lanes. Only fast bodies use `odd_pairs`, `first` or `total()`, so a mistake there changes one body and the proof still passes.
- **Two routes.** Functions without a fast body keep the old way through the compiler. The language then has two meanings, and nothing shows that they agree.

*Instead:*
- Send every function through the core.
- Make the 64-turn pass produce proofs for the same checker.
- Test every lane operation from source to machine code against an independent interpreter.

**4. Document 2: a simpler design fits, and stage A avoids the hard part.**

*Why it is fundamental:*
- The proposal checks a general simulation between two arbitrary loop programs. Seven of the eleven wrong beliefs came from that loop reasoning.
- The RFC says that `blend` needs the hard new part most, and then leaves it to stage B.
- Stage A's two programs are poor ones to prove. The fast `total` takes 1.06 against 0.73 for the plain body, and the fast `find` on long text takes 1.60 against 1.01.

*Instead:* let the author write only a **block**, which does exactly *k* turns of the plain loop or declines and changes nothing. A few loop skeletons are proved once in Lean.
- The end of the loop, its tail, the stop and the memory at the stop all come from the plain loop.
- Each block is straight-line code of fixed size, where bit-level solvers are strong. A lane of `blend` depends on three bytes, so all 2²⁴ cases can simply be run.
- The compiler's own 64-turn blocks have the same shape, which also closes the first hole in issue 3.
- The cost is some control. The overlapping ends in `find` and the 255-block counter in `count` each need a skeleton of their own.

**5. Documents 1 and 2: the plan doesn't lead to the owner's verification goal.**

*Why it is fundamental:* The goal is verification as strong as Rattle or better. After all three steps, the new proof says only that a fast body equals a plain one. Laws are still searched, or shown for small arrays, and nothing reaches the machine code. The proof effort goes into a few loops that mostly reach Rust's speed, not into whether programs are right.

*Instead:* have the owner either drop that goal openly or give it a route. The core's meaning in Lean is the natural one. If every function has a core form, an agent can prove a chosen law for all lengths, and nobody else has to.

#### The four questions

**1. Is the case strong enough? Strong enough for the test, not for the two builds ahead of it. Confidence 72.**
- The best argument is one that the document undersells: the language is small enough that every tool covers all of it. `stops` answering for all 144 functions shows that.
- The token saving is 23%, on one program. Coverage may also shrink as floats, heap and threads arrive.
- If a fair test shows no clear win, build the tools for Rust.

**2. The checker**
- **Design: yes to a checker proved once in Lean, but over blocks and not general loops. Confidence 75.** The unproved fallback doesn't restore rule 2, so under it fast bodies should stay behind the flag.
- **Theorem: nearly right. Confidence 80.** It needs four changes:
  - Say what memory holds at a stop.
  - State the no-overlap assumption, and check it at every call.
  - Compare the bodies as shipped. `build` leaves out `needs` and `keep`, so a proof must not rely on them unless they are proved or checked at run time.
  - Show that the plain body ends, or report that it wasn't shown. Otherwise "proved" says nothing for those inputs.
- **Stage A: the wrong pair. Confidence 80.** Put `blend` in, instead of `total` if time is short.
- **Rules: mostly fair. Confidence 70.** Fix the list of refused programs beforehand, so that a core that expresses little can't shrink it. Add a rule that a fast body must also be faster.
- **Before any of this,** measure how much of the database engine's time is in loops that could have a fast body. `lookup` and `machine` could not. If the share is small, this isn't step 1.

**3. JavaScript values**
- **Are the rules enough? No, because of issue 2. Confidence 88.**
- **Is it the right second thing? Not yet. Confidence 65.**
  - Do the profiling half of test 5 first. If copying isn't at least half of that Exact3 call, the test can't pass, and you know it before building.
  - Compare against Ibex's record view (5.24 and 4.27), not only serde (about 30). The prototype already passes test 1's bar for 1,000 objects.
  - Ibex's experimental compiler took 0.61 against 1.3, so this may matter less as that compiler matures.

**4. Faster code without a weaker guarantee. Confidence 65 that these are the right two.**
1. **Let proved facts remove checks.** Today no proof ever does. A check may go only if the Lean checker accepts a certificate for it, because a CBMC mistake would then cost a wrong answer and not just a stop. First measure the ceiling: build the database engine once with every check that `stops` cleared taken out, for timing only. If the two statements that are 13% slower barely move, drop the idea.
2. **Let a searcher propose many blocks, the checker filter them, and a clock choose.** Once equality is proved, trying a hundred candidates costs no trust. The first step needs no checker: never ship a fast body that loses to its plain one, as `total` does today.

## Second pass

I ran nothing. This rests on the documents and some hand arithmetic.

#### Fundamental issues

**1. Document 1: the deciding number measures who has the idea, not the language.**
- The bar is 1.1 times "the best version in any language". That is known only after everyone has finished, so no agent can work toward it.
- Your own trial shows why this matters: the speed was "the idea, not the language". One author with a 2x idea pushes nearly everyone else over the bar, on both sides.
- They then all "count as the worst". The result becomes mostly ties, and "a quarter less in the middle" may have no value at all.

*Instead:*
- Fix each component's time bar beforehand from a tuned reference, and tell both sides.
- Put the known ideas in both briefs.
- Give both sides a `submit` command that answers only pass or fail, for correctness and for time.
- Decide on tokens to pass, change included. Report idea-finding separately.

**2. Document 2: the claim to be proved is false in one place and set at the wrong unit.**
- **Early start is unsound as stated.** The rule allows redoing turns "if the loop carries nothing from turn to turn".
  - `blend` carries nothing, but turn `i` reads and writes `to[i]`, so redoing a turn blends twice. With `from` = 255, alpha = 128 and `to` = 0, one turn gives 128 and two give 192.
  - What is needed is that redoing finished turns changes nothing. That is a separate obligation, and it is missing from "what is proved once".
- **The return row leaves out memory.** The whole-function theorem promises the same memory, but that row only promises the same result.
- **The unit should be the loop, not the function.** The compiler's blocks sit inside ordinary functions with calls, records, sums and `match`.
  - Printing "every function that has a block" from the core pulls most of the language into it. About 30 forms and 1,500 lines won't hold.

*Instead:* state the theorem for one loop with its incoming and outgoing variables, and move that loop into a C function of its own. The rule about functions that reach themselves then mostly disappears.

**3. Document 2: the largest investment has no measured customer.**
- The database gained nothing, and no part of Exact3 or Ibex3 was measured.
- On your six chosen functions, blocks lose to the plain body for long `find`, short `count` and `total`, and barely win for `adds`.
- Document 3 has a measurement that can end it. Document 2 has none.
- The stated urgency is that something unproved is on by default. You can remove that now by making the 64-turn blocks opt-in, like `--believe-same`. This costs your one real program nothing and brings rule 2 much closer to true.

*Instead:* first count the hot loops in Exact3, Ibex3 and the database. Record how many fit the block form, what share of time they take, and what a block gains over plain code. Set the go/no-go threshold beforehand.

**4. Document 3: the first measurement uses the wrong baseline and the wrong ratio.**
- Ibex's record view already exists and removes about 89% of what this RFC would save over serde. What remains for `total` is 5.20 against 2.24 ns per object, or 3 µs per 1,000 objects. Saving 1 ms takes about 340,000 objects.
- "Copying is at least half of the call" is true of almost any light function, even one that nobody would notice.

*Instead:* move the chosen call to the record view first. Go on only if what is left is a visible share of the session or frame, and only count lists that meet the in-place conditions.

**5. Document 1: the verification goal has no step in the plan.**
- The owner wants strength like Rattle's or better. Document 1 admits the gap, but none of its four steps closes it and the test doesn't measure it.
- Laser could pass everything with laws that are only searched, which the Rust library would also have.
- Document 2 suggests its core could later carry proofs of laws. That needs most of the language, while blocks need a tiny core. One core can't be sized for both.

*Instead:* keep the block core tiny and stop presenting it as the start of law proofs. Write a separate RFC whose first gate is one real law proved for all lengths, or have the owner drop the goal explicitly.

#### The four questions

**1. Would the test settle it, and is the number right?** Not yet. **Confidence: 80.**
- Laser against Rust with the same methods is the right comparison, and designing memory and floats first is right.
- The number is wrong for the reason in issue 1.
- The test is also strict. If agents vary by about 40%, a true saving of a quarter passes at most half the time, and passing reliably takes about 40%. That is acceptable for a new language, but say so: a fail means "not a large gain", not "no gain".
- Three chosen components support a claim about those three, not about systems code in general.

**2. Is the restriction right, is the proof sufficient, and will stage A show it?** Yes, no, and no. **Confidence: 85.**
- **Restriction:** right. "Do k turns or give up" removes the hard part of the old problem. It excludes vector state carried between blocks, reordered nested loops and `while` loops with varying steps, so many codecs and parsers fall outside. Say that openly.
- **Proof:** insufficient until issue 2 is fixed.
- **Stage A:** `adds` and `blend` can both go through the SAT route, which mostly exists already. The risky part is checked sums: showing that if the block's total fits, no partial sum overflowed, and combining that with masks. Neither listed method clearly covers this. Stage A also skips `return`, early start and the compiler's blocks.

**3. Are the rules enough, and is the first measurement right?** Nearly, and no. **Confidence: 75.**
- Checking every declared field first fixes the reviewers' case. Two rules are still missing:
  - **Collector:** no collection may start or move anything during the call, from any thread. Rule 2 only covers this if collection happens solely on allocation by the calling thread. Test 4 never tries a collection during the function.
  - **Same pass:** if the function returns or stops early, the remaining objects must still be checked before anything is reported. Otherwise the original mistake comes back.
- The measurement needs the changes in issue 4.

**4. What to change before the first line of the checker?** **Confidence: 85.**
1. Make the 64-turn blocks opt-in.
2. Do the loop count from issue 3, with a threshold that can end the RFC.
3. Restate the theorem per loop, with memory in the return row and a separate obligation for early start.
4. Change stage A to `blend`, `total`, `find` with early start, and one compiler block of 64 taken from a function that also makes calls. Add "`blend` with an early start" to the mistakes that must be refused.

Separately, run Kani's harness-writing command on the Rust version of the engine now. It is cheap, and it could remove the first of your five reasons for a language before you build more on it.
