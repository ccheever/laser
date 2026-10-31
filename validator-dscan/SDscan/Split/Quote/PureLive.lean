import SDscan.Split.Quote.LiveBits
import SDscan.Split.Quote.ScratchFrame
import SShape.Split.Control.Scalar

/-! [inferred] Unchanged scalar instructions preserve live-register
agreement even while dead x8 and v0–v5 values differ. Register read and write
sets are interpreted by the existing proved scalar instruction summaries.
-- @ref LLP 0002.003#34-producers — semantic continuation replay after a quote hit.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 SPromote.Static
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure RegisterAgree (mask : Nat) (s t : Arm64.State) : Prop where
  pc : s.pc = t.pc
  stack : s.sp = t.sp
  flags : s.flags = t.flags
  registers : LiveBits.Agree mask s t

theorem pure_vectors (instruction : Arm64.Instr) (supported : SPromote.PureSound.supported instruction = true)
    (s : Arm64.State) : (Arm64.exec instruction s).v = s.v := by
  cases instruction <;> simp only [SPromote.PureSound.supported] at supported
  all_goals try contradiction
  case addSub width sub flags d n rhs => cases flags <;> simp [Arm64.execAdd,State.write]
  case logical width op inv d n rhs => cases op <;> simp [Arm64.execLogical,State.write]
  case moveWide => simp [Arm64.execMoveWide,State.write]
  case bitfield => simp [Arm64.execBitfield,State.write]
  case bit => simp [Arm64.execBit,State.write]
  case shiftVar => change (s.write _ _ _).v = _; simp [State.write]
  case multiply => change (s.write _ _ _).v = _; simp [State.write]
  case select => change (s.write _ _ _).v = _; simp [State.write]

theorem pure_pc (instruction : Arm64.Instr) (supported : SPromote.PureSound.supported instruction = true)
    (s : Arm64.State) : (Arm64.exec instruction s).pc = s.pc+4 := by
  cases instruction <;> first | rfl | simp_all [SPromote.PureSound.supported]

theorem pure_live (instruction : Arm64.Instr) (summary : Effects)
    (effect : SPromote.Static.effects instruction = some summary)
    (supported : SPromote.PureSound.supported instruction = true)
    (reserved : ReservedInstruction instruction)
    (before after : Nat) (s t : Arm64.State) (same : RegisterAgree before s t)
    (inputs : 8 ∈ summary.uses → before.testBit 0 = true)
    (carryGP : after.testBit 0 = true → 8 ∉ summary.definitions → before.testBit 0 = true)
    (carryVector : ∀ i, i < 6 → after.testBit (i+1) = true → before.testBit (i+1) = true) :
    RegisterAgree after (Arm64.exec instruction s) (Arm64.exec instruction t) := by
  have equalInputs : SPromote.PureSound.EqualInputs summary.uses s t := by
    refine ⟨?_,fun _ => same.flags⟩
    intro r member
    by_cases eight : r.val = 8
    · apply same.registers.1 r
      exact Or.inr (inputs (eight ▸ member))
    · exact same.registers.1 r (Or.inl eight)
  have noWriteback := STune.Split.Control.scalar_no_writeback instruction supported
  refine ⟨?_,?_,?_,?_,?_⟩
  · rw [pure_pc instruction supported s,pure_pc instruction supported t,same.pc]
  · exact (reserved s).1.trans (same.stack.trans (reserved t).1.symm)
  · by_cases written : 32 ∈ summary.definitions
    · exact SPromote.PureSound.flags_congr instruction summary effect supported s t equalInputs same.stack written
    · rw [SPromote.ScalarFrame.flags_frame instruction summary effect supported s written,
        SPromote.ScalarFrame.flags_frame instruction summary effect supported t written]
      exact same.flags
  · intro r wanted
    by_cases written : r.val ∈ summary.definitions
    · exact SPromote.PureSound.output_congr instruction summary effect supported s t equalInputs same.stack r written
    · rw [SPromote.SummarySound.register_frame instruction summary effect noWriteback s r written,
        SPromote.SummarySound.register_frame instruction summary effect noWriteback t r written]
      apply same.registers.1 r
      rcases wanted with other | needed
      · exact Or.inl other
      · by_cases eight : r.val = 8
        · exact Or.inr (carryGP needed (eight ▸ written))
        · exact Or.inl eight
  · intro r wanted
    rw [pure_vectors instruction supported s,pure_vectors instruction supported t]
    apply same.registers.2 r
    rcases wanted with high | needed
    · exact Or.inl high
    · by_cases high : 6 ≤ r.val
      · exact Or.inl high
      · exact Or.inr (carryVector r.val (by omega) needed)

#print axioms pure_live
end SDscan.Split.Quote
