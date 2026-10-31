import SDscan.Split.Line.Join
import SPromote.PureSound
import SPromote.ScalarFrame

/-! [inferred] Reuse the predecessor's semantic scalar dependency lemmas
for unchanged instructions; vector demand is carried independently.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — syntactic liveness is consumed only through semantic dependency proofs.
-/
namespace SDscan.Split.Line
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem pure_effects (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects instruction = some summary) :
    effects instruction = (summary.uses,summary.definitions) := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at eligible <;> try contradiction
  all_goals simp only [effects,checked]

theorem write_gp_vector (state : Arm64.State) (d : Reg) (value : Addr) (stack : Bool) (r : Fin 32) :
    (state.writeX d value stack).v r = state.v r := by
  unfold Arm64.State.writeX
  split <;> first | rfl | (split <;> rfl)

attribute [local simp] write_gp_vector

theorem pure_vector (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (state : Arm64.State) (r : Fin 32) : (Arm64.exec instruction state).v r = state.v r := by
  cases instruction with
  | addSub w sub flags d n rhs =>
    change (execAdd state w sub flags d n rhs).v r = _
    cases flags <;> simp [execAdd,Arm64.State.write]
  | logical w op inv d n rhs =>
    change (execLogical state w op inv d n rhs).v r = _
    cases op <;> simp [execLogical,Arm64.State.write]
  | moveWide w op d imm amount =>
    change (execMoveWide state w op d imm amount).v r = _
    simp [execMoveWide,Arm64.State.write]
  | bitfield w signed d n rotate top =>
    change (execBitfield state w signed d n rotate top).v r = _
    simp [execBitfield,Arm64.State.write]
  | bit w op d n =>
    change (execBit state w op d n).v r = _
    simp [execBit,Arm64.State.write]
  | shiftVar w op d n m =>
    change (state.write w d _).v r = _
    simp [Arm64.State.write]
  | multiply w sub d n m a =>
    change (state.write w d _).v r = _
    simp [Arm64.State.write]
  | select w op d n m cond =>
    change (state.write w d _).v r = _
    simp [Arm64.State.write]
  | _ => simp only [SPromote.PureSound.supported] at eligible <;> contradiction

theorem pure_agree (instruction : Instr) (eligible : SPromote.PureSound.supported instruction = true)
    (summary : SPromote.Static.Effects) (checked : SPromote.Static.effects instruction = some summary)
    (beforeKeys afterKeys : List Nat) (source target : Arm64.State)
    (initial : Agree beforeKeys source target) (stack : source.sp = target.sp)
    (inputs : ∀ key ∈ summary.uses, key ∈ beforeKeys)
    (carried : ∀ key ∈ afterKeys, key ∉ summary.definitions → key ∈ beforeKeys)
    (vectors : ∀ r : Fin 32, 64+r.val ∈ afterKeys → 64+r.val ∈ beforeKeys) :
    Agree afterKeys (Arm64.exec instruction source) (Arm64.exec instruction target) := by
  have equalInputs : SPromote.PureSound.EqualInputs summary.uses source target :=
    ⟨fun r member => initial.1 r (inputs r.val member),fun member => initial.2.1 (inputs 32 member)⟩
  have noWriteback : SPromote.SummarySound.NoWriteback instruction := by
    cases instruction <;> simp_all [SPromote.PureSound.supported,SPromote.SummarySound.NoWriteback]
  refine ⟨?_,?_,?_⟩
  · intro r member
    by_cases written : r.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr instruction summary checked eligible source target equalInputs stack r written
    · rw [SPromote.SummarySound.register_frame instruction summary checked noWriteback source r written,
        SPromote.SummarySound.register_frame instruction summary checked noWriteback target r written]
      exact initial.1 r (carried r.val member written)
  · intro member
    by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr instruction summary checked eligible source target equalInputs stack written
    · rw [SPromote.ScalarFrame.flags_frame instruction summary checked eligible source written,
        SPromote.ScalarFrame.flags_frame instruction summary checked eligible target written]
      exact initial.2.1 (carried 32 member written)
  · intro r member
    rw [pure_vector instruction eligible source r,pure_vector instruction eligible target r]
    exact initial.2.2 r (vectors r member)

#print axioms pure_agree
end SDscan.Split.Line
