import Validator.Lower.FragmentV1.Simulation.Frames.Context
import Validator.Lower.FragmentV1.Simulation.Frames.CallAliases
import Validator.Lower.FragmentV1.CompactSafety

/-!
[inferred] The allocation checker separates every physical slot, both within
one function and across static function frames. Convert those natural-number
bounds into byte-address disjointness using the actual private arena footprint.
-- @ref LLP 0002.003#34-producers — checked static frame placement protects saved callers during setup.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1 Recipe
set_option backward.isDefEq.respectTransparency false

theorem pairwise_symmetric_mem (xs : List α) (rel : α → α → Prop)
    (h : xs.Pairwise rel) (symmetric : ∀ a b, rel a b → rel b a)
    (left right : α) (hl : left ∈ xs) (hr : right ∈ xs) (different : left ≠ right) : rel left right := by
  induction xs with
  | nil => cases hl
  | cons head xs ih =>
    obtain ⟨headRel, tailRel⟩ := List.pairwise_cons.mp h
    rcases List.mem_cons.mp hl with rfl | leftTail
    · rcases List.mem_cons.mp hr with rfl | rightTail
      · exact False.elim (different rfl)
      · exact headRel right rightTail
    · rcases List.mem_cons.mp hr with rfl | rightTail
      · exact symmetric _ _ (headRel left leftTail)
      · exact ih tailRel leftTail rightTail

theorem valid_function_names (p : Program) (valid : p.validate = .ok ()) :
    (p.functions.map (·.name)).Nodup := by
  apply nodup_of_distinct
  cases distinctNames : distinct (p.functions.map (·.name)) with
  | true => rfl
  | false =>
    unfold Program.validate at valid
    simp only [distinctNames, Bool.not_false, Bool.true_or, ite_true] at valid
    contradiction

theorem layout_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (left right : FunctionFrame)
    (hl : left ∈ image.allocation.frames) (hr : right ∈ image.allocation.frames)
    (same : left.function = right.function) : left = right := by
  apply key_injective (·.function) image.allocation.frames _ left right hl hr same
  rw [static.allocation.1]
  exact valid_function_names p static.valid

def SlotSeparate (base : Addr) (left right : Nat) : Prop :=
  ∀ i, i < 8 → ∀ j, j < 8 →
    base + BitVec.ofNat 64 left + BitVec.ofNat 64 i ≠
      base + BitVec.ofNat 64 right + BitVec.ofNat 64 j

theorem slot_separate (base : Addr) (extent left right : Nat)
    (noWrap : base.toNat + extent ≤ 2^64) (lb : left + 8 ≤ extent) (rb : right + 8 ≤ extent)
    (separate : left + 8 ≤ right ∨ right + 8 ≤ left) : SlotSeparate base left right := by
  intro i hi j hj same
  have leftValue : (base + BitVec.ofNat 64 left + BitVec.ofNat 64 i).toNat = base.toNat + (left+i) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat base (left+i) (by omega)]
  have rightValue : (base + BitVec.ofNat 64 right + BitVec.ofNat 64 j).toNat = base.toNat + (right+j) := by
    rw [BitVec.add_assoc, ← BitVec.ofNat_add, Lower.add_toNat base (right+j) (by omega)]
  have equal := congrArg BitVec.toNat same
  rw [leftValue, rightValue] at equal
  rcases separate with before | after <;> omega

