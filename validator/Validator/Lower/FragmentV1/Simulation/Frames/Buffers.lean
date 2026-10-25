import Validator.Lower.FragmentV1.Simulation.Frames.Prepare

/-!
[inferred] Buffer arguments append checked parameter descriptors and retain
older buffers. A syntactic non-private actual prevents renaming the private
arena into an executable parameter; the certificate must supply that fact.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve descriptor names, modes, and private-arena identity.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames
open Showcase.FragmentV1
set_option backward.isDefEq.respectTransparency false

def NoPrivateArg (p : Program) : CallArg → Prop
  | .buffer name => name ≠ p.entry.frameArea
  | _ => True

def NoPrivateArgs (p : Program) (args : List CallArg) : Prop := ∀ arg ∈ args, NoPrivateArg p arg

theorem argument_buffers (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (h : prepareArg caller before param arg = .ok after) :
    ∀ buffer ∈ before.callee.buffers, buffer ∈ after.callee.buffers := by
  cases argumentTransfer caller before after param arg h with
  | value => intro buffer member; exact member
  | inout => intro buffer member; exact member
  | buffer => intro buffer member; exact List.mem_append_left _ member

theorem argument_buffer_param (caller : Frame) (before after : Prepared)
    (spec : BufferParam) (arg : CallArg)
    (h : prepareArg caller before (.buffer spec) arg = .ok after) :
    ∃ buffer ∈ after.callee.buffers,
      buffer.name = spec.name ∧ buffer.layout = spec.layout ∧ buffer.writable = spec.writable := by
  cases argumentTransfer caller before after (.buffer spec) arg h with
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    exact ⟨{buffer with name := spec.name, writable := spec.writable},
      List.mem_append_right _ (List.mem_singleton_self _), rfl, layout, rfl⟩

theorem argument_buffer_names (caller : Frame) (before after : Prepared) (param : Param) (arg : CallArg)
    (h : prepareArg caller before param arg = .ok after)
    (unique : (before.callee.buffers.map (·.name)).Nodup) :
    (after.callee.buffers.map (·.name)).Nodup := by
  cases argumentTransfer caller before after param arg h with
  | value => exact unique
  | inout => exact unique
  | buffer spec actual buffer source layout writable unreserved unshared unsupplied =>
    rw [List.map_append]
    apply List.nodup_append.mpr
    refine ⟨unique, by simp, ?_⟩
    intro old oldMember new newMember same
    have newName : new = spec.name := List.mem_singleton.mp newMember
    rw [newName] at same
    obtain ⟨oldBuffer, bufferMember, nameEq⟩ := List.mem_map.mp oldMember
    have absent := List.any_eq_false.mp unsupplied oldBuffer bufferMember
    rw [nameEq, same] at absent
    simp at absent

theorem argument_no_private (p : Program) (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg) (h : prepareArg caller before param arg = .ok after)
    (privateName : ∀ buffer ∈ caller.buffers, buffer.role = .frames → buffer.name = p.entry.frameArea)
    (actual : NoPrivateArg p arg)
    (beforePrivate : ∀ buffer ∈ before.callee.buffers, buffer.role ≠ .frames) :
    ∀ buffer ∈ after.callee.buffers, buffer.role ≠ .frames := by
  cases argumentTransfer caller before after param arg h with
  | value => exact beforePrivate
  | inout => exact beforePrivate
  | buffer spec name buffer source layout writable unreserved unshared unsupplied =>
    intro forwarded member role
    rcases List.mem_append.mp member with old | new
    · exact beforePrivate forwarded old role
    · have same : forwarded = {buffer with name := spec.name, writable := spec.writable} :=
        List.mem_singleton.mp new
      subst forwarded
      have member : buffer ∈ caller.buffers := by
        unfold Frame.buffer at source
        cases found : caller.buffers.find? (·.name == name) with
        | none => simp [found, Option.toExcept] at source
        | some actual =>
          have same : actual = buffer := by simpa [found, Option.toExcept] using source
          exact same ▸ List.mem_of_find?_eq_some found
      have nameEq : buffer.name = name := by
        unfold Frame.buffer at source
        cases found : caller.buffers.find? (·.name == name) with
        | none => simp [found, Option.toExcept] at source
        | some actual =>
          have same : actual = buffer := by simpa [found, Option.toExcept] using source
          subst actual
          simpa using List.find?_some found
      exact actual (nameEq.symm.trans (privateName buffer member role))

theorem prepareArgs_buffers (p : Program) (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg)
    (h : prepareArgs caller before params args = .ok after)
    (unique : (before.callee.buffers.map (·.name)).Nodup)
    (privateName : ∀ buffer ∈ caller.buffers, buffer.role = .frames → buffer.name = p.entry.frameArea)
    (actuals : NoPrivateArgs p args)
    (beforePrivate : ∀ buffer ∈ before.callee.buffers, buffer.role ≠ .frames) :
    (after.callee.buffers.map (·.name)).Nodup ∧
    (∀ buffer ∈ before.callee.buffers, buffer ∈ after.callee.buffers) ∧
    (∀ spec, Param.buffer spec ∈ params → ∃ buffer ∈ after.callee.buffers,
      buffer.name = spec.name ∧ buffer.layout = spec.layout ∧ buffer.writable = spec.writable) ∧
    (∀ buffer ∈ after.callee.buffers, buffer.role ≠ .frames) := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases h; exact ⟨unique, fun _ h => h, by simp, beforePrivate⟩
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
        have tail := ih middle args last (argument_buffer_names caller before middle param arg first unique)
          (fun q hq => actuals q (List.mem_cons_of_mem _ hq))
          (argument_no_private p caller before middle param arg first privateName
            (actuals arg (by simp)) beforePrivate)
        refine ⟨tail.1, fun b hb => tail.2.1 b (argument_buffers caller before middle param arg first b hb), ?_,
          tail.2.2.2⟩
        intro spec member
        rcases List.mem_cons.mp member with head | rest
        · subst param
          obtain ⟨buffer, bufferMember, shape⟩ := argument_buffer_param caller before middle spec arg first
          exact ⟨buffer, tail.2.1 buffer bufferMember, shape⟩
        · exact tail.2.2.1 spec rest

#print axioms argument_no_private
#print axioms prepareArgs_buffers

end Validator.Lower.FragmentV1.Simulation.Frames
