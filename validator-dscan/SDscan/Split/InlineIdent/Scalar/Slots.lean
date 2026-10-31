import SDscan.Split.InlineIdent.Scalar.Header
import Validator.Lower.FragmentV1.SlotSafety

/-! [observed] Exact scalar lookahead spills and reloads at the inline site.
-- @ref LLP 0002.003#34-producers — frame the real caller words rather than equating dead homes.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarSlots : List Recipe.RegisterSlot := [
  (9,0x43c0),(10,0x43c8),(11,0x4418),(28,0x4420),(12,0x4428),(13,0x4440),
  (14,0x4460),(15,0x4468),(19,0x44d8),(20,0x4500),(21,0x4568),(22,0x4578),
  (23,0x4588),(24,0x4590),(25,0x45a8),(26,0x45b0),(27,0x45f0)]

def scalarRestores : List Recipe.RegisterSlot := [(7,0x46a8),(5,0x46b0),(3,0x47c0)]++scalarSlots

theorem scalar_save_pin : (sourceCode.toList.drop 20).take 17 = Recipe.saveSlots scalarSlots := by decide +kernel
theorem scalar_restore_pin : (sourceCode.toList.drop 47).take 20 = Recipe.restoreSlots scalarRestores := by decide +kernel

theorem relative_word_disjoint (base : Addr) (left right : Nat)
    (nowrap : base.toNat+25904 ≤ 2^64)
    (leftAligned : left%8 = 0) (rightAligned : right%8 = 0)
    (leftBound : left+8 ≤ 25904) (rightBound : right+8 ≤ 25904) (different : left ≠ right) :
    ∀ i, i < 8 → ∀ j, j < 8 → base+BitVec.ofNat 64 left+BitVec.ofNat 64 i ≠
      base+BitVec.ofNat 64 right+BitVec.ofNat 64 j := by
  let l : Fin 3238 := ⟨left/8,by omega⟩
  let r : Fin 3238 := ⟨right/8,by omega⟩
  have lEq : 8*l.val = left := by dsimp [l]; omega
  have rEq : 8*r.val = right := by dsimp [r]; omega
  have distinct : l ≠ r := by
    intro equal
    exact different (lEq.symm.trans (by rw [equal,rEq]))
  intro i hi j hj
  simpa only [lEq,rEq,BitVec.ofNat_add,BitVec.add_assoc] using
    SPromote.PrivateMemory.slot_bytes_disjoint base 3238 nowrap l r distinct i j hi hj

theorem scalar_slots_disjoint (base : Addr) (nowrap : base.toNat+25904 ≤ 2^64) :
    Recipe.SlotsDisjoint base scalarSlots := by
  have numeric : scalarSlots.Pairwise (fun left right => left.2%8 = 0 ∧ right.2%8 = 0 ∧
      left.2+8 ≤ 25904 ∧ right.2+8 ≤ 25904 ∧ left.2 ≠ right.2) := by decide +kernel
  exact numeric.imp (fun facts => relative_word_disjoint base _ _ nowrap facts.1 facts.2.1
    facts.2.2.1 facts.2.2.2.1 facts.2.2.2.2)

theorem scalar_save_source (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList (Recipe.saveSlots scalarSlots) s).mem.readLE (s.x 6+0x47c8) 8 =
      s.mem.readLE (s.x 6+0x47c8) 8 := by
  apply Recipe.saveSlots_read_frame scalarSlots s (s.x 6) _ 8 rfl
  intro slot member i small j small'
  have checked : ∀ slot ∈ scalarSlots, slot.2%8 = 0 ∧ slot.2+8 ≤ 25904 ∧ 0x47c8 ≠ slot.2 := by decide +kernel
  have facts := checked slot member
  exact relative_word_disjoint (s.x 6) 0x47c8 slot.2 nowrap (by decide) facts.1 (by decide)
    facts.2.1 facts.2.2 i small j small'

theorem scalar_save_length (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64) :
    (Lower.execList (Recipe.saveSlots scalarSlots) s).mem.readLE (s.x 6+0x47d0) 8 =
      s.mem.readLE (s.x 6+0x47d0) 8 := by
  apply Recipe.saveSlots_read_frame scalarSlots s (s.x 6) _ 8 rfl
  intro slot member i small j small'
  have checked : ∀ slot ∈ scalarSlots, slot.2%8 = 0 ∧ slot.2+8 ≤ 25904 ∧ 0x47d0 ≠ slot.2 := by decide +kernel
  have facts := checked slot member
  exact relative_word_disjoint (s.x 6) 0x47d0 slot.2 nowrap (by decide) facts.1 (by decide)
    facts.2.1 facts.2.2 i small j small'

theorem scalar_saved_value (s : Arm64.State) (nowrap : (s.x 6).toNat+25904 ≤ 2^64)
    (slot : Recipe.RegisterSlot) (member : slot ∈ scalarSlots) :
    (Lower.execList (Recipe.saveSlots scalarSlots) s).mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8 =
      s.x slot.1 :=
  Recipe.saveSlots_value scalarSlots s (s.x 6) rfl (scalar_slots_disjoint _ nowrap) slot member

theorem scalar_restored_value (s : Arm64.State) (slot : Recipe.RegisterSlot) (member : slot ∈ scalarRestores) :
    (Lower.execList (Recipe.restoreSlots scalarRestores) s).x slot.1 =
      s.mem.readLE (s.x 6+BitVec.ofNat 64 slot.2) 8 := by
  exact Recipe.restoreSlots_value scalarRestores s (s.x 6) rfl
    (by decide +kernel) (by decide +kernel) slot member

#print axioms scalar_saved_value
#print axioms scalar_restored_value
end SDscan.Split.InlineIdent
