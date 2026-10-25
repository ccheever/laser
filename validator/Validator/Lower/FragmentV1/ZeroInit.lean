import Validator.Lower.FragmentV1.RawIngress
import Validator.Lower.FragmentV1.CompactSafety
import Validator.Lower.FragmentV1.Fallthrough

/-!
[inferred] The nonparameter-home initialization stage preserves captured
slots outside its targets, initializes full eight-byte homes and is safe
without old home initialization. Parameter reloads follow this stage.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — canonical narrow homes start as full zero slots.
-/
namespace Validator.Lower.FragmentV1
open Showcase.FragmentV1 FragmentV1Machine
namespace Recipe
set_option backward.isDefEq.respectTransparency false
attribute [-simp] Lower.exec_memory

theorem zeroHomes_base (offsets : List Nat) (s : Arm64.State) :
    (Lower.execList (zeroHomes offsets) s).x 6 = s.x 6 := by
  simp [zeroHomes, saveSlots_x, compactConstant_other]

theorem zeroHomes_initialized (offsets : List Nat) (s : FragmentV1Machine.State)
    (off : Nat) (hm : off ∈ offsets) :
    SlotInitialized (Word.execute (zeroHomes offsets) s) (s.machine.x 6+BitVec.ofNat 64 off) := by
  have h := saveSlots_initialized (offsets.map (fun off => (0,off)))
    (Word.execute (compactConstant 0 0) s) (0,off) (List.mem_map.mpr ⟨off,hm,rfl⟩)
  have hb : (Word.execute (compactConstant 0 0) s).machine.x 6 = s.machine.x 6 := by
    rw [Word.execute_machine]; exact compactConstant_other _ _ _ _ (by decide)
  rw [hb] at h
  simpa only [zeroHomes, Word.execute_append] using h

theorem zeroHomes_safe (offsets : List Nat) (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (hb : s.machine.x 6 = a.frames) (hm : frameRegion p a ∈ s.entry.regions)
    (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (ho : ∀ off ∈ offsets, off+8 ≤ p.entry.frameBytes) : Word.Safe (zeroHomes offsets) s := by
  apply (Word.safe_append _ _ s).mpr
  refine ⟨compactConstant_safe 0 0 s, saveSlots_safe p a _ _ ?_ ?_ hn ?_⟩
  · rw [Word.execute_machine]
    exact (compactConstant_other s.machine 0 6 0 (by decide)).trans hb
  · simpa only [Word.execute_entry] using hm
  · intro slot hs
    obtain ⟨off,hm,rfl⟩ := List.mem_map.mp hs
    exact ho off hm

theorem zeroHomes_read_frame (offsets : List Nat) (s : Arm64.State) (base addr : Addr) (bytes : Nat)
    (hb : s.x 6 = base)
    (hs : ∀ off ∈ offsets, ∀ i, i < bytes → ∀ j, j < 8 →
      addr+BitVec.ofNat 64 i ≠ base+BitVec.ofNat 64 off+BitVec.ofNat 64 j) :
    (Lower.execList (zeroHomes offsets) s).mem.readLE addr bytes = s.mem.readLE addr bytes := by
  rw [zeroHomes, Lower.execList_append, saveSlots_read_frame _ _ base addr bytes ?_ ?_, compactConstant_mem]
  · exact (compactConstant_other s 0 6 0 (by decide)).trans hb
  · intro slot hslot
    obtain ⟨off,hoff,rfl⟩ := List.mem_map.mp hslot
    exact hs off hoff

theorem compactMemoryAt_linear (load : Bool) (size : Arm64.Size) (rt base : Fin 31) (off : Nat) :
    linear (compactMemoryAt load size rt base off) = true := by
  unfold compactMemoryAt compactAddress
  split <;> simp [add, sequential]

theorem saveSlots_linear (slots : List RegisterSlot) : linear (saveSlots slots) = true := by
  simp [saveSlots, linear, List.all_map, sequential]

theorem restoreSlots_linear (slots : List RegisterSlot) : linear (restoreSlots slots) = true := by
  simp [restoreSlots, linear, List.all_map, sequential]

theorem zeroHomes_linear (offsets : List Nat) : linear (zeroHomes offsets) = true := by
  simp only [zeroHomes, linear_append, compactConstant_linear, saveSlots_linear, Bool.and_self]

#print axioms zeroHomes_initialized
#print axioms zeroHomes_read_frame
#print axioms zeroHomes_safe
end Recipe
end Validator.Lower.FragmentV1
