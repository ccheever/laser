import Validator.Lower.FragmentV1.Simulation.Frames.Spill
import Validator.Lower.FragmentV1.Simulation.Frames.SourceFrame

/-!
[inferred] Pushing a fresh callee retains every older frame's exact permitted
ancestor list. The spill values turn the caller's active register relation
into the inactive full-slot relation before callee register initialization.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve suspended caller aliases across a frame push.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem olderCallers_push (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg) (prepared : prepareCall p ir destinations callee args = .ok next)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame)) :
    olderCallers next frame = olderCallers ir frame := by
  obtain ⟨_, _, _, fn, lookup, _, function, _, _, callers⟩ := prepareCall_preserves p ir next destinations callee args prepared
  have name := (function_lookup p callee fn lookup).2
  rw [name] at function
  have fresh := prepareCall_nonrecursive p ir next destinations callee args prepared
  have different : frame.function ≠ callee := by
    rcases List.mem_cons.mp active with rfl | saved
    · exact Ne.symm fresh.1
    · obtain ⟨caller, hm, rfl⟩ := List.mem_map.mp saved
      exact Ne.symm (fresh.2 caller hm)
  by_cases current : frame.function = ir.frame.function
  · simp [olderCallers, function, callers, current, Ne.symm fresh.1]
  · simp [olderCallers, function, callers, different, current, Ne.symm current]

theorem bindingRel_source_push (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s t : FragmentV1Machine.State) {relatedTodo : List Task}
    (related : StateRel p image a {ir with todo := relatedTodo} s)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (prepared : prepareCall p ir destinations callee args = .ok next)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame)) (layout : FunctionFrame)
    (binding : BindingRel image a ir t frame layout false) : BindingRel image a next t frame layout false := by
  intro b hb
  obtain ⟨home, hm, name, ty, aliases, values⟩ := binding b hb
  refine ⟨home, hm, name, ty, ?_, ?_⟩
  · simpa only [olderCallers_push p ir next destinations callee args prepared frame active] using aliases
  · intro value hv
    rw [prepareCall_old_binding p candidate image static a ir next s related destinations callee args prepared frame active b hb] at hv
    exact values value hv

theorem deactivate_current (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s t : FragmentV1Machine.State)
    (original : StateRel p image a ir s) (data : DataRel p image a ir t)
    (layout : FunctionFrame) (member : layout ∈ image.allocation.frames) (function : layout.function = ir.frame.function)
    (spilled : ∀ home ∈ layout.homes, ∀ r, home.register = some r →
      t.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r) :
    BindingRel image a ir t ir.frame layout false := by
  obtain ⟨pc, related⟩ := data
  obtain ⟨originalLayout, om, ofn, originalBinding, _⟩ := original.current
  have oldSame := layout_unique p candidate image static originalLayout layout om member (ofn.trans function.symm)
  subst originalLayout
  obtain ⟨currentLayout, cm, cfn, currentBinding, _⟩ := related.current
  have currentSame := layout_unique p candidate image static currentLayout layout cm member (cfn.trans function.symm)
  subst currentLayout
  intro binding hb
  obtain ⟨home, hm, name, ty, aliases, values⟩ := currentBinding binding hb
  refine ⟨home, hm, name, ty, aliases, ?_⟩
  intro value hv
  obtain ⟨accepted, stored⟩ := values value hv
  refine ⟨accepted, ?_⟩
  cases indirect : home.indirect with
  | true => simpa only [withPC, SlotInitialized, indirect, Bool.not_true, Bool.and_false, Bool.false_and, Bool.false_eq_true, ite_false, ite_true] using stored
  | false =>
    cases register : home.register with
    | none => simpa only [withPC, SlotInitialized, indirect, register, Option.isSome_none, Bool.and_false, Bool.false_and, Bool.false_eq_true, ite_false] using stored
    | some r =>
      obtain ⟨oldHome, oh, oldName, _, _, oldValues⟩ := originalBinding binding hb
      have homes := home_name_unique p candidate image static ir ir.frame original.frameShape.1 layout member function
        oldHome home oh hm (oldName.trans name.symm)
      subst oldHome
      have bits : s.machine.x r = valueBits value := by simpa [indirect, register] using (oldValues value hv).2
      have full := (spilled home hm r register).trans bits
      have typed : home.ty.accepts value = true := ty.symm ▸ accepted
      have read := scalar_read_of_bits home.ty value t.machine.mem (homeAddress a layout home)
        (home_scalar p candidate image static layout member home hm) typed full
      have initialized : SlotInitialized t (homeAddress a layout home) :=
        (related.homeStorage ir.frame (by simp) layout member function home hm).1
      simpa only [Bool.false_and, Bool.false_eq_true, ite_false, indirect, ← ty] using
        (show SlotInitialized t (homeAddress a layout home) ∧ home.ty.read t.machine.mem (homeAddress a layout home) = value ∧
          t.machine.mem.readLE (homeAddress a layout home) 8 = valueBits value from ⟨initialized, read, full⟩)

theorem pushed_callers (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s t : FragmentV1Machine.State) {relatedTodo : List Task}
    (original : StateRel p image a {ir with todo := relatedTodo} s)
    (data : DataRel p image a {ir with todo := relatedTodo} t)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (prepared : prepareCall p ir destinations callee args = .ok next)
    (spilled : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      ∀ home ∈ layout.homes, ∀ r, home.register = some r →
        t.machine.mem.readLE (homeAddress a layout home) 8 = s.machine.x r) :
    ∀ caller ∈ next.callers, ∃ layout ∈ image.allocation.frames,
      layout.function = caller.frame.function ∧ BindingRel image a next t caller.frame layout false ∧
        DescriptorRel a caller.frame layout t := by
  obtain ⟨_, _, _, _, _, _, _, _, _, callers⟩ := prepareCall_preserves p ir next destinations callee args prepared
  obtain ⟨pc, related⟩ := data
  intro caller hm
  rw [callers] at hm
  rcases List.mem_cons.mp hm with rfl | older
  · obtain ⟨layout, hl, function, _, descriptors⟩ := related.current
    refine ⟨layout, hl, function, ?_, descriptors⟩
    apply bindingRel_source_push p candidate image static a ir next s t original destinations callee args prepared
      ir.frame (by simp) layout
    exact deactivate_current p candidate image static a {ir with todo := relatedTodo} s t original
      ⟨pc, related⟩ layout hl function (spilled layout hl function)
  · obtain ⟨layout, hl, function, bindings, descriptors⟩ := related.callers caller older
    refine ⟨layout, hl, function, ?_, descriptors⟩
    exact bindingRel_source_push p candidate image static a ir next s t original destinations callee args prepared
      caller.frame (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, older, rfl⟩)) layout bindings

#print axioms olderCallers_push
#print axioms bindingRel_source_push
#print axioms deactivate_current
#print axioms pushed_callers

end Validator.Lower.FragmentV1.Simulation.Frames
