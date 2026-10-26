import S4Shape.V2.RootJoint.TopRead
import S4Shape.V2.RootJoint.VariantScanPrefix

-- @ref LLP 0002.003#118-s4-the-route — execute literal equal-indentation reset and scan admission without a second root simulation.
namespace S4Shape.V2.RootJoint.Indentation.EqualScalar
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules Hoare.CoreRules.Symbolic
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

@[simp] private theorem declTop1 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField188")) =
  some ⟨"$loadField188",.int .w64 .unsigned .size,"$loadField188"⟩ := rfl
@[simp] private theorem declTop2 : shapeRoot.locals.find? (fun d => decide (d.name = "$loadField204")) =
  some ⟨"$loadField204",.int .w64 .unsigned .size,"$loadField204"⟩ := rfl

def indentEnv (s : LexState) (count indent finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.seen",u64 0),("$loadField204",u64 indent),("$loadField188",u64 indent),("bad_col@6782",u32 1)] ++ equalEnv s count indent finish pos
def flagsEnv (s : LexState) (count indent finish pos : Nat) : Hoare.CoreRules.Symbolic.Env :=
  [("s@5117.second",u32 0),("s@5117.first",u32 0)] ++ indentEnv s count indent finish pos

theorem indent_exec (s : LexState) (count indent finish pos : Nat) (flat : s.depth = 0)
    (positive : 1 ≤ count) (countBound : count ≤ 5793) (indentBound : indent < 2^64) :
    Hoare.CoreRules.Symbolic.execWith
      (Hoare.CoreRules.Symbolic.readAtom shapeRoot.locals tabProtected levelLengths (topFetch count indent))
      shapeRoot.locals tabProtected levelLengths (equalEnv s count indent finish pos) indentation =
      .ok (indentEnv s count indent finish pos,none) := by
  have count64 : count < 2^64 := by omega
  have subBound : count-1 < 5793 := by omega
  have sub64 : count-1 < 2^64 := by omega
  have sub : BitVec.ofNat 64 count - BitVec.ofNat 64 1 = BitVec.ofNat 64 (count-1) :=
    ofNat64_sub count 1 count64 positive
  have safe := safe_size_sub count 1 positive (by omega)
  rw [indentation_shape]
  simp (maxSteps := 1000000) [indentationCode,Hoare.CoreRules.Symbolic.execWith,Hoare.CoreRules.Symbolic.readAtom,
    Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,tabProtected,equalEnv,indentEnv,nestedEnv,
    LexState.values,flat,topFetch,levelLengths,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,
    Value.asBool,Value.asNat,unsigned_eq,unsigned_sub,unsigned_lt,unsigned_gt,sub,safe,subBound,u64,u32,
    Nat.mod_eq_of_lt indentBound,Nat.mod_eq_of_lt count64,Nat.mod_eq_of_lt sub64,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem flags_exec (s : LexState) (count indent finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (indentEnv s count indent finish pos) flags = .ok (flagsEnv s count indent finish pos,none) := by
  rw [flags_shape]
  simp [flagsCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,Hoare.CoreRules.Symbolic.read,
    tabProtected,indentEnv,flagsEnv,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,u32,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem prep_exec (s : LexState) (count indent finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (flagsEnv s count indent finish pos) scanPrepV = .ok (flagsEnv s count indent finish pos,none) := rfl

theorem condition (s : LexState) (count indent finish pos : Nat) :
    Hoare.CoreRules.Symbolic.eval (flagsEnv s count indent finish pos) Hoare.CoreRules.Symbolic.noLengths scanCondV = .ok (.bool true) := by
  have code : scanCondV = .binary .eq .unsigned (.local "refusal@6753") (.lit (u32 0)) := rfl
  rw [code]
  rfl

theorem args_exec (s : LexState) (count indent finish pos : Nat) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals tabProtected Hoare.CoreRules.Symbolic.noLengths
      (flagsEnv s count indent finish pos) scanArgsV = .ok (flagsEnv s count indent finish pos,none) := rfl

#print axioms indent_exec
#print axioms flags_exec
#print axioms condition
end S4Shape.V2.RootJoint.Indentation.EqualScalar
