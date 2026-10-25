import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SourcePrepared
import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.SpillExecution

/-!
[inferred] Declaration identity connects compiler homes to partially
prepared source bindings before a full callee FrameShape is available.
-- @ref LLP 0002.003#34-producers — identify checked home types during source argument preparation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem formal_home_type (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (fnMember : fn ∈ p.functions)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = fn.name)
    (frame : Frame) (declarations : frame.bindings.map (·.decl) = fn.locals)
    (names : (frame.bindings.map (·.decl.name)).Nodup)
    (binding : Binding) (bound : binding ∈ frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) : home.ty = binding.decl.ty := by
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember function.symm
  obtain ⟨decl, declMember, declName, declType⟩ := (checked.2.2.1 home hm).2.1
  have mapped : decl ∈ frame.bindings.map (·.decl) := by rw [declarations]; exact declMember
  obtain ⟨other, otherMember, otherDecl⟩ := List.mem_map.mp mapped
  have equal := key_injective (·.decl.name) frame.bindings names other binding otherMember bound
    ((congrArg Local.name otherDecl).trans (declName.symm.trans name))
  exact declType.trans (congrArg Local.ty ((congrArg Binding.decl equal).symm.trans otherDecl).symm)

theorem formal_home_exists (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (fn : Function) (fnMember : fn ∈ p.functions)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = fn.name)
    (frame : Frame) (declarations : frame.bindings.map (·.decl) = fn.locals)
    (names : (frame.bindings.map (·.decl.name)).Nodup)
    (binding : Binding) (bound : binding ∈ frame.bindings) :
    ∃ home ∈ layout.homes, home.name = binding.decl.name ∧ home.ty = binding.decl.ty := by
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnMember function.symm
  have declMember : binding.decl ∈ fn.locals := declarations ▸ List.mem_map.mpr ⟨binding, bound, rfl⟩
  have nameMember : binding.decl.name ∈ layout.homes.map (·.name) := by
    rw [checked.1]
    exact List.mem_map.mpr ⟨binding.decl, declMember, rfl⟩
  obtain ⟨home, hm, name⟩ := List.mem_map.mp nameMember
  exact ⟨home, hm, name, formal_home_type p candidate image static fn fnMember layout member function
    frame declarations names binding bound home hm name⟩

theorem home_offsets_ne (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (layout : FunctionFrame) (member : layout ∈ image.allocation.frames)
    (left right : Home) (hl : left ∈ layout.homes) (hr : right ∈ layout.homes)
    (different : left.name ≠ right.name) : left.offset ≠ right.offset := by
  intro equal
  have same := home_offset_unique p image.allocation static.allocation layout member left right hl hr equal
  exact different (congrArg Home.name same)

theorem home_nonHome_ne (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (home : Home) (hm : home ∈ layout.homes) (offset : Nat) (slot : offset ∈ nonHomeSlots layout) :
    home.offset ≠ offset := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have shape : layout.slots = layout.homes.map (·.offset) ++ nonHomeSlots layout := by
    simp only [FunctionFrame.slots, nonHomeSlots, List.append_assoc]
  rw [shape] at checked
  have separate := (List.pairwise_append.mp checked).2.2 home.offset (List.mem_map.mpr ⟨home, hm, rfl⟩) offset slot
  intro equal
  rw [equal] at separate
  rcases separate with before | after <;> omega

theorem home_descriptor_ne (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (home : Home) (hm : home ∈ layout.homes) (descriptor : DescriptorHome) (dm : descriptor ∈ layout.descriptors) :
    home.offset ≠ descriptor.baseOffset ∧ home.offset ≠ descriptor.lengthOffset := by
  constructor
  all_goals
    apply home_nonHome_ne p allocation valid layout member home hm
    simp only [nonHomeSlots, List.mem_append, List.mem_flatMap, List.mem_cons, List.not_mem_nil, or_false]
    first
      | exact Or.inl (Or.inl (Or.inl ⟨descriptor, dm, Or.inl rfl⟩))
      | exact Or.inl (Or.inl (Or.inl ⟨descriptor, dm, Or.inr rfl⟩))

theorem descriptor_slots_ne (p : Program) (allocation : AllocationCandidate)
    (valid : AllocationValid p allocation) (layout : FunctionFrame) (member : layout ∈ allocation.frames)
    (left right : DescriptorHome) (hl : left ∈ layout.descriptors) (hr : right ∈ layout.descriptors)
    (different : left.name ≠ right.name) (lo ro : Nat)
    (lm : lo ∈ [left.baseOffset, left.lengthOffset]) (rm : ro ∈ [right.baseOffset, right.lengthOffset]) : lo ≠ ro := by
  have checked := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have first := (List.pairwise_append.mp checked).1
  have second := (List.pairwise_append.mp first).1
  have third := (List.pairwise_append.mp second).1
  have descriptors := (List.pairwise_append.mp third).2.1
  have pairs := (List.pairwise_flatMap.mp descriptors).2
  have separate := pairwise_symmetric_mem layout.descriptors _ pairs
    (fun a b rel x hx y hy => (rel y hy x hx).symm) left right hl hr
    (fun equal => different (congrArg DescriptorHome.name equal)) lo lm ro rm
  intro equal
  rw [equal] at separate
  rcases separate with before | after <;> omega

#print axioms formal_home_type
#print axioms formal_home_exists
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
