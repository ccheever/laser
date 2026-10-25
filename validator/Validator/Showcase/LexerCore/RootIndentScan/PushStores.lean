import Validator.Showcase.LexerCore.RootIndentScan.ChangedAdmission
import Validator.Showcase.LexerCore.RootIndentScan.FocusStores

/-!
[inferred] The real push writes both Level fields, increments count and sets
all four emit arguments before the call. Its slot bound comes from charge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — initialize a pushed Level before structural emission.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option Elab.async false
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def pushProtected : List Name := admitProtected.erase "count@5214" ++ ["bad_col@6782"]
def pushStoredEnv (s : LexState) (count indent top finish pos : Nat) : Env :=
  [("$callArgument199",u64 1),("$callArgument198",u64 s.base),("$callArgument197",u64 s.base),
   ("$callArgument196",u32 7),("count@5214",u64 (count+1)),("$assignmentRhs195",u64 1),
   ("$compoundPlace194",u64 count),("$assignmentRhs193",.bool true),("$index192",u64 count),
   ("$assignmentRhs191",u64 indent),("$index190",u64 count)] ++ pushAdmittedEnv s count indent top finish pos

def pushModel (a : EntryInput) (s : State) (count indent : Nat) : State :=
  Hoare.storedState (Hoare.storedState s (levelBuffer a) LevelField.indent.field (levelByte a count 0)
    (u64 indent) ⟨"lexer.lsr",254,9,[]⟩) (levelBuffer a) LevelField.attributes.field (levelByte a count 8)
      (.bool true) ⟨"lexer.lsr",255,9,[]⟩

def pushFirst : Stmt := left pushBranch
def pushSecond : Stmt := left (right pushBranch)
def pushArgsFirst : Stmt := left (right (right pushBranch))
def pushArgsSecond : Stmt := left (right (right (right pushBranch)))
def pushArgsThird : Stmt := left (right (right (right (right pushBranch))))
def pushFirstEnv (s : LexState) (count indent top finish pos : Nat) : Env :=
  [("$assignmentRhs193",.bool true),("$index192",u64 count),
   ("$assignmentRhs191",u64 indent),("$index190",u64 count)] ++ pushAdmittedEnv s count indent top finish pos
def pushSecondEnv (s : LexState) (count indent top finish pos : Nat) : Env :=
  [("count@5214",u64 (count+1)),("$assignmentRhs195",u64 1),("$compoundPlace194",u64 count)] ++
    pushFirstEnv s count indent top finish pos

def pushFirstModel (a : EntryInput) (state : State) (count indent : Nat) : State :=
  Hoare.storedState state (levelBuffer a) LevelField.indent.field (levelByte a count 0)
    (u64 indent) ⟨"lexer.lsr",254,9,[]⟩

