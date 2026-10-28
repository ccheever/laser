import SPromote.BorrowedFacts

/-!
[inferred] Classified indirect scalar loads/stores preserve demanded values.
Public accesses use byte equality; borrowed accesses use retained word equality.
-- @ref LLP 0002.003#118-s4-the-route — execute unchanged memory operations under their exact source footprint.
-/
namespace SPromote.MemoryPlacement
open Validator Showcase.FragmentV1 Lower.FragmentV1 Placement
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem size_word (size : Arm64.Size) (bytes : size.bytes = 8) : size = .x := by
  cases size <;> first | rfl | contradiction

theorem load (frame code host : Addr) (context index position : Nat) (source target : FragmentV1Machine.State)
    (row : Context.Row) (size : Arm64.Size) (destination base : Fin 31) (offset : Addr)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (nonframe : base.val ≠ 6) (ordinary : destination.val ≠ 30) (scalar : size ≠ .q)
    (valid : Checked.RowValid position row (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)))
    (related : Boundary.Related frame code host context index source target)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨true,source.machine.x base+offset,size.bytes⟩) :
    source.machine.x base = target.machine.x base ∧
    Related (Context.plan context) row.out
      (WordView.view 3238 frame (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) source.machine))
      (WordView.view 3238 frame (Arm64.exec (.memory true size (Recipe.reg destination) (Recipe.reg base) (.offset offset)) target.machine)) := by
  have effects := ContextMemory.load_effects row size destination base offset nonframe ordinary valid.effects
  have placed : Related (Context.plan row.context) row.live (WordView.view 3238 frame source.machine) (WordView.view 3238 frame target.machine) := by
    simpa only [rowAt,rowContext] using related.live
  have address := ContextMemory.physical position row _ frame source.machine target.machine valid placed base effects.2.1
  refine ⟨address,?_⟩
  apply MemoryMachine.scalar_load_related frame 3238 source.machine target.machine (Context.plan context) row.live row.out size destination base offset scalar
    (ContextPure.plan_physical context destination.val (by have := destination.isLt; omega))
    (by simpa only [rowContext] using placed)
  · intro q member different
    exact Checked.carried_live position row _ valid q member (by simpa only [effects.1,List.mem_singleton] using different)
  · simpa only [rowContext] using Checked.writes_safe position row _ valid destination.val (by simp [effects.1])
  · intro demanded
    rw [←address]
    rcases classified with data | ⟨bytes,borrowed,member,borrowedAddress⟩
    · exact AccessClass.read_data frame code host context index source target related _ _ data
    · have word : size = .x := size_word size bytes
      obtain ⟨slot,value,fixed,_⟩ := BorrowedFacts.slot borrowed member
      have taken : ScalarMachine.slotName slot ∈ Context.taken := by
        unfold Context.taken
        exact List.mem_map.mpr ⟨borrowed,member,by simp only [ScalarMachine.slotName,value]⟩
      have needed := Checked.uses_live position row _ valid _ (effects.2.2 word demanded _ taken)
      have equal := placed (ScalarMachine.slotName slot) needed
      rw [PrivateSlots.context_fixed row.context _ fixed] at equal
      change source.machine.x base+offset = frame+BitVec.ofNat 64 borrowed at borrowedAddress
      rw [word,borrowedAddress,value]
      simpa only [Arm64.Size.bytes,ScalarMachine.slotName,WordView.slot] using equal

theorem retained_safe (position : Nat) (row : Context.Row) (instruction : Arm64.Instr)
    (valid : Checked.RowValid position row instruction) (slot : Fin 3238)
    (fixed : Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot) :
    WriteSafe (Context.plan row.context) (ScalarMachine.slotName slot) row.out := by
  intro q member different
  rw [PrivateSlots.context_fixed row.context _ fixed]
  have named := ContextControl.names_out position row instruction valid q member
  rcases Names.context_cases row.context q (Names.valid_name q named).1 with identity | color
  · rw [identity]; exact different
  · have small := (Names.color_bounds _ color).1
    simp only [ScalarMachine.slotName]
    omega

theorem store (frame code host : Addr) (context index position : Nat) (source target : FragmentV1Machine.State)
    (row : Context.Row) (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (rowAt : Context.rowAt context index = row) (rowContext : row.context = context)
    (nonframe : base.val ≠ 6) (ordinary : input.val ≠ 30) (scalar : size ≠ .q)
    (valid : Checked.RowValid position row (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)))
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (related : Boundary.Related frame code host context index source target)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨false,source.machine.x base+offset,size.bytes⟩) :
    source.machine.x base = target.machine.x base ∧ source.machine.x input = target.machine.x input ∧
    Related (Context.plan context) row.out
      (WordView.view 3238 frame (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) source.machine))
      (WordView.view 3238 frame (Arm64.exec (.memory false size (Recipe.reg input) (Recipe.reg base) (.offset offset)) target.machine)) := by
  have effects := ContextMemory.store_effects row size input base offset nonframe ordinary valid.effects
  have placed : Related (Context.plan row.context) row.live (WordView.view 3238 frame source.machine) (WordView.view 3238 frame target.machine) := by
    simpa only [rowAt,rowContext] using related.live
  have address := ContextMemory.physical position row _ frame source.machine target.machine valid placed base effects.2.1
  have payload := ContextMemory.physical position row _ frame source.machine target.machine valid placed input effects.2.2
  refine ⟨address,payload,?_⟩
  rcases classified with data | ⟨bytes,borrowed,member,borrowedAddress⟩
  · apply MemoryMachine.scalar_store_related frame 3238 source.machine target.machine (Context.plan context) row.live row.out size input base offset scalar
      (AccessClass.data_outside frame code _ _ nowrap data)
      (by rw [←address]; exact AccessClass.data_outside frame code _ _ nowrap data)
      (by simpa only [rowContext] using placed)
    intro q member
    exact Checked.carried_live position row _ valid q member (by simp only [effects.1,List.not_mem_nil,not_false_eq_true])
  · have word : size = .x := size_word size bytes
    subst size
    obtain ⟨slot,value,fixed,_⟩ := BorrowedFacts.slot borrowed member
    have sourceAddress : source.machine.x base+offset = frame+BitVec.ofNat 64 (8*slot.val) := by
      simpa only [value] using borrowedAddress
    have targetAddress : target.machine.x base+offset = frame+BitVec.ofNat 64 (8*slot.val) := by rw [←address]; exact sourceAddress
    have out := ContextSound.no_write row _ _ effects.1 valid.placement placed
    simpa only [rowContext] using IndirectMemory.word_store frame 3238 source.machine target.machine (Context.plan row.context) row.out
      input base offset slot sourceAddress targetAddress payload nowrap (PrivateSlots.context_fixed row.context _ fixed)
      (retained_safe position row _ valid slot fixed) out

#print axioms load
#print axioms store
end SPromote.MemoryPlacement
