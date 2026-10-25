import Validator.Showcase.LexerCore.RootRecovery.Recovered

/-!
[inferred] A twentieth-refusal break still checks the frozen outer invariant.
Its actual base/count clauses follow from Current and the charged stack.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — annotation timing on an outer break.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

private theorem root_invariants_shape : annotation.invariants = [⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .le .unsigned (.local "s@5117.base") (.local "n@4773"))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 204, 20, []⟩⟩, ⟨(.andThen (.binary .le .unsigned (.local "s@5117.base") (.local "n@4773")) (.binary .le .unsigned (.local "n@4773") (.lit (.bits .w64 16777214)))), ⟨"lexer.lsr", 204, 20, []⟩⟩, ⟨(.andThen (.andThen (.lit (.bool true)) (.lit (.bool true))) (.orElse (.boolNot (.binary .ge .unsigned (.local "count@5214") (.lit (.bits .w64 1)))) (.andThen (.lit (.bool true)) (.lit (.bool true))))), ⟨"lexer.lsr", 204, 59, []⟩⟩, ⟨(.andThen (.binary .ge .unsigned (.local "count@5214") (.lit (.bits .w64 1))) (.binary .le .unsigned (.local "count@5214") (.lit (.bits .w64 5793)))), ⟨"lexer.lsr", 204, 59, []⟩⟩] := rfl

variable {a : EntryInput} {c : Config}

theorem root_clauses (current : Current a c s count) (stack : IndentStack a c a.scratch count paid) :
    checkClauses c.frame c.state annotation.invariants = .ok none := by
  have maxInput : a.n ≤ 16777214 := current.1.1.1.1
  have baseBound := current.2.2.2.1.2.2.2.2.1
  have lower := stack.1
  have upper := stack.2.1
  have nSmall : a.n < 2^64 := by omega
  have baseSmall : s.base < 2^64 := by omega
  have countSmall : count < 2^64 := by omega
  apply CoreRules.Symbolic.clauses_sound (agrees_of_inputs current.2.2.2.2.1)
    (CoreRules.Symbolic.noLengths_sound c.frame c.state) _ none
  simp [root_invariants_shape,CoreRules.Symbolic.clauses,CoreRules.Symbolic.eval,CoreRules.Symbolic.read,
    LexState.values,u64,CoreRules.unsigned_le,CoreRules.unsigned_ge,Width.bits,BitVec.toNat_ofNat,
    Nat.mod_eq_of_lt nSmall,Nat.mod_eq_of_lt baseSmall,Nat.mod_eq_of_lt countSmall,
    maxInput,baseBound,lower,upper,Value.asBool,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

end Validator.Showcase.FragmentV1.Lexer.RootSplit.Recovery
