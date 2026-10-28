import SClean.Split.Memory.Source.SourceStep
import SPromote.TargetLookup

/-!
[observed] Adapted source-only helper from the concurrent sc-clean-safety
lane (local worktree, 2026-10-28). [inferred] Independently checked here for
the memory proof; no other lane row or row proof is imported.

[inferred] The source origin invariant applies to every actual prefix of the
frozen Run, independently of the projected execution and the other rows.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — recover facts about the actual located source path.
-/
namespace SClean.Split.Memory.Source
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem source_instruction (source : FragmentV1Machine.State) (instruction : Arm64.Instr)
    (located : ∃ index, index < SPromote.promotedImage.intentions.length ∧
      SPromote.promotedImage.intentions[index]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index)) :
    ∃ index, index < 8985 ∧ Position.source index = instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*index) := by
  obtain ⟨index,bound,actual,pc⟩ := located
  rw [SPromote.DecodeFacts.instruction_count] at bound
  refine ⟨index,bound,?_,pc⟩
  have lookup := SPromote.TargetLookup.instruction index bound
  change Position.source index = _ at lookup
  rw [actual] at lookup
  exact lookup

theorem source_origins_execute (frame base host : Addr) (source : FragmentV1Machine.State)
    (instructions : List Arm64.Instr)
    (entry : source.entry.input.imageBase = base)
    (nowrap : frame.toNat+25904 ≤ 2^64)
    (origins : SourceOrigins frame base host source)
    (located : Word.Located SPromote.promotedImage instructions source)
    (safe : Word.Safe instructions source)
    (scope : SPromote.AccessClass.Path frame base SPromote.Context.proposal.taken instructions source) :
    SourceOrigins frame base host (Word.execute instructions source) := by
  induction instructions generalizing source with
  | nil => exact origins
  | cons instruction rest ih =>
    obtain ⟨index,bound,actual,pc⟩ := source_instruction source instruction located.1
    rw [entry] at pc
    have next := source_origins_step frame base host source index bound pc nowrap origins
      (actual.symm ▸ safe.1) (actual.symm ▸ scope.1)
    rw [actual] at next
    exact ih (Word.exec instruction source) entry next located.2 safe.2 scope.2

theorem source_prefix_origins (run : Run) (head tail : List Arm64.Instr)
    (split : run.instructions = head++tail) :
    SourceOrigins run.a.frames (BitVec.ofNat 64 run.base) (run.target.machine.x 30)
      (Word.execute head (ReferenceEntry.state run.a run.base run.target)) := by
  have located := run.located
  have safe := run.safe
  have scope := run.scope
  rw [split,Word.located_append] at located
  rw [split,Word.safe_append] at safe
  rw [split,SPromote.AccessClass.append] at scope
  exact source_origins_execute _ _ _ _ head rfl run.entry.frameNoWrap
    (source_origins_initial run) located.1 safe.1 scope.1

end SClean.Split.Memory.Source
