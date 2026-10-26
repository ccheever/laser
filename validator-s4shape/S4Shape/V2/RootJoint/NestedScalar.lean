import S4Shape.V2.RootJoint.NestedSource
import S4Shape.V2.RootJoint.VariantScanPrefix

-- @ref LLP 0002.003#118-s4-the-route — execute literal nested-line reset and scan admission without a second root simulation.
namespace S4Shape.V2.RootJoint.Indentation.NestedScalar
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

def indentEnv (s : LexState) (count finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.seen",u64 0),("bad_col@6782",u32 1)] ++ nestedEnv s count finish pos
def flagsEnv (s : LexState) (count finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.second",u32 0),("s@5117.first",u32 0)] ++ indentEnv s count finish pos

theorem indent_exec (s : LexState) (count finish pos : Nat) (positive : 0 < s.depth) (bound : s.depth < 2^64) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (nestedEnv s count finish pos) indentation = .ok (indentEnv s count finish pos,none) := by
  have ne : BitVec.ofNat 64 s.depth ≠ (0#64) := by
    intro h
    have hn := congrArg BitVec.toNat h
    simp only [BitVec.toNat_ofNat,Nat.mod_eq_of_lt bound,BitVec.toNat_zero] at hn
    omega
  rw [indentation_shape]
  simp (maxSteps := 1000000) [indentationCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,
    Hoare.CoreRules.Symbolic.read,tabProtected,Hoare.CoreRules.Symbolic.noLengths,nestedEnv,indentEnv,
    LexState.values,u64,u32,evalBinary,Value.asBool,Ty.accepts,Width.bits,instBEqWidth.beq,BEq.beq,
    instBEqBinOp.beq,BinOp.ctorIdx,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,ne]

theorem flags_exec (s : LexState) (count finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (indentEnv s count finish pos) flags = .ok (flagsEnv s count finish pos,none) := by
  rw [flags_shape]
  simp [flagsCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
    tabProtected,indentEnv,flagsEnv,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem prep_exec (s : LexState) (count finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (flagsEnv s count finish pos) scanPrepV = .ok (flagsEnv s count finish pos,none) := rfl

theorem condition (s : LexState) (count finish pos : Nat) :
    Hoare.CoreRules.Symbolic.eval (flagsEnv s count finish pos) Hoare.CoreRules.Symbolic.noLengths scanCondV = .ok (.bool true) := by
  have code : scanCondV = .binary .eq .unsigned (.local "refusal@6753") (.lit (u32 0)) := rfl
  rw [code]
  rfl

theorem args_exec (s : LexState) (count finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (flagsEnv s count finish pos) scanArgsV = .ok (flagsEnv s count finish pos,none) := rfl

#print axioms indent_exec
#print axioms flags_exec
#print axioms condition
end S4Shape.V2.RootJoint.Indentation.NestedScalar
