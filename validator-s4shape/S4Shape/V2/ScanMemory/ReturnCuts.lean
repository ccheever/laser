import S4Shape.V2.ScanMemory.ReturnBarrier
import S4Shape.Callee.Calls

-- @ref LLP 0002.003#118-s4-the-route — lift substituted calls inside a scope-local return prefix, not only at root halts.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open S4Shape.Callee

theorem resume_aligned_of_return (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (setup : PreparedPair q fn vn P c d) (path : Steps lexerS3 budget c boundary)
    (pending : boundary.todo = .stmt (.ret es) :: rest)
    (scope : ∀ f v, R f v → f.callers = boundary.callers)
    (resume : ResumeData setup writes mutable R) : ResumeAligned setup writes mutable R budget := by
  intro vs t u n k frozen variant exit_
  obtain ⟨resumedF,resumedV,returnedF,returnedV,related⟩ := resume vs t u n k frozen variant exit_
  exact ⟨resumedF,resumedV,returnedF,returnedV,related,
    ControlOrder.prefix_bound_of_return path pending (call_steps setup.frozen frozen returnedF)
      (scope resumedF resumedV related)⟩

theorem call_cut_of_refines_to_return
    (writes : EntryInput → Config → Addr → Prop) (mutable : List Name)
    (refines : S4Shape.Callee.FunctionRefines q fn vn P writes mutable)
    (setup : PreparedPair q fn vn P c d) (path : Steps lexerS3 budget c boundary)
    (pending : boundary.todo = .stmt (.ret es) :: rest)
    (scope : ∀ f v, R f v → f.callers = boundary.callers)
    (resume : ResumeData setup writes mutable R) :
    Nonempty (Cut lexerS3 q setup.entry.av R c d boundary budget) :=
  call_cut_of_refines writes mutable refines setup path
    (resume_aligned_of_return writes mutable setup path pending scope resume)

#print axioms call_cut_of_refines_to_return
end S4Shape.V2.ScanMemory
