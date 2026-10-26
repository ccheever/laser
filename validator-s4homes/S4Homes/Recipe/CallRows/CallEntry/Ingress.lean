import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.StoreRegister
import S4Homes.Recipe.CallRows.CallEntry.Descriptors

/-!
[observed] Defined-only ingress consists of saving LR and loading supplied
value parameters. No initialization obligation is imposed on other locals.
-- @ref LLP 0002.003#118-s4-the-route — omit the zero loop at callee ingress.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Simulation.Frames
open Simulation.Frames.CallEntry (PreparedBindings PreparedDescriptors ReadyBinding ReadyDescriptor
  SourcePrepared descriptor_link_ne home_nonHome_ne nonHomeSlots)
set_option backward.isDefEq.respectTransparency false

theorem prologue_factor (fn : Function) (frame : FunctionFrame) :
    prologue fn frame = (do slot false 30 frame frame.savedLink; loadLoop frame fn.params) := by
  have loop : (do
      for param in fn.params do
        if let .value name := param then
          let h ← home frame name
          if let some reg := h.register then
            memoryAt true .x (homeRegister reg) 6 (frame.offset + h.offset)) = loadLoop frame fn.params := by
    unfold loadLoop loadParameter
    congr 2
    funext param acc
    cases param with
    | inout names | buffer spec => all_goals rfl
    | value name =>
      simp only [bind_assoc]
      congr 1
      funext home
      cases home.register <;> simp only [bind_assoc, pure_bind]
  exact congrArg (fun action : Build Unit => do slot false 30 frame frame.savedLink; action) loop

theorem prologue_prefix (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s)
    (whole : BuildState) (labels all : Labels) (bytes : Nat)
    (gathered : gatherLabels whole.items 0 {} = .ok (labels, bytes))
    (pools : withPools labels image.poolOffsets = .ok all)
    (resolved : resolveItems labels all whole.items 0 = .ok image.intentions)
    (fn : Function) (callee : FunctionFrame) (member : callee ∈ image.allocation.frames)
    (fresh : ∀ frame ∈ ir.frame :: ir.callers.map (·.frame), callee.function ≠ frame.function)
    (prepared : Prepared) (ready : PreparedBindings image a ir callee prepared s)
    (descriptors : PreparedDescriptors a callee prepared s)
    (start finish : Nat) (window : Window whole (prologue fn callee) start finish)
    (pc : s.machine.pc = a.imageBase + BitVec.ofNat 64 start) :
    ∃ t loadStart, Word.Segment image s t ∧ DataRel p image a ir t ∧
      t.machine.pc = a.imageBase + BitVec.ofNat 64 loadStart ∧
      Window whole (loadLoop callee fn.params) loadStart finish ∧
      PreparedBindings image a ir callee prepared t ∧ PreparedDescriptors a callee prepared t ∧
      t.machine.mem.readLE (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) 8 = s.machine.x 30 ∧
      SlotInitialized t (a.frames + BitVec.ofNat 64 (callee.offset + callee.savedLink)) ∧
      LiveSlotsSame image a ir s t := by
  rw [prologue_factor] at window
  obtain ⟨_, loadStart, saveWindow, loadWindow⟩ := window_bind whole _ _ (tail_slot _ _ _ _)
    (fun _ => tail_loadLoop _ _) start finish window
  obtain ⟨t, segment, data, endPC, saved, initialized, same, live, _⟩ :=
    register_store_window p candidate image static a ir s data whole labels all bytes gathered pools resolved
      callee member fresh 30 (by decide) callee.savedLink (live_is_slot callee _ (live_link callee))
      start loadStart saveWindow pc
  refine ⟨t, loadStart, segment, data, endPC, loadWindow, ?_, ?_, saved, initialized, live⟩
  · intro binding bm supplied
    apply ReadyBinding.transport image a ir callee prepared.state prepared.state s t binding
      (ready binding bm supplied) rfl
    intro home hm name
    exact same home.offset (home_is_slot callee home hm)
      (home_nonHome_ne p image.allocation static.allocation callee member home hm callee.savedLink
        (by simp [nonHomeSlots]))
  · intro buffer bm
    apply ReadyDescriptor.transport a callee s t buffer (descriptors buffer bm)
    intro home hm name
    have slots := live_descriptor callee home hm
    exact ⟨same _ (live_is_slot callee _ slots.1)
      (descriptor_link_ne p image.allocation static.allocation callee member home hm).1,
      same _ (live_is_slot callee _ slots.2)
      (descriptor_link_ne p image.allocation static.allocation callee member home hm).2⟩

theorem prepared_parameter_homes (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (fn : Function) (lookup : p.function fn.name = .ok fn)
    (callee : FunctionFrame) (member : callee ∈ image.allocation.frames) (function : callee.function = fn.name)
    (prepared : Prepared) (source : SourcePrepared fn ir.state.nextCell ir.frame ir.state prepared)
    (ready : PreparedBindings image a ir callee prepared s)
    (supplied : ∀ name, name ∈ prepared.supplied ↔ name ∈ fn.params.flatMap
      Simulation.Frames.CallEntry.parameterNames) :
    ParameterHomes a callee fn.params s := by
  have checked := (static.allocation.2.2.1 callee member).2.2.2.2.2.2.2.1 fn
    (lookup_function lookup).1 function.symm
  have names : (callee.homes.map (·.name)).Nodup := by
    rw [checked.1, ← source.declarations, List.map_map]
    exact source.names
  intro home hm param
  obtain ⟨decl, declMember, declName, _⟩ := (checked.2.2.1 home hm).2.1
  have declarations : decl ∈ prepared.callee.bindings.map (·.decl) := source.declarations.symm ▸ declMember
  obtain ⟨binding, bindingMember, bindingDecl⟩ := List.mem_map.mp declarations
  have name : binding.decl.name = home.name := (congrArg Local.name bindingDecl).trans declName.symm
  have present : binding.decl.name ∈ prepared.supplied := (supplied _).mpr (by
    rw [name]
    exact List.mem_flatMap.mpr ⟨.value home.name, param, by simp [Simulation.Frames.CallEntry.parameterNames]⟩)
  obtain ⟨other, otherMember, otherName, _, initialized, _⟩ := ready binding bindingMember present
  have same := key_injective Home.name callee.homes names other home otherMember hm (otherName.trans name)
  exact same ▸ initialized

#print axioms prologue_prefix
#print axioms prepared_parameter_homes
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
