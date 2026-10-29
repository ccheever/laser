import STune.Split.Values.SourceMonitor
import STune.Run
import SClean.Split.Control.Proof
import SClean.Split.Values.PathUnique

/-!
[inferred] The closed cleanup theorem supplies one monitored clean path.
Determinism identifies it with the arbitrary returning path in frozen Run.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge clean-source read provenance without adding a Run premise.
-/
namespace STune.Split.Values.SourceReads
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem transfer (property : EntryInput → List Arm64.Instr → FragmentV1Machine.State → Prop)
    (canonical : ∀ run : CleanRun, property run.a run.cleaned run.target) (run : STune.Run) :
    property run.a run.instructions (Reference.state run.a run.target) := by
  let source := Reference.state run.a run.target
  have entry := Reference.artifact run.a run.target run.entry
  have contract := Reference.admitted run.a run.memory run.target run.contract run.machine run.entry
  have machine := Reference.machine run.a run.memory run.target run.machine
  obtain ⟨clean,argument,_memory,target⟩ := SClean.Split.run_of_entry run.a source.machine.mem source contract machine entry
  have control := SClean.Split.Control.proof clean
  have monitor := canonical clean
  rw [argument,target] at monitor
  rw [target] at control
  have small : 4*SClean.cleanImage.intentions.length < 2^64 := by
    rw [SClean.DecodeFacts.instruction_count]
    decide
  have outside : ∀ index, index < SClean.cleanImage.intentions.length →
      source.entry.input.imageBase+BitVec.ofNat 64 (4*index) ≠ source.entry.machine.x 30 := by
    intro index bound equal
    have code := Word.codePC_index lexerS3 SClean.cleanImage run.a SClean.clean_placement
      entry.aligned (by rw [←entry.extent]; exact entry.noWrap) index bound
    have outside := entry.returnOutside
    change ¬ InsideImage SClean.cleanImage.words run.a.imageBase (source.machine.x 30) at outside
    have entryBase : source.entry.input.imageBase = run.a.imageBase := rfl
    have snapshot : source.entry.machine.x 30 = source.machine.x 30 := rfl
    rw [entryBase,snapshot] at equal
    rw [equal] at code
    exact outside code.2.1
  have returned : (Word.execute clean.cleaned source).machine.pc = source.entry.machine.x 30 := by
    simpa only [SClean.Split.Run.targetFinal,target] using control.2
  have same := SClean.Split.Values.returning_paths_unique SClean.cleanImage (source.entry.machine.x 30)
    run.instructions clean.cleaned source small outside run.located control.1 run.returned returned
  rw [same]
  exact monitor

theorem source_reads (run : STune.Run) : Path run.a run.instructions (Reference.state run.a run.target) :=
  transfer Path clean_reads run

#print axioms transfer
#print axioms source_reads
end STune.Split.Values.SourceReads
