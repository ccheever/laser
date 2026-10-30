import SShape.Headline

/-! [observed] D0 concerns actual machine bytes and initialized load permission.
-- @ref LLP 0002.003#118-s4-the-route — decision 7 retains the canonical entry contract.
-/
namespace SDscan.Contract
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option Elab.async false
set_option maxHeartbeats 1000000

theorem padding_size : lexerS3.entry.paddingBytes = 64 := rfl
theorem padding_value : lexerS3.entry.paddingByte = 10 := rfl

abbrev sourceRegion := SPromote.ShiftedSourceBytes.region

theorem source_member (a : EntryInput) : sourceRegion a ∈ entryRegions lexerS3 a :=
  SPromote.ShiftedSourceBytes.member a

theorem source_noWrap (a : EntryInput) (memory : Mem)
    (contract : InputContract lexerS3 a memory) : (sourceRegion a).NoWrap :=
  (contract.2.2.2.2.2.2.1 _ (source_member a)).1

theorem machine_byte (image : Image) (a : EntryInput) (memory : Mem)
    (initial : FragmentV1Machine.State) (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 image.machine.mem image.machine.initialized image.machine.reg a memory initial)
    (i : Nat) (bound : i < a.n+64) :
    initial.machine.mem (a.source+BitVec.ofNat 64 i) = memory (a.source+BitVec.ofNat 64 i) :=
  machine.1 _ (source_member a) _
    (Hoare.CoreRules.region_offset_contains _ (source_noWrap a memory contract) i bound)

theorem machine_padding (image : Image) (a : EntryInput) (memory : Mem)
    (initial : FragmentV1Machine.State) (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 image.machine.mem image.machine.initialized image.machine.reg a memory initial)
    (i : Nat) (bound : i < 64) :
    initial.machine.mem (a.source+BitVec.ofNat 64 (a.n+i)) = 10 := by
  rw [machine_byte image a memory initial contract machine (a.n+i) (by omega)]
  exact contract.2.2.2.2.2.1 i bound

theorem source_initialized (image : Image) (a : EntryInput) (memory : Mem)
    (initial : FragmentV1Machine.State) (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 image.machine.mem image.machine.initialized image.machine.reg a memory initial)
    (i : Nat) (bound : i < a.n+64) :
    initial.initialized (a.source+BitVec.ofNat 64 i) = true := by
  have initialized : initial.initialized = entryInitialized lexerS3 a := machine.2.1
  rw [initialized]
  apply List.any_eq_true.mpr
  refine ⟨sourceRegion a,source_member a,?_⟩
  have inside := Hoare.CoreRules.region_offset_contains _ (source_noWrap a memory contract) i bound
  simp only [Bool.and_eq_true, Bool.not_eq_true', decide_eq_true_eq]
  exact ⟨⟨rfl,inside.1⟩,inside.2⟩

/-- [observed] No 16-byte alignment premise occurs in the pinned load contract. -/
theorem source_read (image : Image) (a : EntryInput) (memory : Mem)
    (initial : FragmentV1Machine.State) (contract : InputContract lexerS3 a memory)
    (machine : MachineEntry lexerS3 image.machine.mem image.machine.initialized image.machine.reg a memory initial)
    (entry : ArtifactEntryFor lexerS3 image.toArtifact a initial)
    (offset width : Nat) (positive : 0 < width) (bound : offset+width ≤ a.n+64) :
    FragmentV1Machine.AccessAllowed initial ⟨true,a.source+BitVec.ofNat 64 offset,width⟩ := by
  have nowrap := source_noWrap a memory contract
  have base : (a.source+BitVec.ofNat 64 offset).toNat = a.source.toNat+offset :=
    Lower.add_toNat _ _ (by change a.source.toNat+(a.n+64) ≤ 2^64 at nowrap; omega)
  have regions : initial.entry.regions = entryRegions lexerS3 a := by rw [entry.canonical]; rfl
  refine ⟨?_,sourceRegion a,?_,nowrap,?_,?_,?_⟩
  · change (a.source+BitVec.ofNat 64 offset).toNat+width ≤ 2^64
    rw [base]
    change a.source.toNat+(a.n+64) ≤ 2^64 at nowrap
    omega
  · rw [regions]; exact source_member a
  · change a.source.toNat ≤ (a.source+BitVec.ofNat 64 offset).toNat
    rw [base]; omega
  · change (a.source+BitVec.ofNat 64 offset).toNat+width ≤ a.source.toNat+(a.n+64)
    rw [base]; omega
  · change ∀ i, i < width → initial.initialized ((a.source+BitVec.ofNat 64 offset)+BitVec.ofNat 64 i) = true
    intro i inside
    change initial.initialized ((a.source+BitVec.ofNat 64 offset)+BitVec.ofNat 64 i) = true
    rw [BitVec.add_assoc,←BitVec.ofNat_add]
    exact source_initialized image a memory initial contract machine (offset+i) (by omega)

#print axioms machine_padding
#print axioms source_read
end SDscan.Contract
