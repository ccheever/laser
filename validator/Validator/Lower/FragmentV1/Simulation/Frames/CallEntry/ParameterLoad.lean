import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.HomeStorage
import Validator.Lower.FragmentV1.Simulation.Expressions.LoadFrame
import Validator.Lower.FragmentV1.Simulation.Frames.ResultSafety

/-!
[inferred] A parameter load uses its declared scalar width. Canonical full
slots justify Boolean byte loads as well as narrow integers; safety uses only
the initialized private slot and the checked frame extent.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — activate a checked parameter register from its actual typed load.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate Recipe
set_option backward.isDefEq.respectTransparency false

theorem typed_parameter_load (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (s : FragmentV1Machine.State)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (home : Home) (hm : home ∈ callee.homes) (r : Fin 31) (register : home.register = some r)
    (snapshot : s.entry.input = a) (base : s.machine.x 6 = a.frames)
    (region : frameRegion p a ∈ s.entry.regions)
    (noWrap : a.frames.toNat + p.entry.frameBytes ≤ 2^64)
    (initialized : SlotInitialized s (homeAddress a callee home))
    (canonical : s.machine.mem.readLE (homeAddress a callee home) 8 =
      valueBits (home.ty.read s.machine.mem (homeAddress a callee home)))
    (start finish : Nat)
    (window : Window whole (memoryAt true (scalarSize home.ty) (homeRegister r) 6 (callee.offset + home.offset)) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t, Word.Segment image s t ∧ t.machine.pc = a.imageBase + BitVec.ofNat 64 finish ∧
      t.machine.x r = s.machine.mem.readLE (homeAddress a callee home) 8 ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized ∧
      (∀ q : Fin 31, q ≠ r → q ≠ 17 → t.machine.x q = s.machine.x q) := by
  let code := compactMemoryAt true (scalarSize home.ty) r 6 (callee.offset + home.offset)
  have scalar := home_scalar p candidate image static callee member home hm
  have sizeNotQ := scalarSize_ne_q home.ty scalar
  have slice := window_resolved p candidate image static whole labels all bytes gathered pools resolved _ start finish window
  obtain ⟨finishAt, aligned, _, instructions⟩ := Expressions.ActionSlice.code image _ start finish code
    (action_memoryAt true (scalarSize home.ty) r 6 (callee.offset + home.offset)) slice.forget
  have located := Expressions.located_slice image a s start code (compactMemoryAt_linear _ _ _ _ _) instructions aligned snapshot pc
  have allowed := slot_access p a s (callee.offset + home.offset) true base region noWrap
    (allocation_slot_bound p image.allocation static.allocation callee member home.offset (home_is_slot callee home hm))
    (fun _ => initialized)
  have safe : Word.Safe code s := Expressions.compactLoad_safe s _ r 6 _ (by decide)
    (by rw [(scalar_size_bytes home.ty scalar).1]; exact (scalar_size_bytes home.ty scalar).2)
    (by simpa only [base] using allowed)
  refine ⟨Word.execute code s, ⟨code, rfl, located, safe⟩, ?_, ?_, ?_, ?_, ?_⟩
  · rw [Word.execute_machine, linear_pc _ _ (compactMemoryAt_linear _ _ _ _ _), pc, finishAt,
      BitVec.ofNat_add, BitVec.add_assoc]
  · rw [Word.execute_machine, compactMemoryAt_load _ _ _ _ _ sizeNotQ (by decide), base]
    exact (Expressions.rawLoad_value home.ty s.machine.mem _ (home.ty.read s.machine.mem _) scalar
      (read_typed home.ty _ _) rfl canonical).trans canonical.symm
  · rw [Word.execute_machine]
    exact compactMemoryAt_load_mem _ _ _ _ _ sizeNotQ
  · exact execute_no_stores code s (Expressions.compactLoad_noStores _ _ _ _)
  · intro q different scratch
    rw [Word.execute_machine]
    exact compactMemoryAt_load_other _ _ _ _ _ _ sizeNotQ different scratch

#print axioms typed_parameter_load
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
