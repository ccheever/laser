import Validator.Showcase.LexerCore.RootIndentScan.PopAnnotations
import Validator.Showcase.LexerCore.RootIndentScan.ReadPrefix

/-!
[observed] Frozen lexer.lsr:261 loads the current top indentation before each
pop test. [inferred] The checked prefix and rank facts support a finite loop proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized top reads and mathematical count rank.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def popPrepCode : Stmt :=
  .seq
    (.seq (.seq (.assign "$lhs208" (.local "indent@6095")) (.assign "$lhs209" (.local "count@5214")))
      (.seq (.assign "$rhs210" (.lit (u64 1)))
        (.guard (.safe .sub .unsigned (.local "$lhs209") (.local "$rhs210") 0 9007199254740991)
          ⟨"lexer.lsr",261,31,[]⟩ "E_OVERFLOW")))
    (.seq
      (.seq (.assign "$index211" (.binary .sub .unsigned (.local "$lhs209") (.local "$rhs210")))
        (.guard (.binary .lt .unsigned (.local "$index211") (.len "levels"))
          ⟨"lexer.lsr",261,24,[]⟩ "E_INDEX_OUT_OF_RANGE"))
      (.seq (.load "$loadField212" "levels" (.local "$index211") "indent"
        (.guard ⟨"lexer.lsr",261,24,[]⟩ "E_INDEX_OUT_OF_RANGE"))
        (.assign "$rhs213" (.local "$loadField212"))))

theorem pop_prep_shape : popPrep = popPrepCode := rfl

theorem pop_condition_shape : popCondition = .binary .lt .unsigned (.local "$lhs208") (.local "$rhs213") := rfl

def popTestEnv (count popped indent saved : Nat) (flag : Bool) : Env :=
  [("count@5214",u64 count),("popped@7117",u64 popped),("indent@6095",u64 indent),
   ("saved_count@6571",u64 saved),("only_attributes@7150",.bool flag)]

def popPreparedEnv (count popped indent saved top : Nat) (flag : Bool) : Env :=
  [("$rhs213",u64 top),("$loadField212",u64 top),("$index211",u64 (count-1)),
   ("$rhs210",u64 1),("$lhs209",u64 count),("$lhs208",u64 indent)] ++ popTestEnv count popped indent saved flag

 theorem pop_prep_exec (count popped indent saved top : Nat) (flag : Bool)
    (positive : 1 ≤ count) (bound : count ≤ 5793) :
    execWith (readAtom LaserFragment.fn_935.locals popProtected levelLengths (topFetch count top))
      LaserFragment.fn_935.locals popProtected levelLengths (popTestEnv count popped indent saved flag) popPrep =
      .ok (popPreparedEnv count popped indent saved top flag,none) := by
  have count64 : count < 2^64 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have inside : count-1 < 5793 := by omega
  have sub := ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  simp (maxSteps := 1000000) [pop_prep_shape,popPrepCode,execWith,readAtom,Symbolic.eval,Symbolic.read,
    LaserFragment.fn_935,popProtected,tabProtected,levelLengths,topFetch,popTestEnv,popPreparedEnv,
    Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Value.asNat,Value.asBool,Option.toExcept,
    unsigned_sub,unsigned_lt,sub,safe,u64,BitVec.toNat_ofNat,Nat.mod_eq_of_lt sub64,inside,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem pop_condition_exec (count popped indent saved top : Nat) (flag : Bool)
    (indent64 : indent < 2^64) (top64 : top < 2^64) :
    Symbolic.eval (popPreparedEnv count popped indent saved top flag) Symbolic.noLengths popCondition =
      .ok (.bool (decide (indent < top))) := by
  simp [pop_condition_shape,Symbolic.eval,Symbolic.read,popPreparedEnv,u64,Width.bits,unsigned_lt,
    BitVec.toNat_ofNat,Nat.mod_eq_of_lt indent64,Nat.mod_eq_of_lt top64,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem pop_rank_sign (c : Config) (live : LiveFrame LaserFragment.fn_935 c) :
    rankSign c.frame popAnnotation.rank = .ok .unsigned := by
  obtain ⟨binding,lookup,decl⟩ := binding_of_decl live.shape
    (show LaserFragment.fn_935.locals.find? (·.name == "count@5214") =
      some ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩ from rfl)
  simp [pop_annotation_shape,popAnnotationCode,rankSign,lookup,decl,Bind.bind,Except.bind,Pure.pure,Except.pure]

 theorem pop_rank_value (c : Config) (count : Nat)
    (input : c.frame.read c.state "count@5214" = .ok (u64 count)) :
    eval c.frame c.state popAnnotation.rank = .ok (u64 count) := by
  simpa only [pop_annotation_shape,popAnnotationCode,eval] using input

#print axioms pop_prep_exec
#print axioms pop_rank_sign
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
