import SDscan.Split.HelperIdent.Safety
import SDscan.SourceWitness

/-! [inferred] Source permission and LF bytes at real safe prefixes follow
from the unchanged canonical entry. No cursor or descriptor fact is assumed.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive prefix context from the actual entry contract.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem available_after (a : EntryInput) (initial : FragmentV1Machine.State)
    (available : SourceAvailable a initial) (code : List Arm64.Instr) :
    SourceAvailable a (Word.execute code initial) := by
  intro offset width positive bound
  obtain ⟨nowrap,region,member,regionWrap,lower,upper,initialized⟩ := available offset width positive bound
  refine ⟨nowrap,region,?_,regionWrap,lower,upper,?_⟩
  · rw [Word.execute_entry]; exact member
  · intro i inside
    exact Word.execute_initialized code initial _ (initialized i inside)

theorem padding_after (image : Image) (a : EntryInput) (memory : Mem) (initial : FragmentV1Machine.State)
    (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 image.machine.mem image.machine.initialized image.machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 image.toArtifact a initial)
    (code : List Arm64.Instr) (safe : Word.Safe code initial) :
    byteAt (Word.execute code initial).machine.mem a.source a.n = 10 := by
  have machineContract := SPromote.ContractMemory.machine a memory initial contract machine
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 image a initial machineContract entry
  have immutable := Word.execute_immutable code initial runtime.compatible safe
  have member : Contract.sourceRegion a ∈ initial.entry.regions := by
    rw [entry.canonical]
    exact Contract.source_member a
  have inside : (Contract.sourceRegion a).Contains (a.source+BitVec.ofNat 64 a.n) :=
    Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap a memory contract) a.n (by change a.n < a.n+64; omega)
  unfold byteAt
  rw [immutable _ member rfl _ inside]
  simpa only [Nat.add_zero] using Contract.machine_padding image a memory initial contract machine 0 (by decide)

theorem input_small (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory) : a.n < 2^64 := by
  have bound := contract.1
  change a.n ≤ 16777214 at bound
  omega

theorem reference_available (run : Run 0) :
    SourceAvailable run.a (Reference.state 0 run.a run.target) := by
  intro offset width positive bound
  exact Contract.source_read (before 0) run.a _ _
    (Reference.admitted 0 run.a run.memory run.target run.contract run.machine run.entry)
    (Reference.machine 0 run.a run.memory run.target run.machine)
    (Reference.artifact 0 run.a run.target run.entry) offset width positive bound

#print axioms padding_after
#print axioms reference_available
end SDscan.Split.HelperIdent
