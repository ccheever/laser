import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.Locate
import Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume.ControlGhost

/-!
[inferred] Reload first, then reactivate the caller with its original cells.
Result assignments have not yet run; callee result slots remain initialized.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — restore allocated caller registers before assigning destinations.
-/
namespace Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
open Showcase.FragmentV1 Certificate
set_option backward.isDefEq.respectTransparency false

theorem encoded_reload_resume_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : DataRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) (ctx : Context)
    (context : ContextAt p image (resumed ir caller rest) ctx)
    (located : Word.Located image (registerCode ctx.frame true ctx.frame.homes) s) :
    ∃ t, t = Word.execute (registerCode ctx.frame true ctx.frame.homes) s ∧ Word.Segment image s t ∧
      DataRel p image a (resumed ir caller rest) t ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  obtain ⟨ghost, related⟩ := data
  have member := context.2.2.2.2.1
  have function : ctx.frame.function = caller.frame.function := context.2.2.2.2.2.1
  obtain ⟨t, same, segment, memory, init, entry, registers, base, stack, reserved⟩ :=
    encoded_reload p candidate image static a ir s ⟨ghost, related⟩ caller.frame (by simp [callers])
      ctx.frame member function located
  obtain ⟨pc, control⟩ := resumed_control_ghost p candidate image static a ir (withPC s ghost) t
    related caller rest callers
  refine ⟨t, same, segment, ⟨pc, stateRel_pop_void p image a ir (withPC s ghost) (withPC t pc)
    caller rest related callers memory init entry ?_ base stack reserved control⟩, memory, init⟩
  intro layout layoutMember layoutFunction home homeMember r register
  have layoutEq := layout_unique p candidate image static layout ctx.frame layoutMember member
    (layoutFunction.trans function.symm)
  subst layout
  exact registers home homeMember r register

theorem return_resume_to_copies (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : Static p candidate image) (a : EntryInput) (ir next : Config)
    (s : FragmentV1Machine.State) (ready : ReturnReady p image a ir next s) :
    ∃ caller rest values callee ctx before after t,
      ir.callers = caller :: rest ∧ returnValues ir values = .ok (.next next) ∧
      ContextAt p image (resumed ir caller rest) ctx ∧
      callee ∈ image.allocation.frames ∧ callee.function = ir.frame.function ∧
      caller.destinations.length = callee.results.length ∧
      Word.Segment image s t ∧ DataRel p image a (resumed ir caller rest) t ∧
      ResultSlots a callee values t ∧
      image.intentions = before ++ resumeCode ctx callee caller.destinations ++ after ∧
      Word.Located image ((caller.destinations.zip callee.results).flatMap (resultCopyCode ctx callee)) t ∧
      (∀ pair ∈ caller.destinations.zip callee.results,
        contextHome ctx pair.1 = .ok (resumeHome ctx pair.1)) := by
  obtain ⟨caller, rest, values, callee, ctx, before, after, returned, callers, returnedSource,
    context, calleeMember, calleeFunction, arity, _, egress, data, slots, code, _, reloadLocated,
    copiesLocated, lookups⟩ := ready_resume_location p candidate image static a ir next s ready
  obtain ⟨t, same, reload, callerData, memory, init⟩ := encoded_reload_resume_data p candidate image static
    a ir returned data caller rest callers ctx context reloadLocated
  refine ⟨caller, rest, values, callee, ctx, before, after, t, callers, returnedSource,
    context, calleeMember, calleeFunction, arity, egress.trans reload, callerData, ?_, code, ?_, lookups⟩
  · simpa only [ResultSlots, SlotInitialized, memory, init] using slots
  · simpa only [same] using copiesLocated

#print axioms encoded_reload_resume_data
#print axioms return_resume_to_copies
end Validator.Lower.FragmentV1.Simulation.Frames.ReturnResume
