import S4Shape.V2.RootJoint.TabSource

-- @ref LLP 0002.003#118-s4-the-route — execute literal tab refusal, classification reset and actual skipped scan.
namespace S4Shape.V2.RootJoint.Indentation.TabScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

@[simp] private theorem declBad : shapeRoot.locals.find? (fun d => decide (d.name = "bad_col@6782")) =
  some ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩ := rfl
@[simp] private theorem declRefusal : shapeRoot.locals.find? (fun d => decide (d.name = "refusal@6753")) =
  some ⟨"refusal@6753",.int .w32 .unsigned .machine,"refusal@6753"⟩ := rfl
@[simp] private theorem declSeen : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.seen")) =
  some ⟨"s@5117.seen",.int .w64 .unsigned .size,"s@5117"⟩ := rfl
@[simp] private theorem declFirst : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.first")) =
  some ⟨"s@5117.first",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl
@[simp] private theorem declSecond : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.second")) =
  some ⟨"s@5117.second",.int .w32 .unsigned .machine,"s@5117"⟩ := rfl

def indentEnv (s : LexState) (count indent : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.seen",u64 0),("refusal@6753",u32 1),("bad_col@6782",u32 1)] ++ tabEnv s count indent
def flagsEnv (s : LexState) (count indent : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.second",u32 0),("s@5117.first",u32 0)] ++ indentEnv s count indent

theorem indent_exec (s : LexState) (count indent : Nat) (flat : s.depth=0) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths (tabEnv s count indent) indentation =
      .ok (indentEnv s count indent,none) := by
  rw [indentation_shape]
  simp (maxSteps := 1000000) [indentationCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,tabProtected,Hoare.CoreRules.Symbolic.noLengths,
    tabEnv,indentEnv,LexState.values,flat,u64,u32,evalBinary,Value.asBool,Ty.accepts,Width.bits,instBEqWidth.beq,BEq.beq,
    instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem flags_exec (s : LexState) (count indent : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths (indentEnv s count indent) flags =
      .ok (flagsEnv s count indent,none) := by
  rw [flags_shape]
  simp [flagsCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,tabProtected,indentEnv,flagsEnv,Ty.accepts,Width.bits,
    BEq.beq,instBEqWidth.beq,u32,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem scan_exec (s : LexState) (count indent : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths (flagsEnv s count indent) Indentation.scanConditional =
      .ok (flagsEnv s count indent,none) := by
  rw [scanConditional_shape]
  simp [scanConditionalCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,tabProtected,flagsEnv,indentEnv,Ty.accepts,Width.bits,
    instBEqWidth.beq,u32,evalBinary,Value.asBool,BEq.beq,instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms indent_exec
#print axioms scan_exec
end S4Shape.V2.RootJoint.Indentation.TabScalar