theorem allocation_frames_separate (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (left right : FunctionFrame)
    (hl : left ∈ allocation.frames) (hr : right ∈ allocation.frames) (different : left ≠ right) :
    left.offset + left.bytes ≤ right.offset ∨ right.offset + right.bytes ≤ left.offset := by
  exact pairwise_symmetric_mem allocation.frames _ valid.2.2.2
    (fun _ _ rel => rel.symm) left right hl hr different

theorem allocation_slot_separate (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (base : Addr) (noWrap : base.toNat + p.entry.frameBytes ≤ 2^64)
    (left right : FunctionFrame) (hl : left ∈ allocation.frames) (hr : right ∈ allocation.frames)
    (different : left ≠ right) (lo ro : Nat) (hlo : lo ∈ left.slots) (hro : ro ∈ right.slots) :
    SlotSeparate base (left.offset+lo) (right.offset+ro) := by
  have leftBound := allocation_slot_bound p allocation valid left hl lo hlo
  have rightBound := allocation_slot_bound p allocation valid right hr ro hro
  have leftSlot := (valid.2.2.1 left hl).2.2.2.2.2.1 lo hlo
  have rightSlot := (valid.2.2.1 right hr).2.2.2.2.2.1 ro hro
  apply slot_separate base p.entry.frameBytes _ _ noWrap leftBound rightBound
  rcases allocation_frames_separate p allocation valid left right hl hr different with before | after
  · exact Or.inl (by omega)
  · exact Or.inr (by omega)

theorem allocation_local_slot_separate (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (base : Addr) (noWrap : base.toNat + p.entry.frameBytes ≤ 2^64)
    (layout : FunctionFrame) (hl : layout ∈ allocation.frames)
    (left right : Nat) (hm : left ∈ layout.slots) (hn : right ∈ layout.slots) (different : left ≠ right) :
    SlotSeparate base (layout.offset+left) (layout.offset+right) := by
  have separate := pairwise_symmetric_mem layout.slots _ (valid.2.2.1 layout hl).2.2.2.2.2.2.1
    (fun _ _ rel => rel.symm) left right hm hn different
  apply slot_separate base p.entry.frameBytes _ _ noWrap
    (allocation_slot_bound p allocation valid layout hl left hm)
    (allocation_slot_bound p allocation valid layout hl right hn)
  rcases separate with before | after <;> omega

theorem call_frame_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s) (destinations : List Name) (callee : Name) (args : List CallArg)
    (tail : List Task) (prepared : prepareCall p {ir with todo := tail} destinations callee args = .ok next)
    (newLayout oldLayout : FunctionFrame) (hn : newLayout ∈ image.allocation.frames)
    (ho : oldLayout ∈ image.allocation.frames) (newFunction : newLayout.function = callee)
    (oldFrame : Frame) (active : oldFrame ∈ ir.frame :: ir.callers.map (·.frame))
    (oldFunction : oldLayout.function = oldFrame.function)
    (newSlot oldSlot : Nat) (ns : newSlot ∈ newLayout.slots) (os : oldSlot ∈ oldLayout.slots) :
    SlotSeparate a.frames (newLayout.offset+newSlot) (oldLayout.offset+oldSlot) := by
  have recursive := prepareCall_nonrecursive p {ir with todo := tail} next destinations callee args prepared
  have different : newLayout ≠ oldLayout := by
    intro same
    have function : callee = oldFrame.function := newFunction.symm.trans
      ((congrArg FunctionFrame.function same).trans oldFunction)
    rcases List.mem_cons.mp active with rfl | older
    · exact recursive.1 function
    · obtain ⟨caller, member, sameFrame⟩ := List.mem_map.mp older
      exact recursive.2 caller member (function.trans (congrArg Frame.function sameFrame.symm))
  exact allocation_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
    newLayout oldLayout hn ho different newSlot oldSlot ns os

theorem home_is_slot (layout : FunctionFrame) (home : Home) (member : home ∈ layout.homes) :
    home.offset ∈ layout.slots := by
  simp only [FunctionFrame.slots, List.mem_append, List.mem_map]
  exact Or.inl (Or.inl (Or.inl (Or.inl ⟨home, member, rfl⟩)))

theorem home_scalar (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (layout : FunctionFrame)
    (member : layout ∈ image.allocation.frames) (home : Home) (hm : home ∈ layout.homes) :
    home.ty ≠ .lane128 := by
  have nameMember : layout.function ∈ p.functions.map (·.name) := by
    rw [← static.allocation.1]
    exact List.mem_map.mpr ⟨layout, member, rfl⟩
  obtain ⟨fn, fnMember, name⟩ := List.mem_map.mp nameMember
  have matching := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember name
  obtain ⟨decl, declMember, _, ty⟩ := (matching.2.2.1 home hm).2.1
  have noFn : fn.locals.any (fun decl => decl.ty == .lane128) = false :=
    Bool.eq_false_iff.mpr ((List.any_eq_false.mp static.certificate.2.2.2.1) fn fnMember)
  have noDecl := (List.any_eq_false.mp noFn) decl declMember
  intro lane
  apply noDecl
  rw [← ty, lane]
  rfl

#print axioms layout_unique
#print axioms allocation_slot_separate
#print axioms call_frame_separate
#print axioms home_scalar

end Validator.Lower.FragmentV1.Simulation.Frames
