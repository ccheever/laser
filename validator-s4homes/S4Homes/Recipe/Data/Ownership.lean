import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Allocation

/-!
[observed] Syntax port of `S4Homes/R3/Data/Ownership.lean` to the atomic recipe builder.

[inferred] The runtime ownership invariant identifies a unique direct owner
of each shared cell, across the whole active stack. This is stronger than
uniqueness inside a function and is needed when result copies update aliases.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — connect abstract cell ownership to direct physical homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 Simulation.Frames
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem nodup_flatMap_separate (xs : List α) (f : α → List β) (unique : (xs.flatMap f).Nodup)
    (left right : α) (hl : left ∈ xs) (hr : right ∈ xs) (different : left ≠ right)
    (a b : β) (ha : a ∈ f left) (hb : b ∈ f right) : a ≠ b := by
  induction xs with
  | nil => cases hl
  | cons head tail ih =>
    have split := List.nodup_append.mp unique
    rcases List.mem_cons.mp hl with rfl | leftTail
    · rcases List.mem_cons.mp hr with rfl | rightTail
      · exact False.elim (different rfl)
      · exact split.2.2 a ha b (List.mem_flatMap.mpr ⟨right, rightTail, hb⟩)
    · rcases List.mem_cons.mp hr with rfl | rightTail
      · exact Ne.symm (split.2.2 b hb a (List.mem_flatMap.mpr ⟨left, leftTail, ha⟩))
      · exact ih split.2.1 leftTail rightTail

theorem active_frame_shape (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (frame : Frame) (member : frame ∈ ir.frame :: ir.callers.map (·.frame)) : ControlContext.FrameShape p frame := by
  rcases List.mem_cons.mp member with rfl | saved
  · exact related.frameShape.1
  · obtain ⟨caller, callerMember, rfl⟩ := List.mem_map.mp saved
    exact related.frameShape.2 caller callerMember

theorem direct_binding_owned (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (frame : Frame) (shape : ControlContext.FrameShape p frame)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (binding : Binding) (hb : binding ∈ frame.bindings) (home : Home) (hm : home ∈ layout.homes)
    (name : home.name = binding.decl.name) (direct : home.indirect = false) :
    binding ∈ ControlContext.ownedBindings p frame := by
  obtain ⟨fn, lookup, _⟩ := shape
  have fnFacts := function_lookup p frame.function fn lookup
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnFacts.1 (fnFacts.2.trans function.symm)
  have kind := (checked.2.2.1 home hm).1
  simp only [ControlContext.ownedBindings, lookup]
  apply List.mem_filter.mpr
  refine ⟨hb, ?_⟩
  rw [← name, ← kind, direct]
  rfl

theorem direct_owner_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame))
    (ll rl : FunctionFrame) (lm : ll ∈ image.allocation.frames) (rm : rl ∈ image.allocation.frames)
    (lf : ll.function = left.function) (rf : rl.function = right.function)
    (lb rb : Binding) (bl : lb ∈ left.bindings) (br : rb ∈ right.bindings)
    (lh rh : Home) (lhm : lh ∈ ll.homes) (rhm : rh ∈ rl.homes)
    (ln : lh.name = lb.decl.name) (rn : rh.name = rb.decl.name)
    (ld : lh.indirect = false) (rd : rh.indirect = false) (cell : lb.cell = rb.cell) :
    left = right ∧ lb = rb := by
  have leftShape := active_frame_shape p image a ir s related left hl
  have rightShape := active_frame_shape p image a ir s related right hr
  have leftOwned := direct_binding_owned p candidate image static left leftShape ll lm lf lb bl lh lhm ln ld
  have rightOwned := direct_binding_owned p candidate image static right rightShape rl rm rf rb br rh rhm rn rd
  by_cases frames : left = right
  · subst right
    refine ⟨rfl, ?_⟩
    obtain ⟨_, _, _, _, unique, _⟩ := leftShape
    exact key_injective (·.cell) left.bindings unique lb rb bl br cell
  · have allUnique : ((ir.frame :: ir.callers.map (·.frame)).flatMap
        (fun frame => (ControlContext.ownedBindings p frame).map (·.cell))).Nodup := by
      simpa only [List.map_flatMap, Function.comp_def] using related.cellShape.2.2
    have different := nodup_flatMap_separate (ir.frame :: ir.callers.map (·.frame))
      (fun frame => (ControlContext.ownedBindings p frame).map (·.cell)) allUnique left right hl hr frames
      lb.cell rb.cell (List.mem_map.mpr ⟨lb, leftOwned, rfl⟩) (List.mem_map.mpr ⟨rb, rightOwned, rfl⟩)
    exact False.elim (different cell)

theorem home_name_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (ir : Config) (frame : Frame) (shape : ControlContext.FrameShape p frame)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = frame.function)
    (left right : Home) (hl : left ∈ layout.homes) (hr : right ∈ layout.homes) (same : left.name = right.name) :
    left = right := by
  obtain ⟨fn, lookup, _⟩ := shape
  have names := function_local_names static lookup
  have fnFacts := function_lookup p frame.function fn lookup
  have checked := (static.allocation.2.2.1 layout member).2.2.2.2.2.2.2.1 fn fnFacts.1 (fnFacts.2.trans function.symm)
  have homeNames : (layout.homes.map (·.name)).Nodup := checked.1.symm ▸ names
  exact key_injective (·.name) layout.homes homeNames left right hl hr same

