import Validator.Lower.FragmentV1.Simulation.Frames.Aliases
import Validator.Lower.FragmentV1.Simulation.Frames.Context

/-!
[inferred] Instantiate argument alias invariants for an arbitrary related
caller. The static recipe supplies name uniqueness; fresh allocation supplies
the initial exclusive cells. No callee execution theorem is consumed.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — call setup preserves ancestor values and unique callee cells.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem prepareCall_aliases (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) {relatedTodo : List Task}
    (related : StateRel p image a {ir with todo := relatedTodo} s)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next) :
    (next.frame.bindings.map (·.cell)).Nodup ∧
      ∀ cell, cell < ir.state.nextCell → next.state.cells cell = ir.state.cells cell := by
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, nextEq⟩ :=
    prepareCall_effect p ir next destinations callee args h
  have callerNames := frame_binding_names static ir related.frameShape.1
  obtain ⟨_, _, _, _, callerCells, _⟩ := related.frameShape.1
  let calleeIR : Config := {ir with frame := {ir.frame with function := callee}}
  obtain ⟨ctx, hc⟩ := lookup_context static calleeIR fn lookup
  have same : ctx.fn = fn := Except.ok.inj (hc.2.2.1.symm.trans lookup)
  have fnNames := context_local_names p image calleeIR ctx hc
  rw [same] at fnNames
  have declarations := allocateFrame_declarations fn ir.state state frame allocated
  have initialNames : (frame.bindings.map (·.decl.name)).Nodup := by
    have names := congrArg (List.map Local.name) declarations
    have eq : frame.bindings.map (·.decl.name) = fn.locals.map (·.name) := by
      simpa only [List.map_map, Function.comp_def] using names
    rw [eq]
    exact fnNames
  have fresh : Borrowed ir.state.nextCell ir.frame {callee := frame, state} := by
    intro binding member old
    have lower := (allocateFrame_cell_bounds fn ir.state state frame allocated binding member).1
    omega
  have aliases := prepareArgs_aliases ir.state.nextCell ir.frame _ prepared fn.params args arguments
    callerNames callerCells (fun b hb => related.cellShape.1 ir.frame (by simp) b hb) initialNames
    (allocateFrame_cells_nodup fn ir.state state frame allocated) fresh
  refine ⟨?_, ?_⟩
  · simpa only [nextEq] using aliases.2.1
  · intro cell old
    rw [nextEq]
    obtain ⟨_, _, _, stateEq⟩ := allocateFrame_effect fn ir.state frame state allocated
    exact (aliases.2.2.2 cell old).trans (by rw [stateEq])

theorem prepareCall_old_binding (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) {relatedTodo : List Task}
    (related : StateRel p image a {ir with todo := relatedTodo} s)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next)
    (frame : Frame) (active : frame ∈ ir.frame :: ir.callers.map (·.frame))
    (binding : Binding) (member : binding ∈ frame.bindings) :
    next.state.cells binding.cell = ir.state.cells binding.cell :=
  (prepareCall_aliases p candidate image static a ir next s related destinations callee args h).2
    binding.cell (related.cellShape.1 frame active binding member)

theorem prepareCall_nonrecursive (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next) :
    callee ≠ ir.frame.function ∧ ∀ caller ∈ ir.callers, callee ≠ caller.frame.function := by
  cases recursive : (ir.frame.function == callee || ir.callers.any (·.frame.function == callee)) with
  | true => simp [prepareCall, recursive, bind, Except.bind] at h
  | false =>
    obtain ⟨current, callers⟩ := Bool.or_eq_false_iff.mp recursive
    refine ⟨?_, ?_⟩
    · intro same
      simp only [same, beq_self_eq_true] at current
      contradiction
    · intro caller member same
      have absent := List.any_eq_false.mp callers caller member
      simp only [same, beq_self_eq_true] at absent
      contradiction

theorem prepareCall_activeDistinct (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next)
    (distinct : (ir.frame.function :: ir.callers.map (·.frame.function)).Pairwise Ne) :
    (next.frame.function :: next.callers.map (·.frame.function)).Pairwise Ne := by
  obtain ⟨_, _, _, fn, lookup, _, function, _, _, callers⟩ :=
    prepareCall_preserves p ir next destinations callee args h
  have name := (function_lookup p callee fn lookup).2
  have fresh := prepareCall_nonrecursive p ir next destinations callee args h
  rw [function, name, callers]
  apply List.pairwise_cons.mpr
  refine ⟨?_, distinct⟩
  intro function member
  rcases List.mem_cons.mp member with rfl | member
  · exact fresh.1
  · obtain ⟨caller, callerMember, rfl⟩ := List.mem_map.mp member
    exact fresh.2 caller callerMember

#print axioms prepareCall_aliases
#print axioms prepareCall_old_binding
#print axioms prepareCall_activeDistinct

end Validator.Lower.FragmentV1.Simulation.Frames
