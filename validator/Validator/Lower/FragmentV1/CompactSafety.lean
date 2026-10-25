import Validator.Lower.FragmentV1.SlotSafety
import Validator.Lower.FragmentV1.CompactMemory

/-!
[inferred] Compact slot recipes derive access safety even when offsets need
materialization. Stores require a frame extent, not initialized destinations;
loads require only the exact eight-byte slot established earlier.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — address materialization does not hide a data access.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Word

theorem safe_of_no_access (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (h : ∀ i ∈ code, ∀ state, Lower.accesses i state = []) : Safe code s := by
  induction code generalizing s with
  | nil => trivial
  | cons i rest ih =>
    refine ⟨?_, ih (exec i s) (fun j hj state => h j (by simp [hj]) state)⟩
    intro event he
    rw [h i (by simp) s.machine] at he
    cases he
end Word
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem compactConstant_safe (dst : Fin 31) (v : Addr) (s : FragmentV1Machine.State) :
    Word.Safe (compactConstant dst v) s := by
  apply Word.safe_of_no_access
  unfold compactConstant widePart
  split <;> split <;> split
  all_goals
    intro i hi state
    simp only [List.mem_append, List.mem_cons, List.not_mem_nil, or_false] at hi
    repeat' first | (rcases hi with hi | hi) | (subst i; simp [Lower.accesses])
    all_goals simp [Lower.accesses]

theorem add_safe (dst lhs rhs : Fin 31) (s : FragmentV1Machine.State) :
    Word.Safe [add dst lhs rhs] s := by simp [Word.Safe, add, Lower.accesses]

theorem compactAddress_safe (dst base : Fin 31) (off : Nat) (s : FragmentV1Machine.State) :
    Word.Safe (compactAddress dst base off) s := by
  exact (Word.safe_append _ _ s).mpr ⟨compactConstant_safe _ _ s, add_safe _ _ _ _⟩

theorem compactSlot_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (r : Fin 31) (off : Nat) (load : Bool) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ho : off+8 ≤ p.entry.frameBytes)
    (hi : load = true → SlotInitialized s (a.frames+BitVec.ofNat 64 off)) :
    Word.Safe (compactMemoryAt load .x r 6 off) s := by
  unfold compactMemoryAt
  split
  · exact ⟨slot_instruction_safe p a s r off load hb hm hn ho hi, trivial⟩
  · apply (Word.safe_append _ _ s).mpr
    refine ⟨compactAddress_safe 17 6 off s, ?_⟩
    let middle := Word.execute (compactAddress 17 6 off) s
    have hb' : middle.machine.x 6 = a.frames := by
      rw [Word.execute_machine]
      exact (compactAddress_other s.machine 17 6 6 off (by decide)).trans hb
    have ha' : middle.machine.x 17 = a.frames+BitVec.ofNat 64 off := by
      rw [Word.execute_machine]
      exact (compactAddress_value s.machine 17 6 off (by decide)).trans (congrArg (·+BitVec.ofNat 64 off) hb)
    have hm' : frameRegion p a ∈ middle.entry.regions := by
      simpa only [middle, Word.execute_entry] using hm
    have hi' : load = true → SlotInitialized middle (a.frames+BitVec.ofNat 64 off) := by
      intro hl j hj
      exact Word.execute_initialized _ _ _ (hi hl j hj)
    have access := slot_access p a middle off load hb' hm' hn ho hi'
    refine ⟨?_, trivial⟩
    intro event hevent
    have heq : event = ⟨load,a.frames+BitVec.ofNat 64 off,8⟩ := by
      have haddr : (Arm64.address middle.machine (reg 17) (.offset 0)).1 =
          a.frames+BitVec.ofNat 64 off := by
        change middle.machine.x 17+0 = _
        exact (BitVec.add_zero _).trans ha'
      have hx : event = ⟨load,(Arm64.address middle.machine (reg 17) (.offset 0)).1,8⟩ := by
        simpa only [Lower.accesses, Arm64.Size.bytes, List.mem_singleton] using hevent
      exact hx.trans (congrArg (fun addr => Lower.Access.mk load addr 8) haddr)
    exact heq ▸ access

#print axioms compactSlot_safe
end Recipe
end Validator.Lower.FragmentV1
