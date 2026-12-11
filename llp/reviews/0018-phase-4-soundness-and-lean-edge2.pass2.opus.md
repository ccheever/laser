## Pass 2 review: LLP 0018.000 (revised) and LLP 0018

I checked the RFC against a small part of the code: `crates/laser-verify/src/{farkas.rs,octagon.rs}` and how `unchecked` is consumed in `crates/laser-emit-c/src/emit.rs`. I did not re-read the Pass 1 artifacts or LLP 0018 in full. Four remaining findings are load-bearing, most serious first.

### 1. The soundness theorem doesn't cover the "fail closed per site" mode that actually ships
§1.3.2 defines `checkModule : ModIr → ModWitness → Bool` and proves soundness only when the result is `true`, which is all-or-nothing. §1.3.3 then says Lean returns a per-site mask: rejected sites keep their checks and everything else still ships unchecked. Those are two different checkers, and only the first has a theorem.

Partial acceptance is where the hard part sits, because of dependencies:
- If one cutpoint assertion fails (for example a loop invariant), every downstream obligation that used it as a hypothesis has to be revoked too.
- If a callee's `ensures:` is not certified, any caller deletion that relied on it has to be revoked.

The RFC defines neither propagation rule. A naive implementation ("mark the failing site checked, keep the rest") is a deletion hole of the same class Step 4.0 is meant to close.

**Fix:** state the theorem over the mask itself:
- `checkModuleMask mod w = m`, then `sound (applyMask mod m)`.
- Define the failure semantics explicitly. Either:
  - replace a failed assertion with `True` and re-check to a fixpoint, with uncertified `ensures:` removed from callers' assumptions; or
  - drop to function granularity: a function that fails gets all its sites checked and exports no `ensures:`.

### 2. Nothing proves that the IR Lean certifies is the IR `emit.rs` compiles
The guarantee runs: Lean approves sites in serialized `CheckIr`, and `emit.rs` deletes checks based on `unchecked` flags on its own IR (`emit.rs:519–870`: `if !*unchecked || force_all_checks`).

The RFC never says:
- that `verify_t1`'s flags are cleared before the Lean mask is applied, so that sites or functions the serializer cannot represent default to checked;
- how site IDs map between the two IRs, or that the mapping is one-to-one.

A serializer that skips a node through a `_ =>` arm, or shifts site indices, recreates exactly the Class A and Class B bugs, but now outside the theorem. The 4th differential arm finds this kind of bug probabilistically; it doesn't close it.

There is a related problem with the Sunfish binding. It hashes `CheckIr(pre_ir, mask)`, which is not the object `emit.rs` consumes, so it binds the wrong artifact.

**Fix:** state these as hard invariants:
- clear every `unchecked` flag before applying the mask;
- `emit.rs` refuses any `unchecked = true` without a matching Lean-approved site ID;
- the serializer is total with no wildcard arms;
- a site-ID bijection check runs on every build.

Simplest of all would be for `emit.rs` to consume the masked `CheckIr` directly. Either way, list the serializer and the mask applicator as named TCB components.

### 3. Step 4.2 can't pass its gate with the tools it is given (sequencing and format)
Two problems, both likely to stall the vertical slice:

- **The witness producer arrives a step late.** The 4.2 exit gate requires Lean verdicts to control emitted flags on 4 benchmarks, including the integer-tightened Octagon benchmark. That needs a working witness producer: cutpoint assertion maps at merges and after calls, plus CG certificates. But the extractor upgrade is scheduled for Step 4.3, and today's `farkas.rs` is the 3-hypothesis brute-force prover.
- **One division step can't replay what `octagon.rs` does.** `FarkasCG(mults, div)` is one combination followed by one integer division. In `octagon.rs`, `tight_close` tightens unary bounds (`2*floor(m/2)`) and then strengthens with `(m[i,i^1] + m[j^1,j]) / 2`, which builds on the already-tightened values; `incremental_tight_close` interleaves the same steps. Replaying that needs chained derivations: tighten, then combine, then tighten again. A single division step cannot express it. `.lsrw v1` is a format freeze, so this has to be fixed before v1, not in 4.3.

**Fix:**
- Make `ProofCert` compositional from v1, for example `Have (lemma : LinIneq) (pf : ProofCert) (rest : ProofCert)`, so certificates form a chain of derived lemmas.
- Move a minimal producer into 4.2: provenance tracking through octagon closure, emitted as `Have` chains.

### 4. The Lean size budget is internally inconsistent, so the stop rule will fire by design
- §1.3.1 says `Semantics.lean` is `< 1,500` LOC in total, with `< 500` per file.
- §1.3.6 caps the entire vertical slice at `<= 1,500` LOC of Lean. That has to cover the semantics, the checker, `farkas_cg_sound`, `WrapPromote`/`IntervalMul` soundness, and `checkModule_sound` with calls, loops, slices and contracts.

A mechanized soundness proof for a checker over loops, calls and integer arithmetic realistically runs several thousand lines on top of the semantics. Under pressure, the likely outcomes are that the stop rule triggers immediately or the theorem statement gets quietly weakened to fit.

**Fix:** budget each component separately (semantics, checker, certificate soundness, module theorem) and bound the effort in time or milestones rather than one global LOC cap. Keep the stop rule, but trigger it on blockers such as an unprovable lemma or a semantics mismatch, not on line count.

### Minor fixes (not blockers)
- **The compiled checker binary is trusted.** Production verdicts come from the compiled `laser-lean-check` binary, so Lean's code generator, its runtime, and any `@[implemented_by]`/`@[extern]` sit in the TCB. `leanchecker`/`nanoda_bin` validate the theorem, not the executable. Say this plainly, and ban `implemented_by`/`extern` inside `LaserCheck`.
- **The `slice.len` decision is still open.** §1.1 still reads "enforce `INT32_MAX` guard … OR better: seed `u32::MAX`." Pick one before Step 4.1, because the choice changes the ABI that gets resynced into `ibex3`.
- **Recursion needs an explicit rule.** `checkModule_sound` assumes an acyclic environment. State that the Lean checker rejects recursive call graphs (failing closed); `module_graph.rs` only detects import cycles, not cycles between functions.
- **Step 4.0 is very large** (about 20 items) in one gate. Consider landing the deletion-soundness fuzzer first, so every later fix there is checked against it.

### What is sound
The overall direction holds up: Step 4.0 before Lean, `ibex3` resync early, cutpoint maps instead of a VCGen inside Lean, fail-closed verdicts, the 4th differential arm, and the `native_decide` ban. Findings 1 and 2 are where the revision claims to be honest about the TCB but isn't yet. They are specification fixes, not changes of direction, but they bear on exactly the guarantee the phase exists to deliver.

**Verdict: Needs revision.** The revisions are narrow (theorem over the mask with propagation rules, a stated CheckIr↔emit invariant, compositional certificates plus a producer in 4.2, realistic budgets). If the editor applies them precisely, this becomes Ready without another full panel pass.

**Confidence: 78**