theorem active_frame_unique (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame)) (same : left.function = right.function) : left = right := by
  have names : ((ir.frame :: ir.callers.map (·.frame)).map (·.function)).Nodup := by
    simpa only [List.Nodup, List.map_cons, List.map_map, Function.comp_def] using related.activeDistinct
  exact key_injective (·.function) _ names left right hl hr same

theorem direct_owner_home_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame))
    (ll rl : FunctionFrame) (lm : ll ∈ image.allocation.frames) (rm : rl ∈ image.allocation.frames)
    (lf : ll.function = left.function) (rf : rl.function = right.function)
    (lb rb : Binding) (bl : lb ∈ left.bindings) (br : rb ∈ right.bindings)
    (lh rh : Home) (lhm : lh ∈ ll.homes) (rhm : rh ∈ rl.homes)
    (ln : lh.name = lb.decl.name) (rn : rh.name = rb.decl.name)
    (ld : lh.indirect = false) (rd : rh.indirect = false) (cell : lb.cell = rb.cell) :
    ll = rl ∧ lh = rh := by
  obtain ⟨frames, bindings⟩ := direct_owner_unique p candidate image static a ir s related
    left right hl hr ll rl lm rm lf rf lb rb bl br lh rh lhm rhm ln rn ld rd cell
  subst right
  subst rb
  have layouts := layout_unique p candidate image static ll rl lm rm (lf.trans rf.symm)
  subst rl
  refine ⟨rfl, ?_⟩
  exact home_name_unique p candidate image static ir left (active_frame_shape p image a ir s related left hl)
    ll lm lf lh rh lhm rhm (ln.trans rn.symm)

theorem home_offset_unique (p : Program) (candidate : AllocationCandidate)
    (valid : AllocationValid p candidate) (layout : FunctionFrame) (member : layout ∈ candidate.frames)
    (left right : Home) (hl : left ∈ layout.homes) (hr : right ∈ layout.homes) (same : left.offset = right.offset) :
    left = right := by
  have slots := (valid.2.2.1 layout member).2.2.2.2.2.2.1
  have unique : layout.slots.Nodup := slots.imp (by
    intro a b separate equal
    subst b
    rcases separate with before | after <;> omega)
  have grouped : layout.slots = layout.homes.map (·.offset) ++
      (layout.descriptors.flatMap (fun d => [d.baseOffset, d.lengthOffset]) ++
        layout.results ++ layout.temporaries ++ [layout.savedLink]) := by
    simp only [FunctionFrame.slots, List.append_assoc]
  rw [grouped] at unique
  exact key_injective (·.offset) layout.homes (List.nodup_append.mp unique).1 left right hl hr same

theorem direct_cells_separate (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static atomicWide p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (related : StateRel p image a ir s)
    (left right : Frame) (hl : left ∈ ir.frame :: ir.callers.map (·.frame))
    (hr : right ∈ ir.frame :: ir.callers.map (·.frame))
    (ll rl : FunctionFrame) (lm : ll ∈ image.allocation.frames) (rm : rl ∈ image.allocation.frames)
    (lf : ll.function = left.function) (rf : rl.function = right.function)
    (lb rb : Binding) (bl : lb ∈ left.bindings) (br : rb ∈ right.bindings)
    (lh rh : Home) (lhm : lh ∈ ll.homes) (rhm : rh ∈ rl.homes)
    (ln : lh.name = lb.decl.name) (rn : rh.name = rb.decl.name) (cell : lb.cell ≠ rb.cell) :
    SlotSeparate a.frames (ll.offset + lh.offset) (rl.offset + rh.offset) := by
  by_cases layouts : ll = rl
  · subst rl
    have frames := active_frame_unique p image a ir s related left right hl hr (lf.symm.trans rf)
    subst right
    have homes : lh ≠ rh := by
      intro equal
      have names := frame_binding_names static {ir with frame := left} (active_frame_shape p image a ir s related left hl)
      have bindingEq := key_injective (·.decl.name) left.bindings names lb rb bl br
        (ln.symm.trans ((congrArg Home.name equal).trans rn))
      exact cell (congrArg Binding.cell bindingEq)
    have offsets : lh.offset ≠ rh.offset := by
      intro equal
      exact homes (home_offset_unique p image.allocation static.allocation ll lm lh rh lhm rhm equal)
    exact allocation_local_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
      ll lm lh.offset rh.offset (home_is_slot ll lh lhm) (home_is_slot ll rh rhm) offsets
  · exact allocation_slot_separate p image.allocation static.allocation a.frames related.artifactEntry.frameNoWrap
      ll rl lm rm layouts lh.offset rh.offset (home_is_slot ll lh lhm) (home_is_slot rl rh rhm)

#print axioms direct_binding_owned
#print axioms direct_owner_unique
#print axioms home_name_unique
#print axioms direct_owner_home_unique
#print axioms direct_cells_separate

end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
