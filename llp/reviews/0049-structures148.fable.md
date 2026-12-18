# LLP 0049.017, Composing checked operations — Anthropic Fable

**Family:** Anthropic Fable
**Provider/runtime:** Claude CLI fable on the Anthropic plan, reported claude-fable-5-2, high effort, tools disabled
**Date:** 2026-12-17
**Redacted:** No substantive redactions. Trailing whitespace normalized.
**Method:** Independent design review. Each reviewer received the same packet.
**Input:** Laser-Ibex3.M7rKdG/panel/structures148.txt, SHA-256 dc06cd9f11f70dd678f41c82e4ee108ce9e30cfdc591bf6b333f15831835ae43

Everything below is inferred from the LLP text alone: I ran nothing and could not open the linked files. Example syntax is illustrative.

## Challenge

- **The measured gap is not an interface gap.** K ties matched Rust (1.00×) and loses 1.86× to tuned Rust, and only the tuned variant may choose its schedule. No call contract recovers that; K needs a way to license a different schedule.
- **Approvals are not monotone.** Applying the extent idiom a second time lost three approvals. A checker that recognises shapes is not compositional, whatever the unit. Add a sixth test: composing two approved pieces never loses an approval.
- **Identity is conflated with structure.** Proofs naming compiler-assigned IDs is a bug to fix regardless, not evidence for any architecture.
- **All evidence is read-only reductions.** Option-equality hides failure cause and partial writes. Ownership claims are extrapolation until test 3 runs on a mutating case.

## Proposal — Witnessed views: the argument is the contract

**Design.** Relations between arguments stop being `requires` clauses and become a value only checked constructors can produce. `Rows[w]{a,b}` holds named streams, one count and a static record width, with an ABI of two pointers and one length. `Rows.check` is the sole runtime guard. `split_first`, `take` and `tail` are total and preserve the invariant. An import taking `Rows` is admitted by type checking, so it needs no precondition site. Mutable views are linear: split halves must be rejoined or returned on every exit, including failure.

```
pub fn score(a:Slice[u32],b:Slice[u32])->Pair:
  let r=Rows[3].check(a:,b:) else: return bad(4)
  match r.split_first():
    none: return ok(0)
    some(dc,ac): return ok(plain(dc)*%4+%plain(ac))
```

**Truth** lives in the constructors: a small view kernel, each operation proved once in Lean against a list-of-records model.

**Composition.**
- **Ownership:** view identity (named streams from one origin), not length equality, so a swapped actual fails to type.
- **Effects:** the linear views a function takes and returns.
- **Proof:** progress, coverage and the induction hypothesis come structurally from `split_first`.
- **Failure:** `Option` at construction only.
- **Implementation:** one count frees a register and a compare per call.

**Experiment.** Rewrite triples and bitmap. Count compares in linked worker entries (expect zero), approvals after applying the idiom twice (must not drop) and proof lines. Negatives: swapped stream, longer second input, lost residue, half not returned on a failure path.

**Cost.** Low to medium: library, ABI lowering, linearity for views.

**Reject if** the worker keeps a guard, a new view shape needs a compiler change, or it repeats 0046.045.005 (new surface, same masks).

**Weaknesses.** Non-shape relations (`a.len<=2*b.len`) fall back to `requires`. View types may proliferate. It is silent on what ran and does not close the tuned gap alone.

## Proposal — Lawful operations: prove the schedule, not the call

**Design.** The unit is a pure specification function in ordinary K with laws proved once. Implementations are selected per site, each proved to refine the spec under its entry condition. Clients are proved against the spec and may be rewritten by a named law; the checker verifies the rewrite and does not search for it.

```
spec dot(r:Rows[3])->u64 = fold(+%,0,r.map(widen_mul))
law dot.cat: dot(x++y)==dot(x)+%dot(y)

pub fn score(r:Rows[3])->u64:
  return dot(r)+%3*%dot(r.first())  by dot.cat
impl dot = plain | "patch.lsrm":umlal_loop
```

**Truth** is the spec. Laws and implementations are checked consequences.

**Composition.**
- **Proof:** client proofs name only specs, so a forwarder or provider swap edits none.
- **Effects and ownership:** laws apply only to read-only adjacent views; a state-passing spec form is untested.
- **Failure:** a provider refines on the whole entry condition, including empty, and owes the stated status outside it.
- **Implementation:** which code ran still needs value-edge checks.

**Speed.** This targets the 1.86×: one vectorised pass plus three scalar products, as verified source instead of an unverified tuned sibling. Rust cannot state the law; assembly cannot check it.

**Experiment.** Run triples at all five sizes, paired: lawful K against decomposed K, matched and tuned Rust, and Arm64. Count proof edits on provider swap (expect zero). Negatives: multiply-before-widen provider, law applied across non-adjacent or shifted views, saturating combine.

**Cost.** Medium; the refinement proof of a vector loop dominates.

**Reject if** that proof still names generated steps or exceeds today's line count, or lawful K is not faster than decomposed K outside the intervals.

**Weaknesses.** It helps algebraic reductions only. Laws are a second description, though a checked one.

## Proposal — Contracts as residue: derive the interface, never write it

**Design.** Imports become ordinary calls in one checked graph; modules are build-cache units only. For each resolved call the checker records its *demand*: the entry facts the callee consumed and the exit facts the caller consumed, keyed by callee content hash and source path. That record is the contract. A changed provider is rechecked against stored demands, and callers are untouched if those still hold. A library may freeze its demands as a published contract.

There is no new syntax. `k why score` prints:

```
score→plain#0  needs a.len==b.len, a.len%3==0  uses result
score→plain#1  needs same (from tail(3))        uses result
```

**Truth** is source bodies. Contracts are a regenerable cache, so nothing drifts.

**Composition.**
- **Proof:** all four decisions come from one analysis with one identity (site plus callee hash); Lean lemmas key on source paths.
- **Implementation:** internal workers whose every demand proves a guard lose it; exports keep theirs.
- **Ownership and effects:** these facts travel as demands like any other.
- **Failure:** an unmet demand names the caller site and the missing fact, and a failed build publishes nothing.

**Experiment.** Run test 1 with a forwarder and a second provider. Expect zero source and proof edits; record worker guard count and rebuild time at 1, 4 and 8 callers against the 40.7 ms baseline. Negative: weaken a provider to `result<=a`; exactly the callers that demanded equality must fail.

**Cost.** Lowest for authors; highest in checker time until caching works.

**Reject if** rebuild cost tracks program size instead of changed demands, or small body edits churn demands.

**Weaknesses.** It is closed-world: a new implementation cannot rely only on a published contract unless demands are frozen, and frozen demands are accidental contracts. It says nothing about what is computed.

## Proposal — Bytes first (radical): the linked entry is the program

**Design.** Invert the pipeline. The unit is a linked machine entry with a contract: registers in, bytes read and written, result per exit. K source is the executable spec and one generator of candidates; hand Arm64 and Rust objects are equal candidates. A validator lifts the final linked bytes of the selected entry and proves them equal to the spec. Calls compose by footprint framing.

```
pub fn plain(r:Rows[3])->u64 = dot(r)
  entry "plain.s":_plain_neon
  reads r.a,r.b  writes none  clobbers v0-v3
```

**Truth** is the spec plus the linked bytes, bound by entry digest. No intermediate form is trusted. A bypassed packet is impossible because the proof concerns what runs, and a sibling's bytes cannot substitute.

**Composition.**
- **Effects:** footprints.
- **Ownership:** footprint disjointness.
- **Failure:** each failure exit states its own writes, so partial failure is visible.
- **Proof:** callers use only the contract.
- **Implementation:** encoder and lifter are generated from one instruction table, to avoid 0047.010's duplication.

**Speed.** The widening multiply-accumulate that cannot be authored inline becomes admissible, and tuned Arm64 can be the K implementation. K challenges assembly by absorbing it, and Rust by accepting schedules that need `unsafe` there.

**Experiment.** Validate the triples trial's tuned Arm64 score at linked bytes. Negatives: one register changed, multiply before widen, a read one word past, an altered sibling entry. Record annotation lines and validation time.

**Cost.** Highest: NEON lifter, loop invariants, per-target work.

**Reject if** the vector loop needs more annotation than today's proofs, validation exceeds seconds per entry, or one table cannot serve both directions.

**Weaknesses.** It trusts the lifter semantics. Proofs do not transfer across targets. It scales poorly to large entries.

## Ordering

1. Run the residue design source-only first, as the cheapest control.
2. Run witnessed views and lawful operations together on triples; `Rows` supplies the adjacency the laws need.
3. Attempt bytes-first only if the vector refinement proof in lawful operations proves to be the bottleneck, since it can discharge exactly that obligation.
