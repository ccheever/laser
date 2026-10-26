import S4Shape.Callee.LiteProgram
import Validator.S3.Source

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — transport every canonical entry conjunct, including the ghost snapshot.
namespace S4V2R.Lite
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

abbrev program : Program := S4Shape.Callee.Lite.program

theorem entry_eq : program.entry = lexerS3.entry := rfl
theorem constants_eq : program.constants = lexerS3.constants := rfl
theorem layouts_eq : program.layouts = lexerS3.layouts := rfl

theorem regions_eq (a : EntryInput) : entryRegions program a = entryRegions lexerS3 a := by
  simp only [entryRegions, privateFrameRegion, poolRegions, entry_eq, constants_eq]

theorem buffers_eq (a : EntryInput) : entryBuffers program a = entryBuffers lexerS3 a := by
  simp only [entryBuffers, poolRegions, entry_eq, constants_eq]

theorem initialized_eq (a : EntryInput) : entryInitialized program a = entryInitialized lexerS3 a := by
  funext addr
  simp only [entryInitialized, regions_eq]

theorem input_contract_eq (a : EntryInput) (m : Mem) :
    InputContract program a m = InputContract lexerS3 a m := by
  simp only [InputContract, poolsMatch, entry_eq, regions_eq, constants_eq]

theorem compatible_eq (image : FragmentV1Machine.Artifact) :
    FragmentV1Machine.Compatible image program = FragmentV1Machine.Compatible image lexerS3 := by
  simp only [FragmentV1Machine.Compatible, constants_eq]

theorem lift_eq (a : EntryInput) (s : Arm64.State) :
    FragmentV1Machine.lift program a s = FragmentV1Machine.lift lexerS3 a s := by
  simp only [FragmentV1Machine.lift, initialized_eq, regions_eq]

theorem machine_entry_eq (image : FragmentV1Machine.Artifact) (a : EntryInput) (m : Mem)
    (s : FragmentV1Machine.State) :
    MachineEntry program image.model.mem image.model.initialized image.model.reg a m s =
      MachineEntry lexerS3 image.model.mem image.model.initialized image.model.reg a m s := by
  simp only [MachineEntry, regions_eq, initialized_eq]

theorem artifact_entry_iff (image : FragmentV1Machine.Artifact) (a : EntryInput)
    (s : FragmentV1Machine.State) :
    FragmentV1Machine.ArtifactEntryFor program image a s ↔
      FragmentV1Machine.ArtifactEntryFor lexerS3 image a s := by
  constructor <;> intro h
  · refine { h with compatible := ?_, poolBaseAligned := ?_, frameNoWrap := ?_, canonical := ?_ }
    · rw [← compatible_eq]; exact h.compatible
    · simpa only [constants_eq] using h.poolBaseAligned
    · simpa only [privateFrameRegion, entry_eq] using h.frameNoWrap
    · simpa only [lift_eq] using h.canonical

  · refine { h with compatible := ?_, poolBaseAligned := ?_, frameNoWrap := ?_, canonical := ?_ }
    · rw [compatible_eq]; exact h.compatible
    · simpa only [constants_eq] using h.poolBaseAligned
    · simpa only [privateFrameRegion, entry_eq] using h.frameNoWrap
    · simpa only [lift_eq] using h.canonical

theorem caller_valid_eq (a : EntryInput) (m : Mem) :
    FragmentV1Machine.CallerValid program a m = FragmentV1Machine.CallerValid lexerS3 a m := by
  simp only [FragmentV1Machine.CallerValid, entry_eq, regions_eq]

theorem same_caller_eq (a b : EntryInput) (m n : Mem) :
    FragmentV1Machine.SameCaller program a b m n = FragmentV1Machine.SameCaller lexerS3 a b m n := by
  simp only [FragmentV1Machine.SameCaller, regions_eq]

theorem coverage_of_compatible (image : FragmentV1Machine.Artifact)
    (compatible : FragmentV1Machine.Compatible image lexerS3) :
    FragmentV1Machine.Coverage program image := by
  have cover := FragmentV1Machine.universal_coverage image compatible
  simpa only [FragmentV1Machine.Coverage, caller_valid_eq, same_caller_eq,
    input_contract_eq, machine_entry_eq, artifact_entry_iff, entry_eq] using cover

/-- The frozen execution must start at the same a,m as the variant. Relocating
F's frame or changing public memory would not prove canonical RefinesAt. -/
def SameEntryObservation : Prop :=
  ∀ a m d fuel result observation, InputContract program a m →
    entryStart program a m = .ok d → run program fuel d = result →
    observeResult a result = some observation →
    ∃ c nf rf, entryStart lexerS3 a m = .ok c ∧ run lexerS3 nf c = rf ∧
      observeResult a rf = some observation ∧ AccessSafe lexerS3 a nf c ∧
      ImmutablePreserved lexerS3 a c.state.mem rf.config.state.mem

/-- This theorem uses the canonical Refines, Compatible and ArtifactEntryFor.
The source witness changes, while the exact machine run and every safety/ABI
conjunct are retained. No sibling public refinement relation is introduced. -/
theorem canonical_transport (image : FragmentV1Machine.Artifact)
    (variant : Refines program image) (observations : SameEntryObservation) :
    Refines lexerS3 image := by
  have compatible : FragmentV1Machine.Compatible image lexerS3 := by
    rw [← compatible_eq]; exact variant.2.1
  refine ⟨lexerS3_programContract, compatible, FragmentV1Machine.universal_coverage image compatible, ?_⟩
  intro a m initial hc he ha
  have hcV : InputContract program a m := by rw [input_contract_eq]; exact hc
  have heV : MachineEntry program image.model.mem image.model.initialized image.model.reg a m initial := by
    rw [machine_entry_eq]; exact he
  obtain ⟨d, startV, pointwise, abi⟩ := variant.2.2.2 a m initial hcV heV ((artifact_entry_iff image a initial).mpr ha)
  rcases pointwise with ⟨extent, placed, nv, nk, rv, mk, observation, runV, observedV,
    runM, returnedM, observedM, _safeV, _immutableV, dataSafe, fetched, external_, sp, link, immutableM⟩
  obtain ⟨c, nf, rf, startF, runF, observedF, safeF, immutableF⟩ :=
    observations a m d nv rv observation hcV startV runV observedV
  exact ⟨c, startF, ⟨extent, placed, nf, nk, rf, mk, observation, runF, observedF,
    runM, returnedM, observedM, safeF, immutableF, dataSafe, fetched, external_, sp, link, immutableM⟩, abi⟩

#print axioms artifact_entry_iff
#print axioms canonical_transport
end S4V2R.Lite
