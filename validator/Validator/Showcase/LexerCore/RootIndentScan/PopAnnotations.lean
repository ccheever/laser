import Validator.Showcase.LexerCore.RootIndentScan.PopSyntax
import Validator.Showcase.LexerCore.Rules.Clauses

/-!
[observed] The frozen pop loop checks `1 ≤ count ≤ saved_count ≤ 5793`.
[inferred] Prove its actual clauses from the stack bounds before loop admission.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — real dedent annotation and rank checks.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def popAnnotationCode : LoopAnn :=
  ⟨"while@7182",
   [⟨.andThen
      (.andThen (.andThen (.lit (.bool true)) (.lit (.bool true)))
        (.orElse (.boolNot (.binary .ge .unsigned (.local "count@5214") (.lit (u64 1))))
          (.andThen (.lit (.bool true)) (.lit (.bool true)))))
      (.orElse (.boolNot (.andThen
        (.binary .ge .unsigned (.local "count@5214") (.lit (u64 1)))
        (.binary .le .unsigned (.local "count@5214") (.local "saved_count@6571"))))
        (.andThen (.lit (.bool true)) (.lit (.bool true)))),⟨"lexer.lsr",261,49,[]⟩⟩,
    ⟨.andThen (.andThen
      (.binary .ge .unsigned (.local "count@5214") (.lit (u64 1)))
      (.binary .le .unsigned (.local "count@5214") (.local "saved_count@6571")))
      (.binary .le .unsigned (.local "saved_count@6571") (.lit (u64 5793))),⟨"lexer.lsr",261,49,[]⟩⟩],
   .local "count@5214",⟨"lexer.lsr",261,9,[]⟩,
   [⟨.lit (.bool true),⟨"lexer.lsr",261,117,[]⟩⟩],[],[]⟩

theorem pop_annotation_shape : popAnnotation = popAnnotationCode := rfl

def popAnnotationEnv (count saved : Nat) : Env :=
  [("count@5214",u64 count),("saved_count@6571",u64 saved)]

 theorem pop_invariants_exec (count saved : Nat) (positive : 1 ≤ count)
    (within : count ≤ saved) (bound : saved ≤ 5793) :
    clauses (popAnnotationEnv count saved) Symbolic.noLengths popAnnotation.invariants = .ok none := by
  have count64 : count < 2^64 := by omega
  have saved64 : saved < 2^64 := by omega
  simp [pop_annotation_shape,popAnnotationCode,popAnnotationEnv,clauses,Symbolic.eval,Symbolic.read,
    Option.toExcept,Value.asBool,unsigned_ge,unsigned_le,u64,Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt count64,
    Nat.mod_eq_of_lt saved64,positive,within,bound,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem pop_invariants_checked (c : Config) (count saved : Nat)
    (inputs : Inputs c (popAnnotationEnv count saved))
    (positive : 1 ≤ count) (within : count ≤ saved) (bound : saved ≤ 5793) :
    checkClauses c.frame c.state popAnnotation.invariants = .ok none :=
  clauses_sound (agrees_of_inputs inputs) (Symbolic.noLengths_sound _ _) _ _
    (pop_invariants_exec count saved positive within bound)

 theorem pop_rank_checks (c : Config) : checkClauses c.frame c.state popAnnotation.rankChecks = .ok none := by
  rw [pop_annotation_shape]
  rfl

 theorem pop_iteration_checks (c : Config) : checkClauses c.frame c.state popAnnotation.iterationInvariants = .ok none := by
  rw [pop_annotation_shape]
  rfl

#print axioms pop_invariants_checked
#print axioms pop_rank_checks
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
