import S4Shape.V2.RootJoint.VariantFocusStores

-- @ref LLP 0002.003#118-s4-the-route — initialize both literal pushed Level fields and set the actual structural emit arguments.
namespace S4Shape.V2.RootJoint.Indentation.ChangeCode
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def pushCall : Stmt := right (right (right (right (right pushBranch))))
def pushFirst : Stmt := left pushBranch
def pushSecond : Stmt := left (right pushBranch)
def pushArgs1 : Stmt := left (right (right pushBranch))
def pushArgs2 : Stmt := left (right (right (right pushBranch)))
def pushArgs3 : Stmt := left (right (right (right (right pushBranch))))
theorem push_shapeV : pushBranch = .seq pushFirst (.seq pushSecond (.seq pushArgs1 (.seq pushArgs2 (.seq pushArgs3 pushCall)))) := rfl

def storedEnv (s : LexState) (count indent top finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("count@5214",u64 (count+1))::pushEnv s count indent top finish pos

@[simp] private theorem declCount : shapeRoot.locals.find? (fun d => decide (d.name = "count@5214")) =
  some ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩ := rfl

theorem push_first_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (s : LexState)
    (count indent top finish pos : Nat) (inside : count < 5793) :
    focusStoresRunV a pushProtected (pushEnv s count indent top finish pos,state) pushFirst =
      .ok ((pushEnv s count indent top finish pos,pushFirstModel a state count indent),none) := by
  have count64 : count < 2^64 := by omega
  have code : pushFirst = left pushBranchCode := rfl
  rw [code]
  simp (maxSteps := 1000000) [left,pushBranchCode,focusStoresRunV,Hoare.Symbolic.execTracked,Hoare.storeAtom,
    Hoare.Symbolic.eval,Hoare.Symbolic.read,pushProtected,admitProtected,tabProtected,levelLengths,levelsLookup,
    levelsRegion,levelAddress,LevelField.field,levelByte,levelBuffer,pushFirstModel,pushEnv,equalEnv,nestedEnv,
    LexState.values,Nat.mul_comm,u64,u32,Value.asBool,Value.asNat,Ty.accepts,Width.bits,instBEqWidth.beq,BEq.beq,
    Option.toExcept,unsigned_lt,Check.site,Bind.bind,Except.bind,Pure.pure,Except.pure,inside,Nat.mod_eq_of_lt count64]

def pushAttributes : Stmt := Stmt.seq (.store "levels" (.local "count@5214") "attributes" (.lit (.bool true))
  (.guard ⟨"lexer.lsr",255,9,[]⟩ "E_INDEX_OUT_OF_RANGE")) .skip
def pushAdvance : Stmt := Stmt.seq .skip (.seq
  (.guard (.safe .add .unsigned (.local "count@5214") (.lit (u64 1)) 0 9007199254740991)
    ⟨"lexer.lsr",256,9,[]⟩ "E_OVERFLOW")
  (.assign "count@5214" (.binary .add .unsigned (.local "count@5214") (.lit (u64 1)))))
def attributesModel (a : EntryInput) (state : Showcase.FragmentV1.State) (count : Nat) : Showcase.FragmentV1.State :=
  Hoare.storedState state (levelBuffer a) LevelField.attributes.field (levelByte a count 8) (.bool true) ⟨"lexer.lsr",255,9,[]⟩

theorem attributes_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (s : LexState)
    (count indent top finish pos : Nat) (inside : count < 5793) :
    focusStoresRunV a pushProtected (pushEnv s count indent top finish pos,state) pushAttributes =
      .ok ((pushEnv s count indent top finish pos,attributesModel a state count),none) := by
  have count64 : count < 2^64 := by omega
  simp [pushAttributes,focusStoresRunV,Hoare.Symbolic.execTracked,Hoare.storeAtom,Hoare.Symbolic.eval,Hoare.Symbolic.read,
    pushEnv,equalEnv,nestedEnv,LexState.values,levelLengths,levelsLookup,levelsRegion,levelAddress,
    LevelField.field,levelByte,levelBuffer,attributesModel,Nat.mul_comm,u64,Value.asNat,Width.bits,
    Ty.accepts,Check.site,inside,Nat.mod_eq_of_lt count64,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem seqTracked
    (first : Hoare.Symbolic.execTracked atom locals readonly lengths env firstStmt = .ok (middle,none))
    (second : Hoare.Symbolic.execTracked atom locals readonly lengths middle secondStmt = .ok (after,none)) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.seq firstStmt secondStmt) = .ok (after,none) := by
  simpa only [Hoare.Symbolic.execTracked,first,Bind.bind,Except.bind] using second

private theorem assignTracked
    (evaluated : Hoare.Symbolic.eval env.1 lengths expr = .ok value)
    (declared : locals.find? (·.name == dst) = some decl)
    (unprotected : dst ∉ readonly) (typed : decl.ty.accepts value = true) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.assign dst expr) =
      .ok (((dst,value)::env.1,env.2),none) := by
  simp only [Hoare.Symbolic.execTracked,evaluated,declared,unprotected,typed,Option.toExcept,
    Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

private theorem guardTracked (truth : Hoare.Symbolic.eval env.1 lengths expr = .ok (.bool true)) :
    Hoare.Symbolic.execTracked atom locals readonly lengths env (.guard expr site code) = .ok (env,none) := by
  simp only [Hoare.Symbolic.execTracked,truth,Value.asBool,Bind.bind,Except.bind,↓reduceIte,Pure.pure,Except.pure]

theorem advance_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (s : LexState)
    (count indent top finish pos : Nat) (inside : count < 5793) :
    focusStoresRunV a pushProtected (pushEnv s count indent top finish pos,state) pushAdvance =
      .ok ((storedEnv s count indent top finish pos,state),none) := by
  have safe : safeResult .add .unsigned (u64 count) (u64 1) 0 9007199254740991 = .ok true :=
    safe_size_add count 1 (by omega)
  have add : evalBinary .add .unsigned (u64 count) (u64 1) = .ok (u64 (count+1)) := by
    simpa only [u64,BitVec.ofNat_add] using unsigned_add .w64 (BitVec.ofNat 64 count) (BitVec.ofNat 64 1)
  have read : Hoare.Symbolic.read (pushEnv s count indent top finish pos) "count@5214" = .ok (u64 count) := rfl
  unfold focusStoresRunV pushAdvance
  apply seqTracked (middle := (pushEnv s count indent top finish pos,state))
  · rfl
  · apply seqTracked (middle := (pushEnv s count indent top finish pos,state))
    · apply guardTracked
      simp only [Hoare.Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure]
      rw [safe]
    · apply assignTracked (value := u64 (count+1)) (decl := ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩)
      · simpa only [Hoare.Symbolic.eval,read,Bind.bind,Except.bind,Pure.pure,Except.pure] using add
      · exact declCount
      · decide +kernel
      · rfl

theorem push_second_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (s : LexState)
    (count indent top finish pos : Nat) (inside : count < 5793) :
    focusStoresRunV a pushProtected (pushEnv s count indent top finish pos,pushFirstModel a state count indent) pushSecond =
      .ok ((storedEnv s count indent top finish pos,pushModel a state count indent),none) := by
  have code : pushSecond = .seq pushAttributes pushAdvance := rfl
  have first := attributes_execV a (pushFirstModel a state count indent) s count indent top finish pos inside
  have second := advance_execV a (pushModel a state count indent) s count indent top finish pos inside
  rw [code]
  unfold focusStoresRunV at first second ⊢
  rw [Hoare.Symbolic.execTracked,first]
  simpa only [Bind.bind,Except.bind,pushModel,pushFirstModel,attributesModel] using second

theorem push_stores_execV (a : EntryInput) (state : Showcase.FragmentV1.State) (s : LexState)
    (count indent top finish pos : Nat) (rest : List Task) (inside : count < 5793) :
    focusRun (focusStoresRunV a pushProtected) levelLengths emitRoute pushBranch rest
      (pushEnv s count indent top finish pos,state) =
      .ok ((storedEnv s count indent top finish pos,pushModel a state count indent),.stmt pushCall :: rest) := by
  rw [push_shapeV]
  have args1 : pushArgs1 = .seq .skip .skip := rfl
  have args2 : pushArgs2 = .skip := rfl
  have args3 : pushArgs3 = .skip := rfl
  unfold emitRoute
  rw [focusRun,push_first_execV a state s count indent top finish pos inside]
  simp only [Bind.bind,Except.bind,Option.isSome,Bool.false_eq_true,↓reduceIte]
  rw [focusRun,push_second_execV a state s count indent top finish pos inside]
  simp only [Bind.bind,Except.bind,Option.isSome,Bool.false_eq_true,↓reduceIte]
  rw [args1,args2,args3]
  rfl

#print axioms push_stores_execV
end S4Shape.V2.RootJoint.Indentation.ChangeCode
