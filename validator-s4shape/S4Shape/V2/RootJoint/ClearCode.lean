import S4Shape.V2.RootJoint.RangeLoop
import Validator.Showcase.LexerCore.RootIndentScan.ClearBody

-- @ref LLP 0002.003#118-s4-the-route — pin the actual literal clear range and execute its public attribute store and cursor update.
namespace S4Shape.V2.RootJoint.Indentation.Clear
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def loop : Stmt := (findIndentLoop "range@7720" Pop.dedentV).getD .skip
def code : JointRange.Code clearRangeCode where
  ann := loopAnn loop
  body := loopBody loop
  site := ⟨"lexer.lsr",274,11,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := by intro _; rfl
  cursorDecl := rfl

theorem loop_shape : loop = .while clearRangeCode.prep clearRangeCode.cond code.ann code.body := rfl

def bodyCode : Stmt :=
Stmt.seq
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.guard
        (Expr.binary
          (BinOp.lt)
          (Signedness.unsigned)
          (Expr.local "j@7724")
          (Expr.len "levels"))
        { file := "lexer.lsr", line := 275, column := 13, inlineFrames := [] }
        "E_INDEX_OUT_OF_RANGE")
      (Stmt.checkAccess
        "levels"
        (Expr.local "j@7724")
        ["attributes"]
        true
        (Check.guard
          { file := "lexer.lsr", line := 275, column := 13, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.seq
      (Stmt.store
        "levels"
        (Expr.local "j@7724")
        "attributes"
        (Expr.lit (Value.bool false))
        (Check.guard
          { file := "lexer.lsr", line := 275, column := 13, inlineFrames := [] }
          "E_INDEX_OUT_OF_RANGE"))
      (Stmt.seq
        (Stmt.guard
          (Expr.safe
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "$rangeCursor250")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64))
            0
            9007199254740991)
          { file := "lexer.lsr", line := 274, column := 11, inlineFrames := [] }
          "E_OVERFLOW")
        (Stmt.assign
          "$rangeCursor250"
          (Expr.binary
            (BinOp.add)
            (Signedness.unsigned)
            (Expr.local "$rangeCursor250")
            (Expr.lit
              (Value.bits
                (Width.w64)
                0x0000000000000001#64)))))))
theorem body_shape : code.body=bodyCode := rfl

def afterV (i : Nat) : Hoare.CoreRules.Symbolic.Env := ("$rangeCursor250",u64 (i+1))::clearEnv i

def guardCode : Stmt := left bodyCode
def storeCode : Stmt := .store "levels" (.local "j@7724") "attributes" (.lit (.bool false))
  (.guard ⟨"lexer.lsr",275,13,[]⟩ "E_INDEX_OUT_OF_RANGE")
def advanceCode : Stmt := right (right (right bodyCode))

theorem guard_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (i : Nat) (inside : i<5793) :
    focusStoresRunV a clearProtected (clearEnv i,state) guardCode = .ok ((clearEnv i,state),none) := by
  have i64 : i<2^64 := by omega
  simp [guardCode,left,bodyCode,focusStoresRunV,Hoare.Symbolic.execTracked,Hoare.storeAtom,Hoare.Symbolic.eval,Hoare.Symbolic.read,
    clearEnv,levelLengths,levelsLookup,u64,Value.asNat,Value.asBool,Width.bits,Nat.mod_eq_of_lt i64,
    inside,unsigned_lt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem store_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (i : Nat) (inside : i<5793) :
    focusStoresRunV a clearProtected (clearEnv i,state) storeCode = .ok ((clearEnv i,clearModel a state i),none) := by
  have i64 : i<2^64 := by omega
  simp [storeCode,focusStoresRunV,Hoare.Symbolic.execTracked,Hoare.storeAtom,Hoare.Symbolic.eval,Hoare.Symbolic.read,
    clearEnv,levelLengths,levelsLookup,u64,Value.asNat,Value.asBool,Width.bits,Nat.mod_eq_of_lt i64,
    inside,clearModel,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,Nat.mul_comm,Ty.accepts,Check.site,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem advance_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (i : Nat) (inside : i<5793) :
    focusStoresRunV a clearProtected (clearEnv i,state) advanceCode = .ok ((afterV i,state),none) := by
  have shape : advanceCode = .seq
    (.guard (.safe .add .unsigned (.local "$rangeCursor250") (.lit (u64 1)) 0 9007199254740991) ⟨"lexer.lsr",274,11,[]⟩ "E_OVERFLOW")
    (.assign "$rangeCursor250" (.binary .add .unsigned (.local "$rangeCursor250") (.lit (u64 1)))) := rfl
  have safe : safeResult .add .unsigned (u64 i) (u64 1) 0 9007199254740991 = .ok true := safe_size_add i 1 (by omega)
  have add : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  have read : Hoare.Symbolic.read (clearEnv i) "$rangeCursor250" = .ok (u64 i) := rfl
  unfold focusStoresRunV
  rw [shape]
  apply store_seq (middle := (clearEnv i,state))
  · apply store_guard
    simp only [Hoare.Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure]
    rw [safe]
  · apply store_assign (value := u64 (i+1)) (decl := ⟨"$rangeCursor250",.int .w64 .unsigned .size,"$rangeCursor250"⟩)
    · simpa only [Hoare.Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure] using add
    · rfl
    · decide +kernel
    · rfl

theorem body_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (i : Nat) (inside : i<5793) :
    focusStoresRunV a clearProtected (clearEnv i,state) code.body = .ok ((afterV i,clearModel a state i),none) := by
  have shape : code.body = .seq guardCode (.seq .skip (.seq storeCode advanceCode)) := rfl
  unfold focusStoresRunV at *
  rw [shape]
  exact store_seq (guard_execV a state i inside) (store_seq rfl
    (store_seq (store_execV a state i inside) (advance_execV a (clearModel a state i) i inside)))

#print axioms body_execV
end S4Shape.V2.RootJoint.Indentation.Clear
