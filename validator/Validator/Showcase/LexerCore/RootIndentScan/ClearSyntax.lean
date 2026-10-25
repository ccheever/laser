import Validator.Showcase.LexerCore.RootIndentScan.DedentRanges
import Validator.Showcase.LexerCore.RootIndentScan.FocusStores
import Validator.Showcase.LexerCore.RootIndentScan.ClearMemory
import Validator.Showcase.LexerCore.RootIndentScan.DedentBody
import Validator.Showcase.LexerCore.RootIndentScan.StoreCertificates

/-!
[inferred] Actual single-iteration certificate for the attribute-clear range.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — bounded initialized Level updates and cursor progress.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def clearProtected : List Name := tabProtected ++ LexState.names "s@5117" ++
  ["indent@6095","refusal@6753","bad_col@6782","$rangeStart248","$rangeEnd249"]
def clearEnv (i : Nat) : Env := [("j@7724",u64 i),("$rangeCursor250",u64 i)]
def clearAfterEnv (i : Nat) : Env :=
  [("$rangeCursor250",u64 (i+1)),("$assignmentRhs252",.bool false),("$index251",u64 i)] ++ clearEnv i

theorem clear_body_exec (a : EntryInput) (state : State) (i : Nat) (inside : i < 5793) :
    focusStoresRun a clearProtected (clearEnv i,state) (loopBody clearLoop) =
      .ok ((clearAfterEnv i,clearModel a state i),none) := by
  have i64 : i < 2^64 := by omega
  have safe := safe_size_add i 1 (by omega)
  have add : BitVec.ofNat 64 i + 1#64 = BitVec.ofNat 64 (i+1) := (BitVec.ofNat_add _ _).symm
  unfold focusStoresRun
  change Hoare.Symbolic.execTracked _ _ _ _ _ (.seq (left (loopBody clearLoop))
    (.seq (.assign "$assignmentRhs252" (.lit (.bool false)))
      (.seq (.store "levels" (.local "$index251") "attributes" (.local "$assignmentRhs252")
        (.guard ⟨"lexer.lsr",275,13,[]⟩ "E_INDEX_OUT_OF_RANGE"))
        (.seq (.guard (.safe .add .unsigned (.local "$rangeCursor250") (.lit (u64 1)) 0 9007199254740991)
          ⟨"lexer.lsr",274,11,[]⟩ "E_OVERFLOW")
          (.assign "$rangeCursor250" (.binary .add .unsigned (.local "$rangeCursor250") (.lit (u64 1)))))))) = _
  apply store_seq (middle := (("$index251",u64 i)::clearEnv i,state))
  · simp (maxSteps := 1000000) [clearLoop,findIndentLoop,dedentBranch,
      afterPop,popRest,popBranch,popConditional,pushConditional,tabConditional,flatConditional,admission,
      indentationAndSeen,afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,loopBody,
      LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
      Hoare.Symbolic.eval,Hoare.Symbolic.read,clearEnv,clearProtected,tabProtected,LexState.names,
      levelLengths,levelsLookup,u64,Value.asBool,Value.asNat,Ty.accepts,Width.bits,BEq.beq,
      instBEqWidth.beq,Option.toExcept,unsigned_lt,Nat.mod_eq_of_lt i64,inside,Bind.bind,Except.bind,Pure.pure,Except.pure]
  · apply store_seq
    · apply store_assign (value := .bool false) (decl := ⟨"$assignmentRhs252",.bool,"$assignmentRhs252"⟩)
      · rfl
      · rfl
      · decide
      · rfl
    · apply store_seq (middle := (("$assignmentRhs252",.bool false)::("$index251",u64 i)::clearEnv i,clearModel a state i))
      · simp [Hoare.Symbolic.execTracked,Hoare.storeAtom,Hoare.Symbolic.eval,Hoare.Symbolic.read,
          clearEnv,levelsLookup,levelLengths,inside,u64,Value.asNat,Width.bits,Nat.mod_eq_of_lt i64,
          Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Check.site,
          clearModel,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,Nat.mul_comm]
      · apply store_seq
        · apply store_guard
          simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,clearEnv,Option.toExcept,u64,safe,Bind.bind,Except.bind,Pure.pure,Except.pure]
        · apply store_assign (value := u64 (i+1)) (decl := ⟨"$rangeCursor250",.int .w64 .unsigned .size,"$rangeCursor250"⟩)
          · simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,clearEnv,Option.toExcept,u64,unsigned_add,add,Bind.bind,Except.bind,Pure.pure,Except.pure]
          · rfl
          · decide
          · rfl

#print axioms clear_body_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
