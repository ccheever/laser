# Panel review: LLP 0018 and LLP 0018.000 (Phase 4)

I spot-checked the main findings in the code. Findings 1 and 2.2 are real and can make the compiler delete a check it should keep:
- **Finding 1:** `crates/laser-verify/src/verify_t1.rs:886-890` assumes the `while` invariants inside the fixpoint loop and never checks them at the back-edge. The polluted `loop_head` then drives the final pass that deletes checks.
- **Finding 2.2:** `verify_t1.rs:286-289` assumes the function's own `requires:`. The `Call` arm at `verify_t1.rs:628` never checks the callee's `requires:`. `crates/laser-emit-c/src/emit.rs:470-477` emits the runtime guard only for `export_abi` or `force_all_checks`. So a private helper called with a bad index can read out of bounds at `-O3`.

The direction is right: close the soundness holes first, then check witnesses in Lean, and defer SMT. My concerns are about how the plan is built, not where it is going.

## Fundamental issues

### 1. The Lean verdict must decide which checks get deleted, one site at a time, failing closed. Coverage should grow in steps, not pass or fail at 100%.

**The issue.** As written, `--lean` is an opt-in report that runs alongside the build. A default `laser build` still deletes checks based on `verify_t1` alone. The RFC never says what happens when `laser-lean-check` rejects a witness. The plan also gates the phase on 100% coverage of a corpus that needs Lean semantics for SIMD loads, views, `Arena`/`Pool`, and sum types. `http_head`'s `ensures: when result is ParseRes.Complete(h) => …` needs `match` plus record-field semantics.

**Why it's fundamental.** The Edge-2 claim ("Lean-verified, 0 sorry") only shrinks the trusted base if the shipped binary's deletions are exactly the ones the checker accepted. Otherwise the ledger overclaims, which is the theater the RFC says it wants to avoid. The all-or-nothing gate makes the biggest piece of work the most likely to stall the phase.

**Instead:**
- Have the checker's per-obligation verdicts set the `unchecked` flags the emitter actually uses. Anything rejected or unsupported keeps its runtime check.
- Start with a narrow fragment: scalars, slices, `ForCounted`/`While`, `if`, and wrapping arithmetic.
- Publish coverage as a number (for example "N/158 Target B deletions Lean-certified"). That matches Goal #5's "trusted base shrinking on a published curve".
- Turn `--lean` on by default once the fragment covers the hot paths.

### 2. Build the checker as a local assertion-map checker, not a general VC generator. As specified, the witness format can't cover what the Octagon proves.

**The issue.** The witness holds loop-head invariants plus one Farkas certificate per obligation. That leaves the Lean checker to run symbolic execution between loop heads. Without assertions at `if`/`match` merge points, the checker must either enumerate paths (exponential over consecutive branches) or rebuild the Octagon join, which is the very thing being removed from the trusted base. There is also a gap in the certificates themselves: the Octagon uses integer tight closure, so some facts it proves need a rounding (Chvátal–Gomory) step that a plain Farkas certificate can't express.

**Why it's fundamental.** This decides whether `checkFn_sound` is a modest proof or a months-long VC-generator mechanization, and whether 158/158 is reachable at all.

**Instead:** use result-certified abstract interpretation (the Besson/Jensen/Pichardie, Necula approach):
- The witness gives a conjunction of linear inequalities at every cut point: function entry, loop heads, merge points, after each call, and at `return`.
- The checker verifies each edge on its own: precondition ∧ one-step exact transfer ⇒ each postcondition inequality. Each implication is checked with Farkas plus an optional rounding divisor. Non-linear operations and call results become havoc within their type range.
- Checking is linear in program size. `checkFn_sound` becomes one induction over `evalStmt` with the assertion map as the invariant, plus `farkas_sound`.
- Write the Rust round-trip checker from Step 4.1 as this same algorithm, so it serves as the reference for the Lean version.

### 3. Step 4.0 patches five instances. It should close the two bug classes behind them.

**The issue.** The six findings split into two classes with different severity, and the plan lumps them together:
- **Deletion holes** (memory safety): Findings 1 and 2.2, where a check is marked deleted based on facts never established.
- **Claim holes** (false `PROVED` or `no_trap`, but the runtime check stays): Findings 2.1, 2.3 and 3.
  - I checked Finding 3. `emit_expr.rs:224-240` always emits `laser_i32_neg_checked`.
  - Checked arithmetic inside a `Cast` keeps its check because `unchecked` defaults to `false`.
  - The real defect is that `certified_no_trap` is computed as "no residuals" (`verify_t1.rs:99`) over a visitor with silent `_ => {}` arms (`verify_t1.rs:1086`, 238, 372).
  - The callee's `ensures:` is never assumed at call sites, so a false `ensures:` can't currently cause a deletion.
  - `decreases` is dropped by the parser for `for` loops (`parser_stmt.rs:172`). For `while` loops it is required (`laws.rs:910`) but never checked.

All of these were found by reading the code, after the 3-arm parity, the 200-fn generator, the 1,000-seed DST and the blind trials had all passed. The existing gates can't see this class of bug.

**Why it's fundamental.** Lean coverage will take months. Until then the default build trusts `verify_t1`, and nothing mechanical would catch hole #6.

**Instead:**
- **Fail-closed claims.** Compute `no_trap` from the IR (zero trap-capable nodes left checked), not from the absence of residuals. Report each contract clause as `proved`, `unsupported` or `unknown`, never a silent `PROVED`.
- **Exhaustive visitors.** Remove wildcard arms from the verifier's expression and statement visitors, so a new IR variant forces a decision.
- **A deletion-soundness oracle in the Edge-3 matrix.** Build an arm where every deleted site becomes a distinct `abort(UNSOUND_DELETION, site)`. Extend the generator to produce adversarial programs: false invariants, callers that violate a private `requires:`, `INT_MIN` negation, and arithmetic inside casts. This would have caught Findings 1 and 2.2 cheaply, and it keeps guarding whatever Lean doesn't yet cover.

### 4. `Semantics.lean` should be the executable defining semantics, run as a fourth differential arm. Otherwise the largest remaining trusted item stays untested.

**The issue.** The trusted base in §1.3 rests on fidelity between `Semantics.lean`, Pilot and `laser-emit-c`, plus a hand-written ~200-LOC `TypedIR → CheckIr` serializer. The plan says the Edge-3 matrix guards this, but the matrix never runs the Lean semantics.

**Why it's fundamental.** A machine-checked theorem about a model that differs from the compiled code proves nothing about the binary. Goal #5 (LLP 0000.000) says the language has one formal semantics, the checker is proved sound against it, and every implementation is held to it.

**Instead:** keep `evalStmt` fuel-indexed and executable, compile it with the checker, and run it as a fourth arm (Lean vs Pilot vs `-O0` C vs `-O3` C) over the 200-fn generator and Target B. This tests the serializer and the semantics' faithfulness at almost no extra cost. It also makes the Lean file the definition, rather than a private model inside the checker.

### 5. Check callee `requires:` at the call site, not in the callee "unless every caller proved it".

**The issue.** The RFC's fail-closed rule makes a callee's generated code depend on the verification results of all its callers. The callee's witness then depends on facts about other functions.

**Why it's fundamental.** It breaks per-function locality for the witness (a callee's deletions are sound only given proofs at every caller). It also ties codegen to call-graph analysis that Sunfish's cache keys don't capture.

**Instead:**
- Each call site proves `callee.requires[args/params]` as a local obligation. If it can't, it emits a `LASER_TRAP_CONTRACT` guard at that call site.
- The callee always assumes its own `requires:`.
- `@export_abi` and other externally callable entry points keep their entry guards.
- Callers may assume a callee's `ensures:` only once that clause is proved.

This is modular in the way Goal #5 asks ("reason about callees by contract") and maps one-to-one onto assertion-map obligations.

## The four forks

**Fork 1: whole-function checker vs VC-only checker.** Whole-function, since VC generation must leave the trusted base. A Rust VC generator would have the same bug class as Findings 1 and 2. But build it as the local cut-point checker from issue 2, not a general VC generator.

**Fork 2: compiled binary vs kernel replay.** Use the compiled `laser-lean-check` on the build path. Trusting `leanc` and the C compiler is the same class of trust you already accept for `-O3`. Kernel replay should be a sampled, asynchronous CI job; the 60-second gate rule requires that.
- The replay path must not use `native_decide`, which adds `Lean.ofReduceBool` and trusts the compiler again.
- For `decide`/`rfl` to be feasible, write `Checker.lean` from day one with structural recursion and no `partial` or well-founded definitions. Otherwise kernel replay will quietly turn out to be infeasible.

**Fork 3: sequencing.** Step 4.0 first, then Lean, and defer Tier-2 SMT. The real reason to defer SMT isn't that z3 is missing on this host: `NOT-DOING.md` excludes SMT solver integration unless the scope fence is explicitly moved, and no workload needs `forall`. I would move the `ibex3-laser-optin` re-sync to right after Step 4.0 as a hard gate, not leave it optional at 4.4:
- That branch carries artifacts generated before the param-passing and SBO fixes.
- Step 4.0 changes generated behavior: new `LASER_TRAP_CONTRACT` guards and trap-cleanup labels.
- The only real product integration is where that would show up.

**Fork 4: wrapping `+%`/`-%`.** I agree with the RFC:
- Model the operation exactly as modulo 2^w.
- Apply the promotion lemma (the result equals the exact sum or difference) only when a certificate proves no wrap.
- Otherwise havoc the value within its type range.

`verify_t1` must apply the identical rule (it is partly there already in step 1b at `verify_t1.rs:1179`), or witnesses for sites Rust proved won't check in Lean. The non-trapping path of a checked operation likewise gives the exact result.

## Verdict

**Needs revision.** The direction is right. Steps 4.1–4.3 need restructuring: the checker must decide deletions with incremental coverage, use a local assertion-map design, and execute its semantics as a differential arm. Step 4.0 should close the two bug classes rather than five instances.

**Confidence: 76**