theorem push_first_exec (a : EntryInput) (state : State) (s : LexState)
    (count indent top finish pos : Nat) (inside : count < 5793) :
    focusStoresRun a pushProtected (pushAdmittedEnv s count indent top finish pos,state) pushFirst =
      .ok ((pushFirstEnv s count indent top finish pos,pushFirstModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  simp (maxSteps := 1000000) [focusStoresRun,pushFirst,pushSecond,pushArgsFirst,pushArgsSecond,pushArgsThird,
    pushBranch,pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,
    afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,pushProtected,admitProtected,tabProtected,
    levelLengths,levelsLookup,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,
    pushModel,pushFirstModel,pushFirstEnv,pushSecondEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,
    Nat.mul_comm,u64,u32,Value.asBool,Value.asNat,Ty.accepts,Width.bits,
    instBEqWidth.beq,BEq.beq,Option.toExcept,unsigned_lt,unsigned_add,Check.site,
    Bind.bind,Except.bind,Pure.pure,Except.pure,inside,Nat.mod_eq_of_lt count64]

private theorem tracked_seq
    (first : Hoare.Symbolic.execTracked atom locals readonly lengths env firstStmt = .ok (middle,none))
    (second : Hoare.Symbolic.execTracked atom locals readonly lengths middle secondStmt = .ok (after,none)) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.seq firstStmt secondStmt) = .ok (after,none) := by
  simpa only [Hoare.Symbolic.execTracked,first,Bind.bind,Except.bind] using second

private theorem tracked_assign
    (evaluated : Hoare.Symbolic.eval env.1 lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.assign dst expr) =
      .ok (((dst,value)::env.1,env.2),none) := by
  simp only [Hoare.Symbolic.execTracked,evaluated,declared,unprotected,typed,Option.toExcept,
    Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

private theorem tracked_guard (truth : Hoare.Symbolic.eval env.1 lengths expr = .ok (.bool true)) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [Hoare.Symbolic.execTracked,truth,Value.asBool,Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

theorem push_second_exec (a : EntryInput) (state : State) (s : LexState)
    (count indent top finish pos : Nat) (inside : count < 5793) :
    focusStoresRun a pushProtected (pushFirstEnv s count indent top finish pos,pushFirstModel a state count indent) pushSecond =
      .ok ((pushSecondEnv s count indent top finish pos,pushModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  have add := safe_size_add count 1 (by omega)
  have added : BitVec.ofNat 64 count + 1#64 = BitVec.ofNat 64 (count+1) := (BitVec.ofNat_add _ _).symm
  unfold focusStoresRun
  change Hoare.Symbolic.execTracked _ _ _ _ _ (.seq
    (.seq (.store "levels" (.local "$index192") "attributes" (.local "$assignmentRhs193")
      (.guard ⟨"lexer.lsr",255,9,[]⟩ "E_INDEX_OUT_OF_RANGE"))
      (.assign "$compoundPlace194" (.local "count@5214")))
    (.seq (.assign "$assignmentRhs195" (.lit (u64 1)))
      (.seq (.guard (.safe .add .unsigned (.local "$compoundPlace194") (.local "$assignmentRhs195") 0 9007199254740991)
        ⟨"lexer.lsr",256,9,[]⟩ "E_OVERFLOW")
        (.assign "count@5214" (.binary .add .unsigned (.local "$compoundPlace194") (.local "$assignmentRhs195")))))) = _
  apply tracked_seq (middle := (("$compoundPlace194",u64 count)::pushFirstEnv s count indent top finish pos,pushModel a state count indent))
  · apply tracked_seq (middle := (pushFirstEnv s count indent top finish pos,pushModel a state count indent))
    · simp [Hoare.Symbolic.execTracked,Hoare.storeAtom,Hoare.Symbolic.eval,Hoare.Symbolic.read,
        pushFirstEnv,levelsLookup,levelLengths,inside,u64,Value.asNat,Width.bits,Nat.mod_eq_of_lt count64,
        Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Check.site,
        pushFirstModel,pushModel,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,Nat.mul_comm]
    · apply tracked_assign (value := u64 count) (decl := ⟨"$compoundPlace194",.int .w64 .unsigned .size,"$compoundPlace194"⟩)
      · simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,pushFirstEnv,pushAdmittedEnv,equalEnv,nestedEnv,Option.toExcept]
      · rfl
      · decide
      · rfl
  · apply tracked_seq
    · apply tracked_assign (value := u64 1) (decl := ⟨"$assignmentRhs195",.int .w64 .unsigned .size,"$assignmentRhs195"⟩)
      · rfl
      · rfl
      · decide
      · rfl
    · apply tracked_seq
      · apply tracked_guard
        simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,Option.toExcept,u64,add,Bind.bind,Except.bind,Pure.pure,Except.pure]
      · apply tracked_assign (value := u64 (count+1)) (decl := ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩)
        · simp [Hoare.Symbolic.eval,Hoare.Symbolic.read,Option.toExcept,u64,unsigned_add,added,Bind.bind,Except.bind,Pure.pure,Except.pure]
        · rfl
        · decide
        · rfl

theorem push_arguments_first (a : EntryInput) (env : Env) (model : State) (base : Nat)
    (read : Hoare.Symbolic.read env "s@5117.base" = .ok (u64 base)) :
    focusStoresRun a pushProtected (env,model) pushArgsFirst =
      .ok ((("$callArgument197",u64 base)::("$callArgument196",u32 7)::env,model),none) := by
  simp only [Hoare.Symbolic.read,BEq.beq,Option.toExcept,u64] at read
  simp (maxSteps := 1000000) [focusStoresRun,pushFirst,pushSecond,pushArgsFirst,pushArgsSecond,pushArgsThird,
    pushBranch,pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,
    afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,pushProtected,admitProtected,tabProtected,
    levelLengths,levelsLookup,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,
    pushModel,pushFirstModel,pushFirstEnv,pushSecondEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,
    Nat.mul_comm,u64,u32,Value.asBool,Value.asNat,Ty.accepts,Width.bits,
    instBEqWidth.beq,BEq.beq,Option.toExcept,unsigned_lt,unsigned_add,Check.site,
    Bind.bind,Except.bind,Pure.pure,Except.pure,read]

theorem push_arguments_second (a : EntryInput) (env : Env) (model : State) (base : Nat)
    (read : Hoare.Symbolic.read env "s@5117.base" = .ok (u64 base)) :
    focusStoresRun a pushProtected (env,model) pushArgsSecond =
      .ok ((("$callArgument198",u64 base)::env,model),none) := by
  simp only [Hoare.Symbolic.read,BEq.beq,Option.toExcept,u64] at read
  simp (maxSteps := 1000000) [focusStoresRun,pushFirst,pushSecond,pushArgsFirst,pushArgsSecond,pushArgsThird,
    pushBranch,pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,
    afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,pushProtected,admitProtected,tabProtected,
    levelLengths,levelsLookup,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,
    pushModel,pushFirstModel,pushFirstEnv,pushSecondEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,
    Nat.mul_comm,u64,u32,Value.asBool,Value.asNat,Ty.accepts,Width.bits,
    instBEqWidth.beq,BEq.beq,Option.toExcept,unsigned_lt,unsigned_add,Check.site,
    Bind.bind,Except.bind,Pure.pure,Except.pure,read]

theorem push_arguments_third (a : EntryInput) (env : Env) (model : State) :
    focusStoresRun a pushProtected (env,model) pushArgsThird =
      .ok ((("$callArgument199",u64 1)::env,model),none) := by
  simp (maxSteps := 1000000) [focusStoresRun,pushFirst,pushSecond,pushArgsFirst,pushArgsSecond,pushArgsThird,
    pushBranch,pushConditional,tabConditional,flatConditional,admission,indentationAndSeen,
    afterSnapshot,lineTail,body,outer,left,right,trueArm,falseArm,
    LaserFragment.fn_935,LaserFragment.stmt_935_0,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,pushProtected,admitProtected,tabProtected,
    levelLengths,levelsLookup,levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,
    pushModel,pushFirstModel,pushFirstEnv,pushSecondEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,
    Nat.mul_comm,u64,u32,Value.asBool,Value.asNat,Ty.accepts,Width.bits,
    instBEqWidth.beq,BEq.beq,Option.toExcept,unsigned_lt,unsigned_add,Check.site,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem push_stores_exec (a : EntryInput) (state : State) (s : LexState)
    (count indent top finish pos : Nat) (rest : List Task) (inside : count < 5793) :
    focusRun (focusStoresRun a pushProtected) levelLengths emitRoute pushBranch rest
      (pushAdmittedEnv s count indent top finish pos,state) =
      .ok ((pushStoredEnv s count indent top finish pos,pushModel a state count indent),.stmt pushCall :: rest) := by
  have readBase : Hoare.Symbolic.read (pushSecondEnv s count indent top finish pos) "s@5117.base" = .ok (u64 s.base) := by
    simp [Hoare.Symbolic.read,pushSecondEnv,pushFirstEnv,pushAdmittedEnv,equalEnv,nestedEnv,LexState.values,Option.toExcept]
  have shape : pushBranch = .seq pushFirst (.seq pushSecond (.seq pushArgsFirst (.seq pushArgsSecond (.seq pushArgsThird pushCall)))) := rfl
  rw [shape]
  simp only [emitRoute,focusRun,push_first_exec a state s count indent top finish pos inside,
    Bind.bind,Except.bind,Option.isSome,Bool.false_eq_true,↓reduceIte,
    push_second_exec a state s count indent top finish pos inside,
    push_arguments_first a _ _ s.base readBase]
  rw [push_arguments_second a _ _ s.base (by simpa [Hoare.Symbolic.read] using readBase)]
  simp only [Bind.bind,Except.bind,Option.isSome,Bool.false_eq_true,↓reduceIte,push_arguments_third]
  rfl

theorem push_model_bytes (a : EntryInput) (s : State) (count indent : Nat)
    (nowrap : a.scratch.toNat+5793*16 ≤ 2^64) (inside : count < 5793) :
    Hoare.ByteEffect (ByteRange a.scratch (16*count) 9) s (pushModel a s count indent) := by
  have addr0 := level_byte_nat a count 0 nowrap inside (by decide)
  have addr8 := level_byte_nat a count 8 nowrap inside (by decide)
  have first : Hoare.ByteEffect (ByteRange a.scratch (16*count) 9) s
      (Hoare.storedState s (levelBuffer a) LevelField.indent.field (levelByte a count 0) (u64 indent) ⟨"lexer.lsr",254,9,[]⟩) := by
    apply Hoare.ByteEffect.store _ _ _ _ _ _ rfl
    · simp only [LevelField.field,Ty.bytes,Width.bits,addr0]; omega
    · intro x lower upper; constructor <;> simp only [LevelField.field,Ty.bytes,Width.bits,addr0] at lower upper <;> omega
  apply first.trans
  apply Hoare.ByteEffect.store _ _ _ _ _ _ rfl
  · simp only [LevelField.field,Ty.bytes,addr8]; omega
  · intro x lower upper; constructor <;> simp only [LevelField.field,Ty.bytes,addr8] at lower upper <;> omega

#print axioms push_stores_exec
#print axioms push_model_bytes
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
