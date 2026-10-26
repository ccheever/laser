import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.CallEntry.Private

/-!
[observed] Transport S3's source preparation and pool inheritance. These
proofs use only checked declarations and source frame/cell shape, so no
backing memory for undefined locals is needed.
-- @ref LLP 0002.003#118-s4-the-route — preserve caller cells and callee source shape under defined-only initialization.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
open R3
open Showcase.FragmentV1
open Simulation.Frames
open Showcase.FragmentV1.Hoare.CoreRules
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
  have same : ctx.fn = fn := Except.ok.inj (hc.2.2.2.1.symm.trans lookup)
  have fnNames := Simulation.Frames.context_local_names p image calleeIR (oldContext ctx) (context_s3 hc)
  change (ctx.fn.locals.map (·.name)).Nodup at fnNames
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
theorem prepareCall_frameShape (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) {relatedTodo : List Task}
    (related : StateRel p image a {ir with todo := relatedTodo} s)
    (destinations : List Name) (callee : Name) (args : List CallArg)
    (h : prepareCall p ir destinations callee args = .ok next)
    (privateArgs : NoPrivateArgs p args) :
    ControlContext.FrameShape p next.frame ∧
      ∀ caller ∈ next.callers, ControlContext.FrameShape p caller.frame := by
  have aliases := prepareCall_aliases p candidate image static a ir next s related destinations callee args h
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, nextEq⟩ :=
    prepareCall_effect p ir next destinations callee args h
  have fnName := (function_lookup p callee fn lookup).2
  obtain ⟨frameName, frameResults, frameBuffers, _⟩ := allocateFrame_effect fn ir.state frame state allocated
  have preserved := prepareArgs_preserves ir.frame _ prepared fn.params args arguments
  have calleeName : prepared.callee.function = callee := preserved.2.2.2.2.1.trans (frameName.trans fnName)
  have declarations := (prepareArgs_declarations ir.frame _ prepared fn.params args arguments).trans
    (allocateFrame_declarations fn ir.state state frame allocated)
  have results := preserved.2.2.2.2.2.trans frameResults
  obtain ⟨_, _, _, _, _, callerBufferNames, _, privateName⟩ := related.frameShape.1
  have emptyNames : (frame.buffers.map (·.name)).Nodup := by simp [frameBuffers]
  have emptyPrivate : ∀ buffer ∈ frame.buffers, buffer.role ≠ .frames := by simp [frameBuffers]
  have buffers := prepareArgs_buffers p ir.frame _ prepared fn.params args arguments emptyNames
    privateName privateArgs emptyPrivate
  let pools := ir.frame.buffers.filter (·.role == .constant)
  have poolNames : (pools.map (·.name)).Nodup :=
    (List.filter_sublist.map (fun b : Buffer => b.name)).nodup callerBufferNames
  have collision := prepareCall_noPoolCollision p ir next destinations callee args fn frame state prepared
    h lookup allocated arguments
  have unique : ((prepared.callee.buffers ++ pools).map (·.name)).Nodup := by
    rw [List.map_append]
    apply List.nodup_append.mpr
    refine ⟨buffers.1, poolNames, ?_⟩
    intro left leftMember right rightMember same
    obtain ⟨first, firstMember, firstName⟩ := List.mem_map.mp leftMember
    obtain ⟨second, secondMember, secondName⟩ := List.mem_map.mp rightMember
    have absent := List.any_eq_false.mp collision second secondMember
    have absent := List.any_eq_false.mp (Bool.eq_false_iff.mpr absent) first firstMember
    have name : first.name = second.name := firstName.trans (same.trans secondName.symm)
    rw [name, beq_self_eq_true] at absent
    contradiction
  refine ⟨?_, ?_⟩
  · refine ⟨fn, ?_, ?_, ?_, ?_, ?_, ?_, ?_⟩
    · simpa only [nextEq, calleeName] using lookup
    · simpa only [nextEq] using declarations
    · simpa only [nextEq] using results
    · exact aliases.1
    · simpa only [nextEq] using unique
    · intro spec param
      obtain ⟨buffer, member, shape⟩ := buffers.2.2.1 spec param
      exact ⟨buffer, by simpa only [nextEq] using List.mem_append_left pools member, shape⟩
    · intro buffer member role
      rw [nextEq] at member
      rcases List.mem_append.mp member with parameter | pool
      · exact False.elim (buffers.2.2.2 buffer parameter role)
      · have constant := (List.mem_filter.mp pool).2
        rw [role] at constant
        contradiction
  · intro caller member
    rw [nextEq] at member
    rcases List.mem_cons.mp member with rfl | older
    · exact related.frameShape.1
    · exact related.frameShape.2 caller older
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
    exact ⟨layout, member, function, Simulation.Frames.CallEntry.bindingRel_source_cells image a ir s state ir.frame layout true
      (fun binding member => old binding.cell (related.cellShape.1 ir.frame (by simp) binding member)) bindings,
      descriptors⟩
  · intro caller member
    obtain ⟨layout, lm, function, bindings, descriptors⟩ := related.callers caller member
    exact ⟨layout, lm, function, Simulation.Frames.CallEntry.bindingRel_source_cells image a ir s state caller.frame layout false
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
theorem callee_nonentry (p : Program) (image : Image) (a : EntryInput)
    (ir next : Config) (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (callee : Name) (args : List CallArg) (tail : List Task)
    (prepared : prepareCall p {ir with todo := tail} destinations callee args = .ok next) :
    callee ≠ p.entry.function := by
  have nonrecursive := prepareCall_nonrecursive p {ir with todo := tail} next destinations callee args prepared
  obtain ⟨root, member, rootName⟩ := Simulation.Frames.CallEntry.savedLinks_entry p image a s _ _ related.savedLinks
  intro rootCall
  have same : callee = root.function := rootCall.trans rootName.symm
  rcases List.mem_cons.mp member with rfl | older
  · exact nonrecursive.1 same
  · obtain ⟨caller, hcaller, hframe⟩ := List.mem_map.mp older
    exact nonrecursive.2 caller hcaller (same.trans (congrArg Frame.function hframe.symm))

theorem call_source_preserved (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (callee : Name) (args : List CallArg) (site : Site) (tail : List Task)
    (todo : ir.todo = .stmt (.call destinations callee args site) :: tail)
    (prepared : prepareCall p {ir with todo := tail} destinations callee args = .ok next) :
    SourceCallPreserved p ir next := by
  have privateArgs := current_call_not_private p candidate image static a ir s related
    destinations callee args site tail todo
  have frames := prepareCall_frameShape p candidate image static a {ir with todo := tail} next s related
    destinations callee args prepared privateArgs
  have aliases := prepareCall_aliases p candidate image static a {ir with todo := tail} next s related
    destinations callee args prepared
  have effects := prepareCall_preserves p {ir with todo := tail} next destinations callee args prepared
  exact {
    frameShape := frames
    cellShape := prepareCall_cellShape p {ir with todo := tail} next destinations callee args prepared related.cellShape
    activeDistinct := prepareCall_activeDistinct p {ir with todo := tail} next destinations callee args prepared
      related.activeDistinct
    oldCells := aliases.2
    memory := effects.1
    initialized := effects.2.1
    accesses := effects.2.2.1 }

theorem formal_not_pool (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (spec : BufferParam) (member : Param.buffer spec ∈ fn.params) : spec.name ∉ p.constants.map (·.name) := by
  let ghost : Config := {ir with frame := {ir.frame with function := fn.name}}
  obtain ⟨ctx, context⟩ := lookup_context static ghost fn lookup
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.2.1.symm.trans lookup)
  have checked := (static.allocation.2.2.1 ctx.frame context.2.2.2.2.2.1).2.2.2.2.2.2.2.1 ctx.fn
    (Simulation.Expressions.context_function_member p image ghost (oldContext ctx) (context_s3 context))
    (context.2.2.2.2.1.trans context.2.2.2.2.2.2.1.symm)
  have descriptor : spec.name ∈ ctx.frame.descriptors.map (·.name) := by
    rw [checked.2.1, fnEq]
    exact List.mem_filterMap.mpr ⟨.buffer spec, member, rfl⟩
  have staticFrameRun := context.2.2.2.2.2.2.2.1
  have bufferNames := Simulation.Expressions.validated_buffer_names p ctx.fn ctx.types static.valid
    (Simulation.Expressions.context_function_member p image ghost (oldContext ctx) (context_s3 context)) staticFrameRun
  rw [Simulation.Expressions.static_buffer_names p ctx.fn ctx.types staticFrameRun] at bufferNames
  have unique := List.nodup_append.mp (show (ctx.frame.descriptors.map (·.name) ++ p.constants.map (·.name)).Nodup from by
    rw [checked.2.1]
    exact bufferNames)
  intro pool
  exact unique.2.2 spec.name descriptor spec.name pool rfl
theorem call_pools (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (preparedCall : prepareCall p {ir with todo := tail} destinations name args = .ok next) :
    ∀ frame ∈ next.frame :: next.callers.map (·.frame), ∀ buffer ∈ frame.buffers,
      buffer.role = .constant → Simulation.Frames.CallEntry.PoolBuffer p a buffer := by
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, nextEq⟩ :=
    prepareCall_effect p {ir with todo := tail} next destinations name args preparedCall
  have selfLookup : p.function fn.name = .ok fn := by rw [(lookup_function lookup).2]; exact lookup
  have callerPools := related.constants ir.frame (by simp)
  have empty := (allocateFrame_effect fn ir.state frame state allocated).2.2.1
  have preparedPools := Simulation.Frames.CallEntry.arguments_pools p a ir.frame {callee := frame, state} prepared fn.params args arguments callerPools
    (fun buffer hm _ => by simp only [empty, List.not_mem_nil] at hm)
    (fun spec hm => formal_not_pool p candidate image static ir fn selfLookup spec hm)
  intro active am buffer bm constant
  rw [nextEq] at am
  rcases List.mem_cons.mp am with same | older
  · subst active
    rcases List.mem_append.mp bm with parameter | pool
    · exact preparedPools buffer parameter constant
    · exact callerPools buffer (List.mem_filter.mp pool).1 constant
  · simp only [List.map_cons, List.mem_cons] at older
    rcases older with same | older
    · subst active
      exact callerPools buffer bm constant
    · exact related.constants active (List.mem_cons_of_mem _ older) buffer bm constant

#print axioms call_pools
#print axioms call_source_preserved
#print axioms prepareCall_aliases
#print axioms prepareCall_frameShape
#print axioms stateRel_source_cells
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.CallEntry
