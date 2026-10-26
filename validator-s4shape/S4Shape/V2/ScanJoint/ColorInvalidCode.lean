import S4Shape.V2.ScanJoint.ColorCounter

-- @ref LLP 0002.003#118-s4-the-route — invalid color lengths refuse before either lookahead call.
namespace S4Shape.V2.ScanJoint.Quoted.Color
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open Hoare.CoreRules.Symbolic
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def ValidCount (count : Nat) : Prop := count = 3 ∨ count = 4 ∨ count = 6 ∨ count = 8

theorem invalid_certificate (variant : Bool) (begin next finish count : Nat)
    (small : count ≤ 16777214) (invalid : ¬ ValidCount count) :
    ∃ out, pureExec (Identifier.locals variant) postKeep (countOut variant begin next finish count)
      (acceptPrep variant) = .ok (out,.normal) ∧
      Symbolic.eval out noLengths (acceptCondition variant) = .ok (.bool true) := by
  have n3 : count ≠ 3 := by intro h; exact invalid (Or.inl h)
  have n4 : count ≠ 4 := by intro h; exact invalid (Or.inr (Or.inl h))
  have n6 : count ≠ 6 := by intro h; exact invalid (Or.inr (Or.inr (Or.inl h)))
  have n8 : count ≠ 8 := by intro h; exact invalid (Or.inr (Or.inr (Or.inr h)))
  cases variant
  all_goals
    refine ⟨?_, ?_, ?_⟩
    rotate_left
    · change execControl _ _ _ _ _ _ = _
      repeat' first
      | joint_control_step
      | solve | simp (disch := omega) [*,countOut,countInitOut,countInput,
          ScanSplit.Quoted.colorCaptureInput,ScanSplit.Quoted.colorPostInput,
          postKeep,ScanSplit.Quoted.routeKeep,Scan.scanKeep,Scan.scanReadonly,
          Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,Ty.accepts,Value.asBool,
          Width.bits,u64,unsigned_eq,bits_beq,BitVec.toNat_ofNat,BitVec.toNat_eq,Nat.mod_eq_of_lt,Nat.reduceMod,Bind.bind,Except.bind,Pure.pure,Except.pure,
          BEq.beq,instBEqWidth.beq] <;> (first | rfl | omega | constructor <;> rfl)
      | solve | rfl
    · rfl

#print axioms invalid_certificate
end S4Shape.V2.ScanJoint.Quoted.Color
