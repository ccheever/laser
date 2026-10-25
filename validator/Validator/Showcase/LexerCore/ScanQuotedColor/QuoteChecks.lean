import Validator.Showcase.LexerCore.ScanQuotedColor.Transport

/-!
[inferred] The inner quoted loop checks the same cursor/end propositions as the outer loop.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — real invariant and rank checks.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false
variable {a : EntryInput}

theorem clauses_cons_ok :
    checkClauses f s (clause::clauses) = .ok none ↔
      evalBool f s clause.proposition = .ok true ∧ checkClauses f s clauses = .ok none := by
  cases h : evalBool f s clause.proposition with
  | error e => simp [checkClauses,h,Bind.bind,Except.bind]
  | ok flag => cases flag <;> simp [checkClauses,h,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem clauses_transfer (same : cs.map Clause.proposition = ds.map Clause.proposition)
    (success : checkClauses f s cs = .ok none) : checkClauses f s ds = .ok none := by
  induction cs generalizing ds with
  | nil =>
    cases ds with
    | nil => rfl
    | cons c ds => simp at same
  | cons c cs ih =>
    cases ds with
    | nil => simp at same
    | cons d ds =>
      obtain ⟨head,tail⟩ := List.cons.inj same
      obtain ⟨first,rest⟩ := clauses_cons_ok.mp success
      exact clauses_cons_ok.mpr ⟨by simpa only [head] using first,ih tail rest⟩

theorem quote_checks (src : Source a c) (pos finish : Nat)
    (ordered : pos ≤ finish) (bound : finish ≤ a.n)
    (reads : Inputs c [("i@1393",u64 pos),("end@1289",u64 finish)]) :
    checkClauses c.frame c.state quoteAnnotation.invariants = .ok none ∧
    checkClauses c.frame c.state quoteAnnotation.rankChecks = .ok none ∧
    eval c.frame c.state quoteAnnotation.rank = .ok (u64 (finish-pos)) := by
  refine ⟨clauses_transfer (by rfl) (invariant_checks src pos finish ordered bound reads),
    clauses_transfer (by rfl) (rank_checks src pos finish ordered bound reads),?_⟩
  have same : quoteAnnotation.rank = annotation.rank := rfl
  rw [same]
  exact rank_value src pos finish ordered bound reads

def quoteKeep : List Name := scanReadonly ++ ["c@1484","begin@1610"]
def quoteEnv (pos finish : Nat) : Symbolic.Env :=
  [("i@1393",u64 pos),("end@1289",u64 finish),("closed@2835",.bool false)]
def quotePrepEnv (pos finish : Nat) : Symbolic.Env :=
  [("$rhs214",u64 finish),("$lhs213",u64 pos)] ++ quoteEnv pos finish

theorem quote_prep_run :
    Symbolic.exec LaserFragment.fn_934.locals quoteKeep Symbolic.noLengths (quoteEnv pos finish) quotePrep =
      .ok (quotePrepEnv pos finish,none) := by rfl

theorem quote_test (pos finish : Nat) (bound : finish ≤ a.n) (ordered : pos ≤ finish)
    (maxInput : a.n ≤ 16777214) :
    Symbolic.eval (quotePrepEnv pos finish) Symbolic.noLengths quoteCondition =
      .ok (.bool (decide (pos < finish))) := by
  have hp : pos < 2^64 := by omega
  have hf : finish < 2^64 := by omega
  have shape : quoteCondition = .binary .lt .unsigned (.local "$lhs213") (.local "$rhs214") := rfl
  simp [shape,quotePrepEnv,Symbolic.eval,Symbolic.read,List.find?,
    u64,unsigned_lt .w64,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt hp,Nat.mod_eq_of_lt hf,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms quote_checks
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
