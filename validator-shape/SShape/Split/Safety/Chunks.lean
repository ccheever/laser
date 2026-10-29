import SShape.Split.Safety.MacroInterface
import SShape.Split.Safety.Prefix
import SShape.Split.Safety.BoundaryPins

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose a guarded source-prefix cut for the five fused regions.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def ChunkSound (first : Nat) : Prop :=
  ∀ run : Run, ∀ source target : FragmentV1Machine.State, ∀ instructions : List Instr,
    Related run first source target → Word.Located STune.tunedImage instructions source →
    Word.Safe instructions source → Monitor.Path run.a instructions source →
    (Word.execute instructions source).machine.pc = run.target.entry.machine.x 30 →
    ∃ last, ∃ oldCode newCode rest : List Instr,
      last < 4419 ∧ Local.boundary last = true ∧ oldCode ≠ [] ∧ instructions = oldCode++rest ∧
      project oldCode source = newCode ∧ Word.Safe newCode target ∧
      Related run last (Word.execute oldCode source) (Word.execute newCode target)

theorem macro_chunk (first last : Nat) (sound : MacroSound first last)
    (bound : last < 4419) (boundary : Local.boundary last = true) : ChunkSound first := by
  intro run source target instructions related located _safe _monitor returned
  obtain ⟨oldCode,newCode,nonempty,oldLocated,emitted,newSafe,after⟩ := sound run source target related
  have outside : ∀ i, i < STune.tunedImage.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*i) ≠ run.target.entry.machine.x 30 := by
    intro i within
    rw [related.heap.sourceEntry]
    exact source_outside run i within
  obtain ⟨rest,equal⟩ := located_prefix STune.tunedImage (run.target.entry.machine.x 30) oldCode instructions source
    (by rw [STune.DecodeFacts.instruction_count]; decide) outside oldLocated located returned
  exact ⟨last,oldCode,newCode,rest,bound,boundary,nonempty,equal,emitted,newSafe,after⟩

end SShape.Split.Safety
