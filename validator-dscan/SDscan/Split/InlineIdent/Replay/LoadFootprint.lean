import SDscan.Split.InlineIdent.Replay.RootInstruction
import SDscan.Split.InlineIdent.Replay.ReadFootprint

/-! [inferred] Every actual original scalar load has a replay-readable footprint.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — combine actual old read provenance, checked frame homes and the reached special root byte.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_load_footprint (old : SShape.Run) (head tail : List Instr) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (split : old.shaped = head++.memory true size rt rn mode::tail)
    (number : Nat) (facts : ReplayFacts number) (helper : (replayRow number).index ≠ 1832)
    (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory true size rt rn mode)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*(replayRow number).index))
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory true size rt rn mode) = some (uses,definitions)) :
    ∀ byte, byte < size.bytes → ReplayReadByte old.a (replayRow number).live
      ((Arm64.address (Word.execute head old.target).machine rn mode).1+BitVec.ofNat 64 byte) := by
  by_cases isFrame : rn = (6#5)
  · subst rn
    have form := replay_source_memory_form (replayRow number).index facts.indexBound
    rw [actual] at form
    obtain ⟨off,rfl,rfl,_⟩ := replay_frame_memory_form true size rt mode form
    exact replay_frame_read_footprint old head tail rt off split number facts helper inlineSite actual uses definitions raw
  · by_cases special : Instr.memory true size rt rn mode = .memory true .b 0 1 (.reg 13 .uxtx 0)
    · obtain ⟨_,rfl,rfl,rfl,rfl⟩ := Instr.memory.inj special
      have index := root_instruction_unique (replayRow number).index facts.indexBound actual
      have rootPC : (Word.execute head old.target).machine.pc = old.a.imageBase+316 := by rw [index] at pc; exact pc
      intro byte bound
      change byte < 1 at bound
      have zero : byte = 0 := by omega
      subst byte
      have retained := replay_root_byte_retained old head tail _ split rootPC
      have addressZero : (Arm64.address (Word.execute head old.target).machine 1 (.reg 13 .uxtx 0)).1+BitVec.ofNat 64 0 =
          (Arm64.address (Word.execute head old.target).machine 1 (.reg 13 .uxtx 0)).1 := by bv_omega
      rw [addressZero]
      exact Or.inl retained
    · have form := origin_memory_form (replayRow number).index facts.indexBound
      change originMemoryForm (sourceInstruction (replayRow number).index) = true at form
      rw [actual] at form
      have notFrame : rn.toNat ≠ 6 := by
        intro same
        apply isFrame
        exact BitVec.eq_of_toNat_eq same
      have ordinary : rt.toNat ≠ 30 := by
        have first := (Bool.and_eq_true_iff.mp form).1
        simpa only [show (rn == 6) = false from beq_eq_false_iff_ne.mpr isFrame,Bool.false_eq_true,ite_false,decide_eq_true_eq] using first
      exact fun byte bound => Or.inl (replay_shaped_read_domain old head tail size rt rn mode ordinary notFrame special split byte bound)

#print axioms replay_load_footprint
end SDscan.Split.InlineIdent
