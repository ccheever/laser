import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore

/-!
[inferred] BL updates the live link and PC while retaining the old caller's
source data relation. Its exact post-BL address is subsequently saved by the
callee prologue; no callee body or summary is part of this step.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — connect the actual linked branch to call setup.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

theorem encoded_bl_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (offset : Addr)
    (located : Word.Located image [.branch true offset] s) :
    ∃ t, t = Word.exec (.branch true offset) s ∧ Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.x 30 = s.machine.pc + 4 ∧ t.machine.pc = s.machine.pc + offset := by
  obtain ⟨pc, related⟩ := data
  have memory := bl_preserves_mem s offset
  have reserved := Word.reserved_execute [.branch true offset] s (fun i hi =>
    static.placement.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image _ s located i hi))
  refine ⟨Word.exec (.branch true offset) s, rfl,
    ⟨[.branch true offset], rfl, located, Word.safe_of_no_access _ s (by
      intro i hi state
      have same := List.mem_singleton.mp hi
      subst i
      rfl)⟩, ?_, ?_, rfl⟩
  · apply dataRel_readOnly p image a ir (withPC s pc) _ related memory.1 memory.2 rfl
      ?_ reserved.2.1 reserved.1 reserved.2.2
    intro layout hl home hm r register
    have bounds := (allocated_register_bounds p image.allocation static.allocation layout hl home hm r register).1
    have different : r ≠ (30 : Fin 31) := by
      intro same
      have val := congrArg Fin.val same
      change r.val = 30 at val
      omega
    change (Arm64.exec (.branch true offset) s.machine).x r = _
    rw [bl_correct]
    exact write_reg_other s.machine 30 r _ different
  · change (Arm64.exec (.branch true offset) s.machine).x 30 = _
    rw [bl_correct]
    exact write_reg_same s.machine 30 _

#print axioms encoded_bl_data

end Validator.Lower.FragmentV1.Simulation.Frames
