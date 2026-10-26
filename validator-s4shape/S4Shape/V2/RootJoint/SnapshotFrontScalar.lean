import S4Shape.V2.RootJoint.SnapshotStage

-- @ref LLP 0002.003#118-s4-the-route — exact scalar initialization before and after declaration handling in the joint snapshot.
namespace S4Shape.V2.RootJoint.SnapshotCopy.FrontScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit Snapshot Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

@[simp] private theorem indentF : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "indent@6095")) =
  some ⟨"indent@6095",.int .w64 .unsigned .size,"indent@6095"⟩ := rfl
@[simp] private theorem indentV : shapeRoot.locals.find? (fun d => decide (d.name = "indent@6095")) =
  some ⟨"indent@6095",.int .w64 .unsigned .size,"indent@6095"⟩ := rfl
@[simp] private theorem initializerF : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer166")) =
  some ⟨"$initializer166",.int .w64 .unsigned .size,"$initializer166"⟩ := rfl
@[simp] private theorem initializerDepthF : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "$initializer167")) =
  some ⟨"$initializer167",.int .w64 .unsigned .size,"$initializer167"⟩ := rfl
@[simp] private theorem countF : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "saved_count@6571")) =
  some ⟨"saved_count@6571",.int .w64 .unsigned .size,"saved_count@6571"⟩ := rfl
@[simp] private theorem countV : shapeRoot.locals.find? (fun d => decide (d.name = "saved_count@6571")) =
  some ⟨"saved_count@6571",.int .w64 .unsigned .size,"saved_count@6571"⟩ := rfl
@[simp] private theorem depthF : LaserFragment.fn_935.locals.find? (fun d => decide (d.name = "saved_depth@6599")) =
  some ⟨"saved_depth@6599",.int .w64 .unsigned .size,"saved_depth@6599"⟩ := rfl
@[simp] private theorem depthV : shapeRoot.locals.find? (fun d => decide (d.name = "saved_depth@6599")) =
  some ⟨"saved_depth@6599",.int .w64 .unsigned .size,"saved_depth@6599"⟩ := rfl

def indentInputF (indent : Nat) : Symbolic.Env := [("$initializer112",u64 indent)]
def indentInputV (base pos : Nat) : Symbolic.Env := [("pos@5780",u64 pos),("s@5117.base",u64 base)]

theorem indent_execF (indent : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals stateKeep Symbolic.noLengths (indentInputF indent) Snapshot.indentAssign =
      .ok (("indent@6095",u64 indent)::indentInputF indent,none) := by
  have code : Snapshot.indentAssign = .assign "indent@6095" (.local "$initializer112") := rfl
  rw [code]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,indentInputF,stateKeep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem indent_execV (base pos : Nat) (ordered : base ≤ pos) (bound : pos < 2^64) :
    Symbolic.exec shapeRoot.locals stateKeep Symbolic.noLengths (indentInputV base pos) SnapshotCopy.indentAssign =
      .ok (("indent@6095",u64 (pos-base))::indentInputV base pos,none) := by
  rw [Setup.indentAssign_shape]
  simp [Setup.indentAssignCode,Symbolic.exec,Symbolic.eval,Symbolic.read,indentInputV,stateKeep,LexState.names,
    u64,unsigned_sub,ofNat64_sub pos base bound ordered,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

def countInput (count depth : Nat) : Symbolic.Env := [("count@5214",u64 count),("s@5117.depth",u64 depth)]
def savedV (count depth : Nat) : Symbolic.Env := [("saved_depth@6599",u64 depth),("saved_count@6571",u64 count)] ++ countInput count depth

theorem count_execF (count depth : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals saveKeep Symbolic.noLengths (countInput count depth) Snapshot.countInit = .ok (setup2 count depth,none) := by
  have code : Snapshot.countInit = .assign "$initializer166" (.local "count@5214") := rfl
  rw [code]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,countInput,setup2,saveKeep,stateKeep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem count_execV (count depth : Nat) :
    Symbolic.exec shapeRoot.locals saveKeep Symbolic.noLengths (countInput count depth) SnapshotCopy.countInit =
      .ok (countInput count depth,none) := by rw [Setup.countInit_shape]; rfl

theorem saved_execF (count depth : Nat) :
    Symbolic.exec LaserFragment.fn_935.locals saveKeep Symbolic.noLengths (setup2 count depth) Snapshot.savedScalars =
      .ok (setup3 count depth,none) := by
  have code : Snapshot.savedScalars = .seq (.assign "saved_count@6571" (.local "$initializer166"))
    (.seq (.assign "$initializer167" (.local "s@5117.depth")) (.assign "saved_depth@6599" (.local "$initializer167"))) := rfl
  rw [code]
  simp [Symbolic.exec,Symbolic.eval,Symbolic.read,setup2,setup3,saveKeep,stateKeep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem saved_execV (count depth : Nat) :
    Symbolic.exec shapeRoot.locals saveKeep Symbolic.noLengths (countInput count depth) SnapshotCopy.savedScalars =
      .ok (savedV count depth,none) := by
  rw [Setup.savedScalars_shape]
  simp [Setup.savedScalarsCode,Symbolic.exec,Symbolic.eval,Symbolic.read,countInput,savedV,saveKeep,stateKeep,LexState.names,u64,Ty.accepts,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

#print axioms indent_execV
#print axioms saved_execV
end S4Shape.V2.RootJoint.SnapshotCopy.FrontScalar
