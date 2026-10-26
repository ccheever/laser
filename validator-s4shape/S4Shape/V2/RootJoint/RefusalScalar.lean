import S4Shape.V2.RootJoint.RefusalCode

-- @ref LLP 0002.003#118-s4-the-route — finite recovery scalar certificates retain only reads that exist in each literal frame.
namespace S4Shape.V2.RootJoint.Refusal.Scalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def readonly : List Name := ["n@4773","tok_cap@4807","pos@5780","end@5725","tab@5805"]
def leadV (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("count@5214",u64 count)::commonEnv a s old count depth next refusal badCol
def rangeV (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("j@8094",u64 0),("$rangeEnd273",u64 count)] ++ leadV a s old count depth next refusal badCol
def cursorV (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) : Hoare.CoreRules.Symbolic.Env :=
  ("$rangeCursor274",u64 0)::rangeV a s old count depth next refusal badCol

@[simp] private theorem declCountV : shapeRoot.locals.find? (fun d => decide (d.name = "count@5214")) =
  some ⟨"count@5214",.int .w64 .unsigned .size,"count@5214"⟩ := rfl
@[simp] private theorem declEndV : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeEnd273")) =
  some ⟨"$rangeEnd273",.int .w64 .unsigned .size,"$rangeEnd273"⟩ := rfl
@[simp] private theorem declCursorV : shapeRoot.locals.find? (fun d => decide (d.name = "$rangeCursor274")) =
  some ⟨"$rangeCursor274",.int .w64 .unsigned .size,"$rangeCursor274"⟩ := rfl
@[simp] private theorem declJV : shapeRoot.locals.find? (fun d => decide (d.name = "j@8094")) =
  some ⟨"j@8094",.int .w64 .unsigned .size,"j@8094"⟩ := rfl

theorem leadF (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    exec LaserFragment.fn_935.locals readonly noLengths (commonEnv a s old count depth next refusal badCol)
      Recovery.restoreLead = .ok (leadEnv a s old count depth next refusal badCol,none) := by
  have code : Recovery.restoreLead = .seq (.assign "$assignmentRhs271" (.local "saved_count@6571"))
    (.seq (.assign "count@5214" (.local "$assignmentRhs271")) (.assign "$rangeStart272" (.lit (u64 0)))) := rfl
  rw [code]
  simp [exec,Symbolic.eval,Symbolic.read,commonEnv,LexState.values,leadEnv,readonly,Ty.accepts,u64,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem lead (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    exec shapeRoot.locals readonly noLengths (commonEnv a s old count depth next refusal badCol)
      Refusal.restoreLead = .ok (leadV a s old count depth next refusal badCol,none) := by
  rw [restoreLead_shape]
  simp [restoreLeadCode,exec,Symbolic.eval,Symbolic.read,commonEnv,LexState.values,leadV,readonly,Ty.accepts,u64,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem rangeF (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    exec LaserFragment.fn_935.locals readonly noLengths (leadEnv a s old count depth next refusal badCol)
      Recovery.restoreRange = .ok (rangeEnv a s old count depth next refusal badCol,none) := by
  have code : Recovery.restoreRange = .seq (.assign "$rangeEnd273" (.local "count@5214"))
    (.assign "j@8094" (.local "$rangeStart272")) := rfl
  rw [code]
  simp [exec,Symbolic.eval,Symbolic.read,commonEnv,LexState.values,leadEnv,rangeEnv,readonly,Ty.accepts,u64,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem range (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    exec shapeRoot.locals readonly noLengths (leadV a s old count depth next refusal badCol)
      Refusal.restoreRange = .ok (rangeV a s old count depth next refusal badCol,none) := by
  rw [restoreRange_shape]
  simp [restoreRangeCode,exec,Symbolic.eval,Symbolic.read,commonEnv,LexState.values,leadV,rangeV,readonly,Ty.accepts,u64,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem cursorF (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    exec LaserFragment.fn_935.locals readonly noLengths (rangeEnv a s old count depth next refusal badCol)
      Recovery.restoreCursor = .ok (cursorEnv a s old count depth next refusal badCol,none) := by
  have code : Recovery.restoreCursor = .assign "$rangeCursor274" (.local "$rangeStart272") := rfl
  rw [code]
  simp [exec,Symbolic.eval,Symbolic.read,commonEnv,LexState.values,leadEnv,rangeEnv,cursorEnv,readonly,Ty.accepts,u64,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem cursor (a : EntryInput) (s : LexState) (old count depth next refusal badCol : Nat) :
    exec shapeRoot.locals readonly noLengths (rangeV a s old count depth next refusal badCol)
      Refusal.restoreCursor = .ok (cursorV a s old count depth next refusal badCol,none) := by
  rw [restoreCursor_shape]
  simp [restoreCursorCode,exec,Symbolic.eval,Symbolic.read,commonEnv,LexState.values,leadV,rangeV,cursorV,readonly,Ty.accepts,u64,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,BEq.beq,instBEqWidth.beq]

theorem params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly := by
  have code : LaserFragment.fn_935.params.flatMap paramNames = ["n@4773","tok_cap@4807"] := rfl
  rw [code]; simp [readonly]

#print axioms leadF
#print axioms cursor
end S4Shape.V2.RootJoint.Refusal.Scalar
