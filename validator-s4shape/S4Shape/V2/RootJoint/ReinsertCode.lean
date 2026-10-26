import S4Shape.V2.RootJoint.PopRouting
import Validator.Showcase.LexerCore.RootIndentScan.ReinsertPath

-- @ref LLP 0002.003#118-s4-the-route — actual literal reinsertion replaces the same initialized Level before restoring count.
namespace S4Shape.V2.RootJoint.Indentation.Pop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def reinsertCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.seq
      (Stmt.skip)
      (Stmt.seq
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 267, column := 11, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE")
        (Stmt.checkAccess
          "levels"
          (Expr.local "count@5214")
          ["indent"]
          true
          (Check.guard
            { file := "lexer.lsr", line := 267, column := 11, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.store
          "levels"
          (Expr.local "count@5214")
          "indent"
          (Expr.local "indent@6095")
          (Check.guard
            { file := "lexer.lsr", line := 267, column := 11, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE")))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.guard
          (Expr.binary
            (BinOp.lt)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.len "levels"))
          { file := "lexer.lsr", line := 268, column := 11, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))))
  (Stmt.seq
    (Stmt.seq
      (Stmt.checkAccess
        "levels"
        (Expr.local "count@5214")
        ["attributes"]
        true
        (Check.guard
          { file := "lexer.lsr", line := 268, column := 11, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.skip)
        (Stmt.store
          "levels"
          (Expr.local "count@5214")
          "attributes"
          (Expr.lit (Value.bool true))
          (Check.guard
            { file := "lexer.lsr", line := 268, column := 11, inlineFrames := [] }
            "E_INDEX_OUT_OF_RANGE"))))
    (Stmt.seq
      (Stmt.seq
        (Stmt.skip)
        (Stmt.skip))
      (Stmt.seq
        (Stmt.guard
          (Expr.safe
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64))
            0
            9007199254740991)
          { file := "lexer.lsr", line := 269, column := 11, inlineFrames := [] }
          "E_OVERFLOW")
        (Stmt.assign
          "count@5214"
          (Expr.binary
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "count@5214")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64)))))))
theorem reinsert_shapeV : reinsertV=reinsertCode := rfl

def reinsertFirstV : Stmt := left reinsertCode
def reinsertAttrV : Stmt := left (right reinsertCode)
def reinsertIncV : Stmt := right (right reinsertCode)
def reinsertEnvV (count indent : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("count@5214",u64 (count+1))::reinsertEnv count indent

theorem reinsert_firstV (a : EntryInput) (state : Showcase.FragmentV1.State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRunV a reinsertProtected (reinsertEnv count indent,state) reinsertFirstV =
      .ok ((reinsertEnv count indent,reinsertFirstModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  simp [reinsertFirstV,reinsertCode,left,focusStoresRunV,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,reinsertProtected,routeProtected,admitProtected,tabProtected,
    reinsertEnv,reinsertFirstModel,levelsLookup,levelLengths,levelsRegion,levelAddress,LevelField.field,
    levelByte,levelBuffer,u64,Value.asBool,Value.asNat,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    unsigned_lt,inside,Nat.mod_eq_of_lt count64,Nat.mul_comm,Check.site,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem reinsert_attrV (a : EntryInput) (state : Showcase.FragmentV1.State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRunV a reinsertProtected (reinsertEnv count indent,reinsertFirstModel a state count indent) reinsertAttrV =
      .ok ((reinsertEnv count indent,reinsertModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  simp [reinsertAttrV,reinsertCode,left,right,focusStoresRunV,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,reinsertProtected,routeProtected,admitProtected,tabProtected,
    reinsertEnv,reinsertModel,levelsLookup,levelLengths,levelsRegion,levelAddress,LevelField.field,
    levelByte,levelBuffer,u64,Value.asBool,Value.asNat,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    inside,Nat.mod_eq_of_lt count64,Nat.mul_comm,Check.site,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem reinsert_incV (a : EntryInput) (state : Showcase.FragmentV1.State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRunV a reinsertProtected (reinsertEnv count indent,state) reinsertIncV =
      .ok ((reinsertEnvV count indent,state),none) := by
  have safe : safeResult .add .unsigned (u64 count) (u64 1) 0 9007199254740991 = .ok true := safe_size_add count 1 (by omega)
  have add : evalBinary .add .unsigned (u64 count) (u64 1) = .ok (u64 (count+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 count) (BitVec.ofNat 64 1)
  have read : Hoare.Symbolic.read (reinsertEnv count indent) "count@5214" = .ok (u64 count) := rfl
  have shape : reinsertIncV = .seq (.seq .skip .skip) (.seq
    (.guard (.safe .add .unsigned (.local "count@5214") (.lit (u64 1)) 0 9007199254740991) ⟨"lexer.lsr",269,11,[]⟩ "E_OVERFLOW")
    (.assign "count@5214" (.binary .add .unsigned (.local "count@5214") (.lit (u64 1))))) := rfl
  unfold focusStoresRunV
  rw [shape]
  apply store_seq (middle := (reinsertEnv count indent,state))
  · rfl
  · apply store_seq (middle := (reinsertEnv count indent,state))
    · apply store_guard
      simp only [Hoare.Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure]
      rw [safe]
    · apply store_assign (value := u64 (count+1)) (decl := ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩)
      · simpa only [Hoare.Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure] using add
      · rfl
      · decide +kernel
      · rfl

theorem reinsert_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (count indent : Nat) (inside : count < 5793) :
    focusStoresRunV a reinsertProtected (reinsertEnv count indent,state) reinsertV =
      .ok ((reinsertEnvV count indent,reinsertModel a state count indent),none) := by
  have shape : reinsertV = .seq reinsertFirstV (.seq reinsertAttrV reinsertIncV) := rfl
  unfold focusStoresRunV at *
  rw [shape]
  exact store_seq (reinsert_firstV a state count indent inside)
    (store_seq (reinsert_attrV a state count indent inside) (reinsert_incV a (reinsertModel a state count indent) count indent inside))

#print axioms reinsert_execV
end S4Shape.V2.RootJoint.Indentation.Pop
