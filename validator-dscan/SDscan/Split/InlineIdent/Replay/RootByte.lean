import SDscan.Split.InlineIdent.Replay.RootByteCheck

/-! [inferred] The shaped root newline byte is also a retained source read.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — interpret this special shaped read from its actual origin facts.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_root_address (s : Arm64.State) : (Arm64.address s 1 (.reg 13 .uxtx 0)).1 = s.x 1+s.x 13 := by
  simp [Arm64.address,Arm64.State.readX,Arm64.extend,
    show (1 : Reg).toNat = 1 from rfl,show (13 : Reg).toNat = 13 from rfl]

theorem replay_root_byte_retained (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+316) :
    ReplayRetained old.a (Arm64.address (Word.execute head old.target).machine 1 (.reg 13 .uxtx 0)).1 := by
  obtain ⟨number,facts,bound,atNode,holds,position,_⟩ := origin_actual_prefix old head tail instruction split
  have index := origin_prefix_index old number bound facts atNode _ position 79 (by decide) pc
  have unique := root_origin_unique number bound index
  have ready := root_origin_ready
  rw [←unique,atNode] at ready
  obtain ⟨source,cursor⟩ := Bool.and_eq_true_iff.mp ready
  have core : OriginRegistersHold old.a (old.target.machine.x 30) facts (Word.execute head old.target).machine := ⟨holds.1,holds.2.1⟩
  have sourceHolds := origin_entails_sound old.a (old.target.machine.x 30) _ _ _ source
    (origin_gp_holds old.a (old.target.machine.x 30) facts _ core 1)
  have cursorHolds := origin_entails_sound old.a (old.target.machine.x 30) _ _ _ cursor
    (origin_gp_holds old.a (old.target.machine.x 30) facts _ core 13)
  have sourceEq : (Word.execute head old.target).machine.x 1 = old.a.source := sourceHolds.1 .source rfl
  have upper := cursorHolds.2.2.2 1 rfl
  change (((Word.execute head old.target).machine.x 13).toNat : Int) ≤ (old.a.n : Int)+1 at upper
  have addressEq : (Arm64.address (Word.execute head old.target).machine 1 (.reg 13 .uxtx 0)).1 =
      old.a.source+BitVec.ofNat 64 ((Word.execute head old.target).machine.x 13).toNat := by
    rw [replay_root_address,sourceEq]
    simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  rw [addressEq]
  exact replay_source_byte_retained old _ (by omega)

#print axioms replay_root_byte_retained
end SDscan.Split.InlineIdent
