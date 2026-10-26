import S4Homes.R4.Ingress
import S4Homes.R4.Terminal

/-!
[inferred] R4 assembly is independent of Attempt, so Attempt can import this
module without a cycle. Its two predicates are definitionally the row's public
IngressCorrect/TerminalCorrect; only the two terminal sub-rows remain open.
-- @ref LLP 0002.003#115-for-ccheever — retain a proved assembly over explicit sub-rows.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1
set_option Elab.async false

def IngressCorrect (p : Program) (image : Image) : Prop :=
  ∀ (a : EntryInput) (raw : Arm64.State) (ir : Config),
    InputContract p a raw.mem →
    MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (FragmentV1Machine.lift p a raw) →
    FragmentV1Machine.ArtifactEntryFor p image.toArtifact a (FragmentV1Machine.lift p a raw) →
    entryStart p a raw.mem = .ok ir →
    ∃ fuel body, Word.Prefix image a fuel (FragmentV1Machine.lift p a raw) body ∧
      S4Homes.StateRel p image a ir body

def TerminalCorrect (p : Program) (image : Image) : Prop :=
  ∀ a ir final s outcome observation, S4Homes.StateRel p image a ir s →
    step p ir = .halt outcome final → observeResult a ⟨outcome, final⟩ = some observation →
    SafeTransition p a ir.state final.state → MachineCompletion image a s observation

theorem boundary_correct_of_terminal_rows (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (syntaxRow : TerminalSyntaxCorrect p image)
    (expressions : ExpressionCorrect p candidate image) : IngressCorrect p image ∧ TerminalCorrect p image := by
  exact ⟨ingress p candidate image compiled, terminal_of_rows p candidate image compiled syntaxRow expressions⟩

theorem boundary_correct (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (homes : HomeLaws) : IngressCorrect p image ∧ TerminalCorrect p image := by
  exact ⟨ingress p candidate image compiled, terminal p candidate image compiled homes⟩

#print axioms boundary_correct_of_terminal_rows
#print axioms boundary_correct
end Validator.Lower.FragmentV1.S4Homes.R4
