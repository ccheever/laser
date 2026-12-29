# LLP 0068, 0068.000 and 0068.001 panel review: Astra

**Reviewer:** Astra (`gpt-6.3-astra`), max reasoning effort
**Date:** 2026-12-22, 19:31 to 19:35 and 19:46 to 19:50 local time
**Method:** Two passes, the second on the revised drafts. All three seats got the same message each time, and saw no other seat's answer. They had no access to the repository.
**Outcome, first pass:** Go on as a bounded experiment (84). Checker yes, with a stronger theorem (94). The JavaScript rules are not enough (96).
**Outcome, second pass:** The test is useful, the number good once what must be shown is part of it (95). The restriction is right, the obligations are not enough (97). Measuring first is right, with another criterion (94). This review does not accept the Drafts.
**Redactions:** None in the answers. Headings are two levels lower here. In the message, names of people were replaced by "the owner", and in the second one the author's model by "an AI agent".
**SHA-256 of the answers:** `49b6aba01a5dc5574979423591f86e5753d5aa79a224cb4dafdeb8a35b0b6f78`, `17be04f2963a21eba3d9f5f752708148d97f8054eaa1a85c7cbd72ebdaca1cc4`
**SHA-256 of the messages:** `0be634a4450cb20a3d891ee994589cb594db4adc5c62151b5c3ad937c263ff7d`, `7e69f7a3b97f3a0f94fc1ed874881c4c308762cca7dd23f72e15148cfd7ce969`

The drafts have changed since, and got new names: Laser became Laser S, and LLP 0068.001 "JavaScript objects as records".

## First pass

#### Fundamental issues, most serious first

##### 1. Document 2 — The theorem is too weak for `same`, and possibly too strong for the examples

The proposed theorem permits a fast body to return an arbitrary answer whenever the plain body runs forever. That violates the promise that removing an optimization cannot change an answer.

There is also a concrete conflict over stops. Consider `adds` from Background B, with `to = [9,9]`, `a = [UINT32_MAX,1]` and `b = [1,1]`. The plain body stops with `to = [9,9]`. The fast body writes `[0,2]` and then stops at a different check.

**I would define equality of observable executions** for the whole linked group, including termination, results, visible memory and stops. Start with a subset where both bodies can be proved terminating. If a stop makes all preceding writes and its cause unobservable, state that explicitly and restrict the theorem's use to environments where that holds. Otherwise `adds` must change.

##### 2. Documents 1 and 2 — The checker protects only one route by which the compiler can introduce a wrong answer

Background B says the default build already transforms plain loops into speculative blocks of 64 iterations. That transformation is tested, not proved. It remains outside the proposed checker. Furthermore, attaching a fast body changes how its plain reference is compiled.

A perfect checker could therefore coexist with a broken rule 2. A mistake emitting C for a vector operation could also affect only the fast body.

**I would establish one authoritative plain core**, independent of whether a fast body exists. Have the automatic loop transformation produce candidates for the same checker. Ship the original loop when checking fails. Explicitly scope the interim guarantee to the remaining trusted compiler, and retain an eventual executable-level verification milestone if Rattle is the target.

##### 3. Document 3 — Lazy validation cannot reproduce eager conversion

Consider a row with `active: false` and `price: 1.5`. Copying it into a `Row` rejects it. The proposed `total` can return zero without ever inspecting the price. A function returning after its first element can similarly miss a throwing getter on the last element.

This affects ordinary read-only functions. Restarting on a failed access cannot help when the access never happens.

**I would require evidence that the entire input would convert successfully without executing JavaScript.** Ibex could maintain that evidence, or the boundary could validate the input before execution. Fusing validation with computation is possible when all observations can safely be deferred and validation is guaranteed to finish. Remeasure the speed claim with that cost included.

##### 4. Document 3 — Typed-array edits need a separate ownership contract

Two JavaScript typed arrays can overlap the same backing storage. Copying can turn them into independent inputs, while borrowing them can expose an alias or trigger Laser's overlap check. Both paths can consequently produce different results. Shared storage also defeats the argument that suspending JavaScript makes the loan exclusive.

**I would ship read-only interop first**, restricted to stable, unshared storage and functions incapable of reentry through foreign calls. Add edits once both paths enforce the same ownership rules on the original byte ranges and agree on which writes survive failure.

##### 5. Document 1 — The stopping test can select a language without establishing its advantage

Background A supplies the counterexample. A roughly 2.3× speed advantage disappeared when the algorithm was transferred to Rust. Step 3 could reward exactly that outcome. It could also pass without demonstrating stronger verification or cheaper maintenance.

**I would add a matched comparison after the blind trial.** Transfer successful algorithms both ways, expose the same Ibex borrowing facility to Rust, and require the same independently chosen verification obligations. Measure agent time and tokens through a subsequent undisclosed requirements change, including proof, harness and integration work. Preserve the blind results separately, since ease of discovering an optimization matters too.

#### Answers to the four questions

**1. Continue with Laser? — 84/100**

Yes, as a bounded language experiment. The combination of automatic verification, replaceable implementations and inexpensive borrowing is sufficiently promising. I would keep Rust as the production baseline and make the reusable machinery available to both until the revised trial establishes a language-specific advantage.

**2. Small checker and Stage A? — 94/100**

The Lean-proved certificate checker is my preferred design. Strengthen the theorem as above.

