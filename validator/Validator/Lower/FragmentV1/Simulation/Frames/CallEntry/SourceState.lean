import Validator.Lower.FragmentV1.Simulation.Frames.Push

/-!
[inferred] During left-to-right setup, freshly allocated callee cells may be
filled while the source frame used for expression evaluation remains the
caller. Only active binding cells constrain that intermediate data relation.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain caller evaluation while constructing fresh callee cells.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem bindingRel_source_cells (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (state : State) (frame : Frame) (layout : FunctionFrame) (active : Bool)
    (cells : ∀ binding ∈ frame.bindings, state.cells binding.cell = ir.state.cells binding.cell)
    (related : BindingRel image a ir s frame layout active) :
    BindingRel image a {ir with state} s frame layout active := by
  intro binding member
  obtain ⟨home, hm, name, ty, aliases, values⟩ := related binding member
  refine ⟨home, hm, name, ty, aliases, ?_⟩
  intro value found
  exact values value ((cells binding member) ▸ found)

theorem stateRel_source_cells (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (related : StateRel p image a ir s) (state : State)
    (memory : state.mem = ir.state.mem) (initialized : state.initialized = ir.state.initialized)
    (counter : ir.state.nextCell ≤ state.nextCell)
    (old : ∀ cell, cell < ir.state.nextCell → state.cells cell = ir.state.cells cell)
    (unallocated : ∀ cell, state.nextCell ≤ cell → state.cells cell = none) :
    StateRel p image a {ir with state} s := by
  refine {related with publicMemory := ?_, publicInitialized := ?_, current := ?_, callers := ?_, cellShape := ?_}
  · simpa only [memory] using related.publicMemory
  · simpa only [initialized] using related.publicInitialized
  · obtain ⟨layout, member, function, bindings, descriptors⟩ := related.current
    exact ⟨layout, member, function, bindingRel_source_cells image a ir s state ir.frame layout true
      (fun binding member => old binding.cell (related.cellShape.1 ir.frame (by simp) binding member)) bindings,
      descriptors⟩
  · intro caller member
    obtain ⟨layout, lm, function, bindings, descriptors⟩ := related.callers caller member
    exact ⟨layout, lm, function, bindingRel_source_cells image a ir s state caller.frame layout false
      (fun binding bm => old binding.cell (related.cellShape.1 caller.frame
        (List.mem_cons_of_mem _ (List.mem_map.mpr ⟨caller, member, rfl⟩)) binding bm)) bindings, descriptors⟩
  · refine ⟨?_, unallocated, related.cellShape.2.2⟩
    intro frame member binding bm
    exact Nat.lt_of_lt_of_le (related.cellShape.1 frame member binding bm) counter

theorem dataRel_source_cells (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (related : DataRel p image a ir s) (state : State)
    (memory : state.mem = ir.state.mem) (initialized : state.initialized = ir.state.initialized)
    (counter : ir.state.nextCell ≤ state.nextCell)
    (old : ∀ cell, cell < ir.state.nextCell → state.cells cell = ir.state.cells cell)
    (unallocated : ∀ cell, state.nextCell ≤ cell → state.cells cell = none) :
    DataRel p image a {ir with state} s := by
  obtain ⟨pc, related⟩ := related
  exact ⟨pc, stateRel_source_cells p image a ir _ related state memory initialized counter old unallocated⟩

theorem call_source_preserved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations callee args site) :: tail)
    (prepared : prepareCall p {ir with todo := tail} destinations callee args = .ok next) :
    SourceCallPreserved p ir next := by
  apply source_call_preserved p candidate image static a ir next s related destinations callee args site tail todo
  simp only [step, perform, performStmt, todo, prepared, bind, Except.bind, pure,
    Except.pure, Functor.map, Except.map]

theorem savedLinks_entry (p : Program) (image : Image) (a : EntryInput)
    (s : FragmentV1Machine.State) (frames : List Frame) (callers : List Caller)
    (related : SavedLinkRel p image a s frames callers) :
    ∃ frame ∈ frames, frame.function = p.entry.function := by
  induction frames generalizing callers with
  | nil => cases callers <;> cases related
  | cons frame frames ih =>
    cases callers with
    | nil =>
      cases frames with
      | nil => exact ⟨frame, by simp, related.1⟩
      | cons next rest => cases related
    | cons caller rest =>
      cases frames
      all_goals
        obtain ⟨_, older⟩ := related
        obtain ⟨root, member, name⟩ := ih rest older
        exact ⟨root, List.mem_cons_of_mem _ member, name⟩

theorem callee_nonentry (p : Program) (image : Image) (a : EntryInput)
    (ir next : Config) (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (callee : Name) (args : List CallArg) (tail : List Task)
    (prepared : prepareCall p {ir with todo := tail} destinations callee args = .ok next) :
    callee ≠ p.entry.function := by
  have nonrecursive := prepareCall_nonrecursive p {ir with todo := tail} next destinations callee args prepared
  obtain ⟨root, member, rootName⟩ := savedLinks_entry p image a s _ _ related.savedLinks
  intro rootCall
  have same : callee = root.function := rootCall.trans rootName.symm
  rcases List.mem_cons.mp member with rfl | older
  · exact nonrecursive.1 same
  · obtain ⟨caller, hcaller, hframe⟩ := List.mem_map.mp older
    exact nonrecursive.2 caller hcaller (same.trans (congrArg Frame.function hframe.symm))

#print axioms stateRel_source_cells
#print axioms call_source_preserved
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
