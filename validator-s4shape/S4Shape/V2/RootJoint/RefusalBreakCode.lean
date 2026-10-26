import S4Shape.V2.RootJoint.RefusalAdvance

-- @ref LLP 0002.003#118-s4-the-route — retain the consumed cursor assignment immediately before the actual twentieth-refusal break.
namespace S4Shape.V2.RootJoint.Refusal.Stop
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules
open RootMemory RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def firstV : Stmt := left Refusal.stopBody
def secondV : Stmt := left (right Refusal.stopBody)
theorem body_shapeF : Recovery.stopBody = .seq stopFirst (.seq stopSecond .breakLoop) := rfl
theorem body_shapeV : Refusal.stopBody = .seq firstV (.seq secondV .breakLoop) := rfl

theorem firstF (next : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "next@5638" = .ok (u64 next)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals Scalar.readonly CoreRules.Symbolic.noLengths env stopFirst =
      .ok (("$assignmentRhs297",u64 next)::env,none) := by
  have code : stopFirst = .assign "$assignmentRhs297" (.local "next@5638") := rfl
  rw [code]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,read,Scalar.readonly,decl_assignmentRhs297,
    u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem secondF (next : Nat) (env : CoreRules.Symbolic.Env)
    (read : CoreRules.Symbolic.read env "$assignmentRhs297" = .ok (u64 next)) :
    CoreRules.Symbolic.exec LaserFragment.fn_935.locals Scalar.readonly CoreRules.Symbolic.noLengths env stopSecond =
      .ok (("consumed@5293",u64 next)::env,none) := by
  have code : stopSecond = .assign "consumed@5293" (.local "$assignmentRhs297") := rfl
  rw [code]
  simp [CoreRules.Symbolic.exec,CoreRules.Symbolic.eval,read,Scalar.readonly,decl_consumed_5293,
    u64,Ty.accepts,Width.bits,BEq.beq,instBEqWidth.beq,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem first_execV (env : Hoare.CoreRules.Symbolic.Env) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals Scalar.readonly Hoare.CoreRules.Symbolic.noLengths env firstV =
      .ok (env,none) := rfl

theorem second_execV (next : Nat) (env : Hoare.CoreRules.Symbolic.Env)
    (read : Hoare.CoreRules.Symbolic.read env "next@5638" = .ok (u64 next)) :
    Hoare.CoreRules.Symbolic.exec shapeRoot.locals Scalar.readonly Hoare.CoreRules.Symbolic.noLengths env secondV =
      .ok (("consumed@5293",u64 next)::env,none) := by
  have code : secondV = .assign "consumed@5293" (.local "next@5638") := rfl
  rw [code]
  apply Hoare.CoreRules.Symbolic.pure_assign (value := u64 next) _ (by rfl) (by decide +kernel) rfl
  exact read

#print axioms second_execV
end S4Shape.V2.RootJoint.Refusal.Stop
