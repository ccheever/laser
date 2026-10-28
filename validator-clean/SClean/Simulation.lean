import Validator.Lower.FragmentV1.Paths

/-!
[inferred] Generic finite stuttering simulation. Deleting an instruction may
produce an empty target segment; induction is on the terminating source path.
-- @ref LLP 0002.003#34-producers — compose checked cleanup steps without a one-to-one position assumption.
-/
namespace SClean.Simulation
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def Path (image : Image) (instructions : List Arm64.Instr) (state : FragmentV1Machine.State) : Prop :=
  Word.Located image instructions state ∧ Word.Safe instructions state

structure Certificate (sourceImage targetImage : Image) (Index : Type)
    (related : Index → FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (finished : FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (terminal : FragmentV1Machine.State → Prop) : Prop where
  done : ∀ index source target, related index source target → terminal source → finished source target
  step : ∀ index source target instruction,
    related index source target →
    (∃ pc, pc < sourceImage.intentions.length ∧ sourceImage.intentions[pc]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase+BitVec.ofNat 64 (4*pc)) →
    (∀ access ∈ Lower.accesses instruction source.machine, AccessAllowed source access) →
    ∃ code next, Path targetImage code target ∧ related next (Word.exec instruction source) (Word.execute code target)

/-- The endpoint predicate remains separate from the stronger intermediate
relation. This theorem alone does not supply any concrete certificate. -/
theorem path (sourceImage targetImage : Image) (Index : Type)
    (related : Index → FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (finished : FragmentV1Machine.State → FragmentV1Machine.State → Prop)
    (terminal : FragmentV1Machine.State → Prop)
    (certificate : Certificate sourceImage targetImage Index related finished terminal)
    (instructions : List Arm64.Instr) (source target : FragmentV1Machine.State) (index : Index)
    (initial : related index source target) (sourcePath : Path sourceImage instructions source)
    (completed : terminal (Word.execute instructions source)) :
    ∃ code, Path targetImage code target ∧ finished (Word.execute instructions source) (Word.execute code target) := by
  induction instructions generalizing source target index with
  | nil => exact ⟨[],⟨trivial,trivial⟩,certificate.done index source target initial completed⟩
  | cons instruction tail ih =>
    obtain ⟨chunk,next,prefixPath,nextRelated⟩ := certificate.step index source target instruction initial sourcePath.1.1 sourcePath.2.1
    obtain ⟨suffix,suffixPath,endpoint⟩ := ih (Word.exec instruction source) (Word.execute chunk target) next
      nextRelated ⟨sourcePath.1.2,sourcePath.2.2⟩ completed
    refine ⟨chunk++suffix,⟨(Word.located_append targetImage chunk suffix target).mpr ⟨prefixPath.1,suffixPath.1⟩,
      (Word.safe_append chunk suffix target).mpr ⟨prefixPath.2,suffixPath.2⟩⟩,?_⟩
    rw [Word.execute_append]
    exact endpoint

#print axioms path
end SClean.Simulation
