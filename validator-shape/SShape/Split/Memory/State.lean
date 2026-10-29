import SShape.Split.Rows
import STune.Split.Memory.Bytes
import SClean.Split.Memory.Invariant

/-!
[inferred] The memory projection starts with equality on every caller byte,
including private frames. This uses the same entry input and fixed image
extent; it does not require a new source placement or any other shape row.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain complete output tails and their initialized ghosts.
-/
namespace SShape.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

abbrev EqualOn := SPromote.MemoryFrame.EqualOn
abbrev Ordinary := SClean.MachineMemory.Ordinary
abbrev Visible := SClean.MachineMemory.Visible
abbrev OutsideLinks := STune.Split.Memory.OutsideLinks
abbrev link_bounds := STune.Split.Memory.link_bounds

theorem ordinary_entry (run : Run) :
    EqualOn (Ordinary run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  obtain ⟨region,member,inside⟩ := member
  refine ⟨Reference.preserve run.a run.memory run.target run.contract run.entry region member address inside,?_⟩
  change entryInitialized lexerS3 run.a address = run.target.initialized address
  exact congrFun run.machine.2.1.symm address

theorem visible_entry (run : Run) :
    EqualOn (Visible run.a) (Reference.state run.a run.target) run.target := by
  intro address member
  obtain ⟨region,member,_role,inside⟩ := member
  exact ordinary_entry run address ⟨region,member,inside⟩

theorem output_of_visible (run : Run) (source target : FragmentV1Machine.State)
    (equal : EqualOn (Visible run.a) source target) : Endpoint.OutputMemory run.a source target := by
  exact ⟨fun i bound => equal _ (SClean.Split.Memory.token_visible run.a run.memory run.contract i bound),
    fun i bound => equal _ (SClean.Split.Memory.refusal_visible run.a run.memory run.contract i bound)⟩

theorem initial_output (run : Run) :
    Endpoint.OutputMemory run.a (Reference.state run.a run.target) run.target :=
  output_of_visible run _ _ (visible_entry run)

theorem source_entry (run : Run) (instructions : List Arm64.Instr) :
    (Word.execute instructions (Reference.state run.a run.target)).entry.input = run.a := by
  rw [Word.execute_entry]
  rfl

theorem target_entry (run : Run) (instructions : List Arm64.Instr) :
    (Word.execute instructions run.target).entry.input = run.a := by
  rw [Word.execute_entry,run.entry.canonical]
  rfl

#print axioms ordinary_entry
#print axioms initial_output
end SShape.Split.Memory