`total` and `find` are reasonable smoke tests, but both are read-only. Add a mutating positive example and `stale` from Background C before judging feasibility. Freeze the required negative cases in advance. The no-hints requirement and one-second checking target are fair. Three working sessions is an arbitrary cutoff for abandoning the proof. An unproved fallback should never authorize shipping under rule 2.

**3. JavaScript invisibility and priority? — 96/100**

The rules are insufficient. I would still build the restricted read-only version second, beginning with the expensive Exact3 call. Compare against Ibex's best equivalent record view as well as serde, including validation and fallback costs.

**4. First performance experiments? — 91/100**

- **Select among proved implementations by workload size.** Background A already suggests keeping plain `total` and choosing between the two `find` implementations by length. Measure the crossover on held-out inputs, including dispatch cost.
- **Generate bounded vector reductions automatically.** Start with `count`, where byte lanes can accumulate 255 predicate results before widening. Have the compiler generate the implementation and its certificate from the ordinary loop. This directly tests the owner's goal of obtaining high performance without author tuning.

## Second pass

#### Fundamental issues

##### 1. Document 2 — The block contract does not imply the whole-function theorem

Two counterexamples survive the restriction to blocks.

- A plain loop writes each element before testing whether to return its index. A fast block finds the right index and returns it without writing the preceding elements. It satisfies the return row as written.
- A loop does `xs[i] +%= 1`. Its iterations are independent. With 17 elements and blocks of 16, starting the last block early increments 15 elements twice. `blend` has the same problem in principle.

Define each outcome over the complete live state, including memory. A return must reproduce the state at the first plain return. Giving up must restore the entry state. Allow overlapping tails initially only for stateless, read-only loops such as `find`. Generalize later with a separate proof that replay is harmless.

##### 2. Document 1 — Laser can win the deciding test without delivering its verification advantage

An agent could win with no meaningful laws, every difficult `stops` question unanswered, and no proved application property. Passing hidden tests cheaply would still count. The owner could end up funding a new language whose principal advantage is shorter syntax.

Set an assurance requirement for each component before the trial. Include at least one substantial functional property over arbitrary input lengths, state the trusted boundary, and require comparable evidence from both sides. Measure agent tokens to achieve that assurance, correctness and performance together.

If executable-level assurance belongs to a later milestone, make the verdict of this trial correspondingly narrower.

##### 3. Document 2 — Reachability hides an induction problem

“Any state that the plain loop can be in” does considerable work. Consider Background C's `count`. The wrapping addition in the fast version agrees with the checked addition in the plain version because `n <= i`. For arbitrary machine states the claim is false.

The checker must either establish and preserve such an invariant, accept a stronger proof covering arbitrary states, or require a runtime guard that gives up. Otherwise the old problem of assuming something at loop entry without proving it has returned.

Move `count` into Stage A. `adds` and `blend` could both pass while this central difficulty remains untouched. Include an actual compiler-generated block of 64 turns in that stage too.

##### 4. Document 3 — The language can observe the representation being replaced

Background C already uses `read top = from as u32[]` on an array of pixels. A read-only function can return the first such word. Every JavaScript field can be valid and stable, yet the physical array contains object references and tagged slots where the native version has packed pixels.

Specify the borrowed view as providing every observable operation of the copied representation. Initially permit direct field and element access, and select the copying version whenever a reachable operation requires an unsupported representation, including a byte reinterpretation.

The engine must also provide a stable, side-effect-free view for the entire call. Even an array without holes can have an indexed getter that changes an earlier row. The probe must reject it without invoking it. The engine must guarantee address stability through the last borrowed read.

##### 5. Document 3 — The first measurement can discard the best opportunity

The most expensive call might spend 20% of its time copying, while the second most expensive spends 90%. The proposed rule stops before considering the second. Conversely, a call spending 80% copying may almost always have several shapes and therefore get no benefit.

Rank calls by the **total copy time actually eligible for elimination** in a real session. Measure shape and fallback frequencies alongside time. For the proposed 0.6 end-to-end target, first establish whether eliminating eligible copying entirely could save 40%. Then estimate the cost of validation and slower field access.

#### Answers

**1. Document 1 — Confidence 95/100.** The trial would be useful for deciding whether to continue investing in Laser for these workloads. It cannot settle the broader language question. Four agents per side improve the evidence about these three components, while the number of independent component choices remains three. Tokens to a common quality threshold are a good deciding number once assurance is included. Freeze performance targets independently of the competing submissions and score the idea exchange separately.

**2. Document 2 — Confidence 97/100.** Yes to the restriction. It is the strongest design decision in these drafts. The division between a general scheduling theorem and individual block proofs is also right. The stated obligations are insufficient until issues 1 and 3 are resolved. Stage A currently tests arithmetic and guarded stores, leaving too much of the defining idea for Stage B.

**3. Document 3 — Confidence 94/100.** Eager validation fixes the previously identified error. The remaining representation and snapshot obligations matter even with perfect validation. Measuring Exact3 first is exactly right, with the changed selection criterion above.

**4. Before writing the checker — Confidence 98/100.** Write the precise state-transition and scheduling theorem statements first. Freeze counterexamples for return-after-write, overlapping updates, and a wrapping accumulator that needs an invariant. Add `count` and a real generated block to Stage A. Make plain execution the default for every block the checker cannot yet certify, including the compiler's own blocks. Then start.
