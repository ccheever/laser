import Validator.Showcase.LexerCore.Rules.Paths

/-!
[inferred] Adapted from C1's in-progress rules (read 2026-10-25), for later deduplication.
[inferred] Small loop-administration laws, with annotation checks explicit.
The singleton unsigned rank rule covers common cursor loops without reducing
their bodies. Multiple ranks remain available through the original semantics.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — checked loop invariants and ranks.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules
variable {cond : Expr}

theorem step_loopHead (p : Program) (c : Config)
    (checks : checkClauses c.frame c.state ann.invariants = .ok none) :
    step p { c with todo := .loopHead prep cond ann body previous :: c.todo } =
      .next { c with todo := .stmt prep :: .loopTest prep cond ann body previous :: c.todo } := by
  simp only [step,perform,checks]; rfl

theorem step_loopTest_false (p : Program) (c : Config)
    (test : evalBool c.frame c.state cond = .ok false) :
    step p { c with todo := .loopTest prep cond ann body previous :: c.todo } = .next c := by
  simp only [step,perform,test]; rfl

theorem step_loopTest_true (p : Program) (c : Config) (r : Nat)
    (test : evalBool c.frame c.state cond = .ok true)
    (iteration : checkClauses c.frame c.state ann.iterationInvariants = .ok none)
    (checks : checkClauses c.frame c.state ann.rankChecks = .ok none)
    (extra : ann.extraRanks = []) (sign : rankSign c.frame ann.rank = .ok .unsigned)
    (measure : eval c.frame c.state ann.rank = .ok (.bits .w64 (BitVec.ofNat 64 r)))
    (bound : r < 2^64)
    (decrease : previous = none ∨ ∃ old, previous = some [old] ∧ r < old) :
    step p { c with todo := .loopTest prep cond ann body previous :: c.todo } =
      .next { c with todo := .stmt body :: .loopNext prep cond ann body [r] :: c.todo } := by
  rcases decrease with rfl | ⟨old,rfl,hlt⟩ <;>
    simp [step,perform,test,iteration,checks,extra,List.mapM,List.mapM.loop,sign,measure,Value.asInt,
      integer,Width.bits,Bind.bind,Except.bind,Pure.pure,Except.pure,BitVec.toNat_ofNat,
      Nat.mod_eq_of_lt bound,List.find?,BEq.beq,instBEqSignedness.beq,Signedness.ctorIdx]
  simp [show ¬old ≤ r from by omega]

theorem step_loopBreak (p : Program) (c : Config)
    (checks : checkClauses c.frame c.state ann.invariants = .ok none) :
    step p { c with todo := .loopBreak ann :: c.todo } = .next c := by
  simp only [step,perform,checks]; rfl

theorem step_loopNext (p : Program) (c : Config) :
    step p { c with todo := .loopNext prep cond ann body rank :: c.todo } =
      .next { c with todo := .loopHead prep cond ann body (some rank) :: c.todo } := rfl

theorem step_breakLoop (p : Program) (c : Config)
    (exit_ : loopExit false rest = .ok todo) :
    step p { c with todo := .stmt .breakLoop :: rest } = .next { c with todo := todo } := by
  simp only [step,perform,performStmt,exit_]; rfl

theorem step_continueLoop (p : Program) (c : Config)
    (exit_ : loopExit true rest = .ok todo) :
    step p { c with todo := .stmt .continueLoop :: rest } = .next { c with todo := todo } := by
  simp only [step,perform,performStmt,exit_]; rfl

#print axioms step_loopTest_true
end Validator.Showcase.FragmentV1.Hoare.CoreRules
