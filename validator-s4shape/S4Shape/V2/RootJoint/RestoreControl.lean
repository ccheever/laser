import S4Shape.V2.RootJoint.RefusalCode

-- @ref LLP 0002.003#118-s4-the-route — literal restoration headers omit the deleted range-start local.
namespace S4Shape.V2.RootJoint.Refusal.RestoreControl
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open RootMemory RootSplit RootSplit.Recovery RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def headerV (i count : Nat) : Symbolic.Env := [("$rangeCursor274",u64 i),("$rangeEnd273",u64 count)]

theorem prep_execV (i count : Nat) :
    Symbolic.exec shapeRoot.locals keep Symbolic.noLengths (headerV i count) CopyControl.prep =
      .ok (("j@8094",u64 i)::headerV i count,none) := by
  rw [CopyControl.prep_shape]
  apply Symbolic.pure_assign (value := u64 i) _ (by rfl) (by decide +kernel) rfl
  rfl

theorem checks (inputs : Inputs d (headerV i count)) : checkClauses d.frame d.state CopyControl.ann.invariants = .ok none := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [headerV])
  rw [CopyControl.invariants_shape]
  simp [checkClauses,evalBool,eval,cursor,u64,unsigned_ge,Value.asBool,Width.bits,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem condition (inputs : Inputs d (headerV i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    evalBool d.frame d.state CopyControl.test = .ok (decide (i < count)) := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [headerV])
  have finish := inputs ("$rangeEnd273",u64 count) (by simp [headerV])
  simp (disch := omega) [CopyControl.test_shape,evalBool,eval,cursor,finish,u64,unsigned_lt,Value.asBool,
    Width.bits,Nat.mod_eq_of_lt,Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem measure (inputs : Inputs d (headerV i count)) (bound : i ≤ count) (cap : count ≤ 5793) :
    eval d.frame d.state CopyControl.ann.rank = .ok (u64 (9007199254740991-i)) := by
  have cursor := inputs ("$rangeCursor274",u64 i) (by simp [headerV])
  have sub := ofNat64_sub 9007199254740991 i (by omega) (by omega)
  simp [CopyControl.rank_shape,eval,cursor,u64,unsigned_sub,sub,Bind.bind,Except.bind,Pure.pure,Except.pure]

#print axioms checks
end S4Shape.V2.RootJoint.Refusal.RestoreControl
