import Validator.Lower.FragmentV1.Simulation.Frames.CallAliases
import Validator.Lower.FragmentV1.Simulation.Frames.Buffers

/-!
[inferred] Successful calls preserve declared frame shape, provided the
syntactic recipe's ban on private buffer actuals is supplied. All cell and
buffer uniqueness facts come from the actual preparation, not a callee oracle.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain the complete source frame shape across a call.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

theorem prepareArgs_declarations (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg)
    (h : prepareArgs caller before params args = .ok after) :
    after.callee.bindings.map (·.decl) = before.callee.bindings.map (·.decl) := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; rfl
    | cons arg args => simp [prepareArgs] at h
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at h
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs, first, bind, Except.bind] at h
      | ok middle =>
        have last : prepareArgs caller middle params args = .ok after := by
          simpa [prepareArgs, first, bind, Except.bind] using h
        exact (ih middle args last).trans (argument_declarations caller before middle param arg first)

theorem prepareCall_noPoolCollision (p : Program) (ir next : Config) (destinations : List Name)
    (callee : Name) (args : List CallArg) (fn : Function) (frame : Frame) (state : State)
    (prepared : Prepared) (h : prepareCall p ir destinations callee args = .ok next)
    (lookup : p.function callee = .ok fn)
    (allocated : allocateFrame fn ir.state = .ok (frame, state))
    (arguments : prepareArgs ir.frame {callee := frame, state} fn.params args = .ok prepared) :
    (ir.frame.buffers.filter (·.role == .constant)).any
      (fun buffer => prepared.callee.buffers.any (·.name == buffer.name)) = false := by
  unfold prepareCall at h
  split at h
  · contradiction
  · simp only [lookup, bind, Except.bind] at h
    split at h
    · contradiction
    · cases targets : destinations.mapM ir.frame.binding with
      | error message => simp [targets] at h
      | ok targets =>
        simp only [targets] at h
        split at h
        · contradiction
        · simp only [allocated, arguments] at h
          split at h
          · contradiction
          · rename_i noCollision
            exact Bool.eq_false_iff.mpr noCollision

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

#print axioms prepareCall_frameShape

end Validator.Lower.FragmentV1.Simulation.Frames
