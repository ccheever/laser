import Validator.Showcase.LexerCore.RootIndentScan.PopRouting
import Validator.Showcase.LexerCore.RootIndentScan.FocusStores
import Validator.Showcase.LexerCore.RootIndentScan.StoreCertificates

/-!
[inferred] The attribute-only exception replaces one popped Level and restores
its count, without structural emission.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialized reinsertion stores and real count increment.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false
set_option linter.unusedSimpArgs false

def reinsertProtected : List Name := routeProtected.erase "count@5214"
def reinsertEnv (count indent : Nat) : Env := [("count@5214",u64 count),("indent@6095",u64 indent)]
def reinsertFirstEnv (count indent : Nat) : Env :=
  [("$index237",u64 count),("$assignmentRhs236",u64 indent),("$index235",u64 count)] ++ reinsertEnv count indent

def reinsertStoredEnv (count indent : Nat) : Env := [("$assignmentRhs238",.bool true)] ++ reinsertFirstEnv count indent

def reinsertAfterEnv (count indent : Nat) : Env :=
  [("count@5214",u64 (count+1)),("$assignmentRhs240",u64 1),("$compoundPlace239",u64 count)] ++ reinsertStoredEnv count indent

def reinsertFirstModel (a : EntryInput) (state : State) (count indent : Nat) : State :=
  Hoare.storedState state (levelBuffer a) LevelField.indent.field (levelByte a count 0) (u64 indent)
    ⟨"lexer.lsr",267,11,[]⟩
def reinsertModel (a : EntryInput) (state : State) (count indent : Nat) : State :=
  Hoare.storedState (reinsertFirstModel a state count indent) (levelBuffer a) LevelField.attributes.field
    (levelByte a count 8) (.bool true) ⟨"lexer.lsr",268,11,[]⟩

def reinsertFirst : Stmt := left reinsertBranch
def reinsertAttributes : Stmt := left (right reinsertBranch)
def reinsertIncrement : Stmt := right (right reinsertBranch)

theorem reinsert_first_exec (a : EntryInput) (state : State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRun a reinsertProtected (reinsertEnv count indent,state) reinsertFirst =
      .ok ((reinsertFirstEnv count indent,reinsertFirstModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  simp (maxSteps := 1000000) [focusStoresRun,reinsertFirst,reinsertBranch,afterPop,popRest,popBranch,popConditional,
    pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,afterSnapshot,lineTail,body,outer,
    left,right,trueArm,falseArm,LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,reinsertProtected,routeProtected,admitProtected,tabProtected,
    reinsertEnv,reinsertFirstEnv,reinsertFirstModel,levelsLookup,levelLengths,levelsRegion,levelAddress,LevelField.field,
    levelByte,levelBuffer,u64,Value.asBool,Value.asNat,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    unsigned_lt,inside,Nat.mod_eq_of_lt count64,Nat.mul_comm,Check.site,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem reinsert_attributes_exec (a : EntryInput) (state : State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRun a reinsertProtected (reinsertFirstEnv count indent,reinsertFirstModel a state count indent) reinsertAttributes =
      .ok ((reinsertStoredEnv count indent,reinsertModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  simp (maxSteps := 1000000) [focusStoresRun,reinsertAttributes,reinsertBranch,afterPop,popRest,popBranch,popConditional,
    pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,afterSnapshot,lineTail,body,outer,
    left,right,trueArm,falseArm,LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,reinsertProtected,routeProtected,admitProtected,tabProtected,
    reinsertEnv,reinsertFirstEnv,reinsertStoredEnv,reinsertModel,levelsLookup,levelLengths,levelsRegion,levelAddress,LevelField.field,
    levelByte,levelBuffer,u64,Value.asBool,Value.asNat,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    inside,Nat.mod_eq_of_lt count64,Nat.mul_comm,Check.site,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem reinsert_increment_exec (a : EntryInput) (state : State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRun a reinsertProtected (reinsertStoredEnv count indent,reinsertModel a state count indent) reinsertIncrement =
      .ok ((reinsertAfterEnv count indent,reinsertModel a state count indent),none) := by
  have safe := safe_size_add count 1 (by omega)
  have add : BitVec.ofNat 64 count + 1#64 = BitVec.ofNat 64 (count+1) := (BitVec.ofNat_add _ _).symm
  unfold focusStoresRun
  change Hoare.Symbolic.execTracked _ _ _ _ _ (.seq
    (.seq (.assign "$compoundPlace239" (.local "count@5214")) (.assign "$assignmentRhs240" (.lit (u64 1))))
    (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace239") (.local "$assignmentRhs240") 0 9007199254740991)
      ⟨"lexer.lsr",269,11,[]⟩ "E_OVERFLOW")
      (.assign "count@5214" (.binary .add .unsigned (.local "$compoundPlace239") (.local "$assignmentRhs240"))))) = _
  apply store_seq
  · apply store_seq
    · apply store_assign (value := u64 count) (decl := ⟨"$compoundPlace239",.int .w64 .unsigned .size,"$compoundPlace239"⟩)
      · simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,reinsertStoredEnv,reinsertFirstEnv,reinsertEnv,Option.toExcept]
      · rfl
      · decide
      · rfl
    · apply store_assign (value := u64 1) (decl := ⟨"$assignmentRhs240",.int .w64 .unsigned .size,"$assignmentRhs240"⟩)
      · rfl
      · rfl
      · decide
      · rfl
  · apply store_seq
    · apply store_guard
      simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,Option.toExcept,u64,safe,Bind.bind,Except.bind,Pure.pure,Except.pure]
    · apply store_assign (value := u64 (count+1)) (decl := ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩)
      · simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,Option.toExcept,u64,unsigned_add,add,Bind.bind,Except.bind,Pure.pure,Except.pure]
      · rfl
      · decide
      · rfl

theorem reinsert_stores_exec (a : EntryInput) (state : State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRun a reinsertProtected (reinsertEnv count indent,state) reinsertBranch =
      .ok ((reinsertAfterEnv count indent,reinsertModel a state count indent),none) := by
  have shape : reinsertBranch = .seq reinsertFirst (.seq reinsertAttributes reinsertIncrement) := rfl
  unfold focusStoresRun at *
  rw [shape]
  exact store_seq (reinsert_first_exec a state count indent inside)
    (store_seq (reinsert_attributes_exec a state count indent inside) (reinsert_increment_exec a state count indent inside))

theorem reinsert_model_bytes (a : EntryInput) (state : State) (count indent : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : count < 5793) :
    Hoare.ByteEffect (ByteRange a.scratch (16*count) 9) state (reinsertModel a state count indent) := by
  have addr0 := level_byte_nat a count 0 nowrap inside (by decide)
  have addr8 := level_byte_nat a count 8 nowrap inside (by decide)
  have first : Hoare.ByteEffect (ByteRange a.scratch (16*count) 9) state (reinsertFirstModel a state count indent) := by
    apply Hoare.ByteEffect.store _ _ _ _ _ _ rfl
    · simp only [LevelField.field,Ty.bytes,Width.bits,addr0]; omega
    · intro x lower upper; constructor <;> simp only [LevelField.field,Ty.bytes,Width.bits,addr0] at lower upper <;> omega
  apply first.trans
  apply Hoare.ByteEffect.store _ _ _ _ _ _ rfl
  · simp only [LevelField.field,Ty.bytes,addr8]; omega
  · intro x lower upper; constructor <;> simp only [LevelField.field,Ty.bytes,addr8] at lower upper <;> omega

#print axioms reinsert_stores_exec
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
