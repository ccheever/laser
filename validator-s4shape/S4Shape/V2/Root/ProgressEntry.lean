import S4Shape.V2.Program
import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySource

/-!
[observed] Successful V2 entry preparation selects the actual root body.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the repaired progress premise from canonical source ingress.
-/
namespace S4Shape.V2.RootProgress
open Validator Showcase.FragmentV1

/-- FrameReady constrains frame metadata, not the task list. -/
def Started (d : Config) : Prop := d.todo = [.stmt shapeRoot.body]

/-- Importable by shared composition without importing the replay assembly. -/
theorem started_of_entry (a : EntryInput) (m : Mem) (d : Config)
    (start : entryStart shapeProgram a m = .ok d) : Started d ∧ d.callers = [] := by
  obtain ⟨fn,lookup,_name,_locals,_results,_buffers,todo,callers,_rest⟩ :=
    Validator.Lower.FragmentV1.Simulation.Boundary.entryStart_shape shapeProgram a m d start
  have name : shapeProgram.entry.function = "lex_spans" := by rw [entry_eq]; rfl
  rw [name,root_exact] at lookup
  cases Except.ok.inj lookup
  exact ⟨todo,callers⟩

#print axioms started_of_entry
end S4Shape.V2.RootProgress
