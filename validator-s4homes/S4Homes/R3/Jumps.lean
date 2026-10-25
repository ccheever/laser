import S4Homes.R3.Control.JumpExecution
import Validator.Lower.FragmentV1.Simulation.Statements.ControlSource

/-!
[observed] S3's nearest-loop proof transports when the active function has
non-escaping loop preparations. Successful S4 compilation does not enforce
that syntactic restriction; PreparationObstruction exhibits an accepted
counterexample to deriving it. The remaining row is isolated explicitly.
-- @ref LLP 0002.003#118-s4-the-route — preserve actual nearest-loop routing without assuming a legacy certificate.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3
open Showcase.FragmentV1

def SupportedJumpCase (p : Program) (ir : Config) : Prop :=
  AtStatement JumpStatement ir ∧
    ∀ fn, p.function ir.frame.function = .ok fn →
      Certificate.loopPreparationsSupported fn.body = true

def EscapingPreparationJumpCase (p : Program) (ir : Config) : Prop :=
  AtStatement JumpStatement ir ∧ ∃ fn,
    p.function ir.frame.function = .ok fn ∧
      Certificate.loopPreparationsSupported fn.body = false

theorem jump_steps_supported (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) :
    CaseSteps p image (SupportedJumpCase p) := by
  intro a ir next s related _ selected stepped _
  obtain ⟨⟨statement, rest, selected, todo⟩, supported⟩ := selected
  have choice : ∃ continue_ : Bool, statement = if continue_ then .continueLoop else .breakLoop := by
    cases selected
    · exact ⟨false, rfl⟩
    · exact ⟨true, rfl⟩
  obtain ⟨continue_, rfl⟩ := choice
  obtain ⟨destination, exited, successor⟩ := Simulation.Statements.exit_source p ir next rest continue_
    (by simpa only [← todo] using stepped)
  rw [successor]
  exact Control.jump_entry h related supported continue_ rest destination todo exited

/-- Open only for jumps in an active function with escaping loop preparation.
S4 currently hands inner-loop exit labels to its preparation although source
loopExit skips the pending loopTest. Estimate: 10–20 minutes after the compiler
rejects these preparations, or a separate correction of preparation routing;
there is no justified proof estimate under the unchanged compiler. -/
theorem jump_steps_escaping_preparation (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) :
    CaseSteps p image (EscapingPreparationJumpCase p) := by
  sorry

theorem jump_steps_of_cases (p : Program) (image : Image)
    (supportedRow : CaseSteps p image (SupportedJumpCase p))
    (escapingRow : CaseSteps p image (EscapingPreparationJumpCase p)) :
    JumpSteps p image := by
  classical
  intro a ir next s related nonFrame selected stepped safe
  by_cases supported : ∀ fn, p.function ir.frame.function = .ok fn →
      Certificate.loopPreparationsSupported fn.body = true
  · exact supportedRow a ir next s related nonFrame ⟨selected, supported⟩ stepped safe
  · obtain ⟨fn, lookup, _⟩ := related.frameShape.1
    have unsupported : Certificate.loopPreparationsSupported fn.body = false := by
      apply Bool.eq_false_iff.mpr
      intro yes
      apply supported
      intro actual found
      have equal : actual = fn := Except.ok.inj (found.symm.trans lookup)
      simpa only [equal] using yes
    exact escapingRow a ir next s related nonFrame ⟨selected, fn, lookup, unsupported⟩ stepped safe

theorem jump_steps (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (homes : HomeLaws) :
    JumpSteps p image := by
  exact jump_steps_of_cases p image (jump_steps_supported p candidate image h homes)
    (jump_steps_escaping_preparation p candidate image h homes)

#print axioms jump_steps_supported
#print axioms jump_steps_of_cases
#print axioms jump_steps
end Validator.Lower.FragmentV1.S4Homes.R3
