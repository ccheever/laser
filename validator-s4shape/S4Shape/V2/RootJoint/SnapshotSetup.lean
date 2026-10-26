import S4Shape.V2.RootJoint.SnapshotLoop

-- @ref LLP 0002.003#118-s4-the-route — finite scalar certificates around snapshot copying omit deleted variant locals.
namespace S4Shape.V2.RootJoint.SnapshotCopy.Setup
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def copySetupCode : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.seq
    (Stmt.assign "$rangeEnd169" (Expr.local "count@5214"))
    (Stmt.assign
      "j@6629"
      (Expr.lit
        (Value.bits (Width.w64) 0x0000000000000000#64))))
theorem copySetup_shape : SnapshotCopy.copySetup = copySetupCode := rfl

def cursorSetupCode : Stmt :=
Stmt.assign
  "$rangeCursor170"
  (Expr.lit
    (Value.bits (Width.w64) 0x0000000000000000#64))
theorem cursorSetup_shape : SnapshotCopy.cursorSetup = cursorSetupCode := rfl

def refusalSetupCode : Stmt :=
Stmt.seq
  (Stmt.skip)
  (Stmt.assign
    "refusal@6753"
    (Expr.lit
      (Value.bits (Width.w32) 0x00000000#32)))
theorem refusalSetup_shape : SnapshotCopy.refusalSetup = refusalSetupCode := rfl

def savedScalarsCode : Stmt :=
Stmt.seq
  (Stmt.assign "saved_count@6571" (Expr.local "count@5214"))
  (Stmt.seq
    (Stmt.skip)
    (Stmt.assign
      "saved_depth@6599"
      (Expr.local "s@5117.depth")))
theorem savedScalars_shape : SnapshotCopy.savedScalars = savedScalarsCode := rfl

def countInitCode : Stmt :=
Stmt.skip
theorem countInit_shape : SnapshotCopy.countInit = countInitCode := rfl

def indentAssignCode : Stmt :=
Stmt.assign
  "indent@6095"
  (Expr.binary
    (BinOp.sub)
    (Signedness.unsigned)
    (Expr.local "pos@5780")
    (Expr.local "s@5117.base"))
theorem indentAssign_shape : SnapshotCopy.indentAssign = indentAssignCode := rfl

@[simp] private theorem decl_rangeStart168F : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeStart168")) = some ⟨"$rangeStart168",.int .w64 .unsigned .size,"$rangeStart168"⟩ := rfl
@[simp] private theorem decl_rangeEnd169F : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeEnd169")) = some ⟨"$rangeEnd169",.int .w64 .unsigned .size,"$rangeEnd169"⟩ := rfl
@[simp] private theorem decl_j_6629F : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "j@6629")) = some ⟨"j@6629",.int .w64 .unsigned .size,"j@6629"⟩ := rfl
@[simp] private theorem decl_rangeCursor170F : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$rangeCursor170")) = some ⟨"$rangeCursor170",.int .w64 .unsigned .size,"$rangeCursor170"⟩ := rfl
@[simp] private theorem decl_initializer179F : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer179")) = some ⟨"$initializer179",.int .w32 .unsigned .machine,"$initializer179"⟩ := rfl
@[simp] private theorem decl_refusal_6753F : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "refusal@6753")) = some ⟨"refusal@6753",.int .w32 .unsigned .machine,"refusal@6753"⟩ := rfl
@[simp] private theorem decl_rangeEnd169V : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeEnd169")) = some ⟨"$rangeEnd169",.int .w64 .unsigned .size,"$rangeEnd169"⟩ := rfl
@[simp] private theorem decl_j_6629V : shapeRoot.locals.find? (fun d => decide (d.name = "j@6629")) = some ⟨"j@6629",.int .w64 .unsigned .size,"j@6629"⟩ := rfl
@[simp] private theorem decl_rangeCursor170V : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor170")) = some ⟨"$rangeCursor170",.int .w64 .unsigned .size,"$rangeCursor170"⟩ := rfl
@[simp] private theorem decl_refusal_6753V : shapeRoot.locals.find? (fun d => decide (d.name = "refusal@6753")) = some ⟨"refusal@6753",.int .w32 .unsigned .machine,"refusal@6753"⟩ := rfl

def setupV (count : Nat) : Symbolic.Env := [("j@6629",u64 0),("$rangeEnd169",u64 count)] ++ rangeEnv count

theorem setup_execF (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (rangeEnv count) Snapshot.copySetup = .ok (rangeAfter count,none) := by
  have code : Snapshot.copySetup = .seq (.assign "$rangeStart168" (.lit (u64 0)))
    (.seq (.assign "$rangeEnd169" (.local "count@5214")) (.assign "j@6629" (.local "$rangeStart168"))) := rfl
  rw [code]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,rangeEnv,rangeAfter,keep,u64,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem setup_execV (count : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (rangeEnv count) SnapshotCopy.copySetup = .ok (setupV count,none) := by
  rw [copySetup_shape]
  simp [copySetupCode,Symbolic.exec,Symbolic.eval,Symbolic.read,rangeEnv,setupV,keep,u64,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem cursor_execF (count : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals keep Symbolic.noLengths (rangeAfter count) Snapshot.cursorSetup =
      .ok (("$rangeCursor170",u64 0)::rangeAfter count,none) := by
  have code : Snapshot.cursorSetup = .assign "$rangeCursor170" (.local "$rangeStart168") := rfl
  rw [code]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,rangeAfter,rangeEnv,keep,u64,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem cursor_execV (count : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (setupV count) SnapshotCopy.cursorSetup =
      .ok (("$rangeCursor170",u64 0)::setupV count,none) := by
  rw [cursorSetup_shape]
  simp [cursorSetupCode,Symbolic.exec,Symbolic.eval,Symbolic.read,setupV,keep,u64,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem refusal_execF :
    Symbolic.exec LaserFragment.fn_935.locals refusalKeep Symbolic.noLengths [] Snapshot.refusalSetup =
      .ok ([("refusal@6753",u32 0),("$initializer179",u32 0)],none) := by
  have code : Snapshot.refusalSetup = .seq (.assign "$initializer179" (.lit (u32 0)))
    (.assign "refusal@6753" (.local "$initializer179")) := rfl
  rw [code]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,refusalKeep,keep,u32,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem refusal_execV :
    Symbolic.exec shapeRoot.locals refusalKeep Symbolic.noLengths [] SnapshotCopy.refusalSetup =
      .ok ([("refusal@6753",u32 0)],none) := by
  rw [refusalSetup_shape]
  simp [refusalSetupCode,Symbolic.exec,Symbolic.eval,Symbolic.read,refusalKeep,keep,u32,Ty.accepts,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

#print axioms setup_execV
#print axioms refusal_execV
end S4Shape.V2.RootJoint.SnapshotCopy.Setup
