import Validator.Lower.FragmentV1.Simulation.Frames.CallEntry.DescriptorInheritance
import Validator.Lower.FragmentV1.Simulation.Expressions.LengthInputs

/-!
[inferred] Renaming immutable buffers into formal descriptors preserves
their pool extent and read-only mode. Validated descriptor/pool name
disjointness discharges the remaining implicit-pool name condition.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — retain pool provenance through explicit and implicit buffer forwarding.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
open Showcase.FragmentV1 Certificate
open Showcase.FragmentV1.Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false

def PoolBuffer (p : Program) (a : EntryInput) (buffer : Buffer) : Prop :=
  ∃ region ∈ poolRegions p a, buffer.region = region.name ∧ buffer.base = region.base ∧
    buffer.length = region.bytes ∧ buffer.layout = "u8" ∧ buffer.writable = false ∧
    (buffer.name ∈ p.constants.map (·.name) → buffer.name = region.name)

theorem formal_not_pool (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (ir : Config) (fn : Function) (lookup : p.function fn.name = .ok fn)
    (spec : BufferParam) (member : Param.buffer spec ∈ fn.params) : spec.name ∉ p.constants.map (·.name) := by
  let ghost : Config := {ir with frame := {ir.frame with function := fn.name}}
  obtain ⟨ctx, context⟩ := lookup_context static ghost fn lookup
  have fnEq : ctx.fn = fn := Except.ok.inj (context.2.2.1.symm.trans lookup)
  have checked := (static.allocation.2.2.1 ctx.frame context.2.2.2.2.1).2.2.2.2.2.2.2.1 ctx.fn
    (Expressions.context_function_member p image ghost ctx context)
    (context.2.2.2.1.trans context.2.2.2.2.2.1.symm)
  have descriptor : spec.name ∈ ctx.frame.descriptors.map (·.name) := by
    rw [checked.2.1, fnEq]
    exact List.mem_filterMap.mpr ⟨.buffer spec, member, rfl⟩
  have unique := List.nodup_append.mp (Expressions.context_buffer_names p candidate image static ghost ctx context)
  intro pool
  exact unique.2.2 spec.name descriptor spec.name pool rfl

theorem argument_pools (p : Program) (a : EntryInput) (caller : Frame) (before after : Prepared)
    (param : Param) (arg : CallArg) (run : prepareArg caller before param arg = .ok after)
    (callerPools : ∀ buffer ∈ caller.buffers, buffer.role = .constant → PoolBuffer p a buffer)
    (beforePools : ∀ buffer ∈ before.callee.buffers, buffer.role = .constant → PoolBuffer p a buffer)
    (formal : ∀ spec, param = .buffer spec → spec.name ∉ p.constants.map (·.name)) :
    ∀ buffer ∈ after.callee.buffers, buffer.role = .constant → PoolBuffer p a buffer := by
  cases argumentTransfer caller before after param arg run with
  | value => exact beforePools
  | inout => exact beforePools
  | buffer spec actual buffer found layout writable unreserved unshared unsupplied =>
    intro output om constant
    rcases List.mem_append.mp om with older | new
    · exact beforePools output older constant
    · have same := List.mem_singleton.mp new
      subst output
      obtain ⟨region, rm, regionName, base, length, layout, readOnly, poolName⟩ :=
        callerPools buffer (buffer_member found) constant
      have formalReadOnly : spec.writable = false := by
        cases write : spec.writable with
        | false => rfl
        | true => have impossible := writable write; rw [readOnly] at impossible; cases impossible
      exact ⟨region, rm, regionName, base, length, layout, formalReadOnly,
        fun collision => False.elim (formal spec rfl collision)⟩

theorem arguments_pools (p : Program) (a : EntryInput) (caller : Frame) (before after : Prepared)
    (params : List Param) (args : List CallArg) (run : prepareArgs caller before params args = .ok after)
    (callerPools : ∀ buffer ∈ caller.buffers, buffer.role = .constant → PoolBuffer p a buffer)
    (beforePools : ∀ buffer ∈ before.callee.buffers, buffer.role = .constant → PoolBuffer p a buffer)
    (formals : ∀ spec, Param.buffer spec ∈ params → spec.name ∉ p.constants.map (·.name)) :
    ∀ buffer ∈ after.callee.buffers, buffer.role = .constant → PoolBuffer p a buffer := by
  induction params generalizing before args with
  | nil =>
    cases args with
    | nil => cases run; exact beforePools
    | cons arg args => simp [prepareArgs] at run
  | cons param params ih =>
    cases args with
    | nil => simp [prepareArgs] at run
    | cons arg args =>
      cases first : prepareArg caller before param arg with
      | error message => simp [prepareArgs, first, bind, Except.bind] at run
      | ok middle =>
        have rest : prepareArgs caller middle params args = .ok after := by
          simpa only [prepareArgs, first, bind, Except.bind] using run
        exact ih middle args rest
          (argument_pools p a caller before middle param arg first callerPools beforePools
            (fun spec same => formals spec (by simp [same])))
          (fun spec hm => formals spec (List.mem_cons_of_mem _ hm))

theorem call_pools (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (related : StateRel p image a ir s)
    (destinations : List Name) (name : Name) (args : List CallArg) (tail : List Task)
    (preparedCall : prepareCall p {ir with todo := tail} destinations name args = .ok next) :
    ∀ frame ∈ next.frame :: next.callers.map (·.frame), ∀ buffer ∈ frame.buffers,
      buffer.role = .constant → PoolBuffer p a buffer := by
  obtain ⟨fn, frame, state, prepared, lookup, allocated, arguments, nextEq⟩ :=
    prepareCall_effect p {ir with todo := tail} next destinations name args preparedCall
  have selfLookup : p.function fn.name = .ok fn := by rw [(lookup_function lookup).2]; exact lookup
  have callerPools := related.constants ir.frame (by simp)
  have empty := (allocateFrame_effect fn ir.state frame state allocated).2.2.1
  have preparedPools := arguments_pools p a ir.frame {callee := frame, state} prepared fn.params args arguments callerPools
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
end Validator.Lower.FragmentV1.Simulation.Frames.CallEntry
