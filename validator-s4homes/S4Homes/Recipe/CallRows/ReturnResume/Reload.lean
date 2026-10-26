import S4Homes.Recipe.CallRows.Contracts
import S4Homes.Recipe.CallRows.ReturnResume.Nodes
import S4Homes.Recipe.CallRows.ReturnResumeRuntime

/-!
[observed] Port of S3 reload/pop composition over the narrowed suspended-register law.
-- @ref LLP 0002.003#118-s4-the-route — reactivate the caller before copying results.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
open R3
open Showcase.FragmentV1 Simulation.Frames
set_option backward.isDefEq.respectTransparency false
theorem encoded_reload_resume_data (p : Program) (candidate : AllocationCandidate) (image : Image)
    (static : CallRows.Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (data : R3.DataRel p image a ir s) (caller : Caller) (rest : List Caller)
    (callers : ir.callers = caller :: rest) (ctx : Context)
    (context : CallRows.ContextAt p image (resumed ir caller rest) ctx)
    (located : Word.Located image (registerCode ctx.frame true ctx.frame.homes) s) :
    ∃ t, t = Word.execute (registerCode ctx.frame true ctx.frame.homes) s ∧ Word.Segment image s t ∧
      R3.DataRel p image a (resumed ir caller rest) t ∧
      t.machine.mem = s.machine.mem ∧ t.initialized = s.initialized := by
  obtain ⟨ghost, related⟩ := data
  have member := context.2.2.2.2.2.1
  have function : ctx.frame.function = caller.frame.function := context.2.2.2.2.2.2.1
  obtain ⟨t, same, segment, memory, init, entry, registers, base, stack, reserved⟩ :=
    encoded_reload p candidate image static a ir s ⟨ghost, related⟩ caller (by simp [callers])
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


#print axioms encoded_reload_resume_data
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume
