import Validator.Lower.FragmentV1.Simulation.Boundary.EntryBounds

/-!
[inferred] Tag private slots by their declared owner. Allocation separation
then distinguishes homes, descriptor components, temporaries, results and LR
without relying on local spelling to identify an address.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve distinct private storage owners.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Recipe
set_option Elab.async false

inductive SlotOwner where
  | home (name : Name)
  | descriptorBase (name : Name)
  | descriptorLength (name : Name)
  | result (index : Nat)
  | temporary (index : Nat)
  | link
  deriving DecidableEq

def ownedSlots (frame : FunctionFrame) : List (SlotOwner × Nat) :=
  frame.homes.map (fun home => (.home home.name,home.offset)) ++
    frame.descriptors.flatMap (fun d => [(.descriptorBase d.name,d.baseOffset),(.descriptorLength d.name,d.lengthOffset)]) ++
    frame.results.zipIdx.map (fun pair => (.result pair.2,pair.1)) ++
    frame.temporaries.zipIdx.map (fun pair => (.temporary pair.2,pair.1)) ++ [(.link,frame.savedLink)]

theorem ownedSlots_offsets (frame : FunctionFrame) : (ownedSlots frame).map (·.2) = frame.slots := by
  simp only [ownedSlots,FunctionFrame.slots,List.map_append,List.map_flatMap,List.map_map,
    Function.comp_def,List.map_cons,List.map_nil,List.zipIdx_map_fst]

theorem ownedSlots_injective (frame : FunctionFrame)
    (h : frame.slots.Pairwise (fun x y => x+8 ≤ y ∨ y+8 ≤ x))
    (left right : SlotOwner × Nat) (hl : left ∈ ownedSlots frame) (hr : right ∈ ownedSlots frame)
    (he : left.2 = right.2) : left = right := by
  have hn : ((ownedSlots frame).map (·.2)).Nodup := by
    rw [ownedSlots_offsets]
    apply h.imp
    intro x y hg he
    subst y
    omega
  exact Hoare.member_eq_of_key hn hl hr he

theorem ownedSlots_gap (frame : FunctionFrame)
    (h : frame.slots.Pairwise (fun x y => x+8 ≤ y ∨ y+8 ≤ x))
    (left right : SlotOwner × Nat) (hl : left ∈ ownedSlots frame) (hr : right ∈ ownedSlots frame)
    (hne : left.1 ≠ right.1) : left.2+8 ≤ right.2 ∨ right.2+8 ≤ left.2 := by
  have notEqual : left.2 ≠ right.2 := fun he => hne (congrArg Prod.fst (ownedSlots_injective frame h left right hl hr he))
  let rel (x y : Nat) : Prop := x = y ∨ x+8 ≤ y ∨ y+8 ≤ x
  have forward : frame.slots.Pairwise rel := h.imp (fun {_ _} h => Or.inr h)
  have backward : frame.slots.Pairwise (flip rel) := by
    apply h.imp
    intro x y hg
    exact Or.inr hg.symm
  have hl' : left.2 ∈ frame.slots := by
    rw [← ownedSlots_offsets]
    exact List.mem_map.mpr ⟨left,hl,rfl⟩
  have hr' : right.2 ∈ frame.slots := by
    rw [← ownedSlots_offsets]
    exact List.mem_map.mpr ⟨right,hr,rfl⟩
  rcases List.Pairwise.forall_of_forall_of_flip (fun x _ => (show rel x x from Or.inl rfl)) forward backward hl' hr' with he | hg
  · exact False.elim (notEqual he)
  · exact hg

theorem ownedSlots_separate (frame : FunctionFrame) (base : Addr)
    (hwrap : base.toNat+frame.offset+frame.bytes ≤ 2^64)
    (hb : ∀ offset ∈ frame.slots, offset+8 ≤ frame.bytes)
    (h : frame.slots.Pairwise (fun x y => x+8 ≤ y ∨ y+8 ≤ x))
    (left right : SlotOwner × Nat) (hl : left ∈ ownedSlots frame) (hr : right ∈ ownedSlots frame)
    (hne : left.1 ≠ right.1) : DescriptorInit.Separate base (frame.offset+left.2) (frame.offset+right.2) := by
  have gap := ownedSlots_gap frame h left right hl hr hne
  have bound (slot : SlotOwner × Nat) (hm : slot ∈ ownedSlots frame) : slot.2+8 ≤ frame.bytes := by
    apply hb
    rw [← ownedSlots_offsets]
    exact List.mem_map.mpr ⟨slot,hm,rfl⟩
  intro i hi j hj he
  have hlv : (base+BitVec.ofNat 64 (frame.offset+left.2)+BitVec.ofNat 64 i).toNat =
      base.toNat+(frame.offset+left.2+i) := by
    rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by have := bound left hl; omega)]
  have hrv : (base+BitVec.ofNat 64 (frame.offset+right.2)+BitVec.ofNat 64 j).toNat =
      base.toNat+(frame.offset+right.2+j) := by
    rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ _ (by have := bound right hr; omega)]
  have heq := congrArg BitVec.toNat he
  rw [hlv,hrv] at heq
  rcases gap with hg | hg <;> omega

theorem home_owned (frame : FunctionFrame) (home : Home) (hm : home ∈ frame.homes) :
    (.home home.name,home.offset) ∈ ownedSlots frame := by
  simp only [ownedSlots,List.append_assoc,List.mem_append]
  exact Or.inl (List.mem_map.mpr ⟨home,hm,rfl⟩)

theorem descriptor_base_owned (frame : FunctionFrame) (home : DescriptorHome) (hm : home ∈ frame.descriptors) :
    (.descriptorBase home.name,home.baseOffset) ∈ ownedSlots frame := by
  simp only [ownedSlots,List.append_assoc,List.mem_append]
  exact Or.inr (Or.inl (List.mem_flatMap.mpr ⟨home,hm,by simp⟩))

theorem descriptor_length_owned (frame : FunctionFrame) (home : DescriptorHome) (hm : home ∈ frame.descriptors) :
    (.descriptorLength home.name,home.lengthOffset) ∈ ownedSlots frame := by
  simp only [ownedSlots,List.append_assoc,List.mem_append]
  exact Or.inr (Or.inl (List.mem_flatMap.mpr ⟨home,hm,by simp⟩))

#print axioms ownedSlots_separate
end Validator.Lower.FragmentV1.Simulation.Boundary
