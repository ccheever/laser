import S4Shape.V2.RootJoint.RefusalWrites

-- @ref LLP 0002.003#118-s4-the-route — install the actual incremented refusal count only after all twelve output bytes are initialized.
namespace S4Shape.V2.RootJoint.Refusal.Increment
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem incF (i : Nat) (env : CoreRules.Symbolic.Env) (index : i < 20)
    (read : CoreRules.Symbolic.read env "$compoundPlace293" = .ok (u64 i)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals Scalar.readonly CoreRules.Symbolic.noLengths env Recovery.incPart =
      .ok (("$assignmentRhs294",u64 1)::env,none) := by
  rw [Recovery.incPart_shape]
  have guard := CoreRules.safe_size_add i 1 (by omega)
  simp only [u64] at read guard
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,CoreRules.Symbolic.read_cons,read,
    Scalar.readonly,decl_assignmentRhs294,guard,u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,
    Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,Value.asBool]

theorem setF (i : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "$compoundPlace293" = .ok (u64 i))
    (one : CoreRules.Symbolic.read env "$assignmentRhs294" = .ok (u64 1)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals Scalar.readonly CoreRules.Symbolic.noLengths env Recovery.setRef =
      .ok (("s@5117.nref",u64 (i+1))::env,none) := by
  rw [Recovery.setRef_shape]
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using CoreRules.unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  simp only [u64] at read one addition
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,read,one,Scalar.readonly,decl_s_5117_nref,Width.bits,
    addition,u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

@[simp] private theorem nref_decl : shapeRoot.locals.find? (fun d => decide (d.name = "s@5117.nref")) =
  some ⟨"s@5117.nref",.int .w64 .unsigned .size,"s@5117"⟩ := rfl

theorem incV (i : Nat) (env : Hoare.CoreRules.Symbolic.Env) (index : i < 20)
    (read : Hoare.CoreRules.Symbolic.read env "s@5117.nref" = .ok (u64 i)) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals Scalar.readonly Hoare.CoreRules.Symbolic.noLengths env Refusal.incPart =
      .ok (env,none) := by
  rw [Refusal.incPart_shape]
  have guard := Hoare.CoreRules.safe_size_add i 1 (by omega)
  simp only [u64] at read guard
  simp [incPartCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,read,
    guard,u64,Value.asBool,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem setV (i : Nat) (env : Hoare.CoreRules.Symbolic.Env)
    (read : Hoare.CoreRules.Symbolic.read env "s@5117.nref" = .ok (u64 i)) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals Scalar.readonly Hoare.CoreRules.Symbolic.noLengths env Refusal.setRef =
      .ok (("s@5117.nref",u64 (i+1))::env,none) := by
  rw [Refusal.setRef_shape]
  have addition : evalBinary .add .unsigned (u64 i) (u64 1) = .ok (u64 (i+1)) := by
    simpa only [u64,BitVec.ofNat_add] using Hoare.CoreRules.unsigned_add .w64 (BitVec.ofNat 64 i) (BitVec.ofNat 64 1)
  simp only [u64] at read addition
  simp [setRefCode,Hoare.CoreRules.Symbolic.exec,Hoare.CoreRules.Symbolic.eval,read,Scalar.readonly,
    addition,u64,Ty.accepts,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]


#print axioms incV
#print axioms setV
end S4Shape.V2.RootJoint.Refusal.Increment
