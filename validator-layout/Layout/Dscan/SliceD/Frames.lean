import Layout.Dscan.SliceD.Regions

/-! [inferred] Local safe-step framing preserves both placed images and the
pool ghosts. Equal store footprints preserve fixed-region ghosts.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain code placement after every store.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem placed_exec (image : Artifact) (a : EntryInput) (m : Mem) (initial s : MState)
    (contract : InputContract lexerS3 a m) (entry : ArtifactEntryFor lexerS3 image a initial)
    (snapshot : s.entry = initial.entry) (placed : Placed image.words a.imageBase s.machine.mem)
    (i : Instr) (safe : ∀ event ∈ Lower.accesses i s.machine, AccessAllowed s event) :
    Placed image.words a.imageBase (Word.exec i s).machine.mem := by
  have regions : s.entry.regions = entryRegions lexerS3 a := by rw [snapshot,entry.canonical]; rfl
  have compatible : Word.CompatibleRegions s := by
    rw [Word.CompatibleRegions,regions]
    exact contract.2.2.2.2.2.2.2.1
  have immutable := Word.exec_immutable i s compatible safe
  apply Word.placed_of_memory_frame _ _ _ _ placed
  intro word bound byte small
  apply immutable (SPromote.ShiftedRegions.image a)
  · rw [regions]
    exact SPromote.ShiftedRegions.image_mem lexerS3 a
  · rfl
  · have nowrap := entry.noWrap
    rw [entry.extent] at nowrap
    change a.imageBase.toNat ≤ _ ∧ _ < a.imageBase.toNat+a.imageBytes
    rw [entry.extent,BitVec.add_assoc,←BitVec.ofNat_add,
      coordinate_toNat a.imageBase (4*word+byte) (by omega)]
    constructor <;> omega

theorem written_readonly (i : Instr) (s : MState)
    (compatible : Word.CompatibleRegions s)
    (safe : ∀ event ∈ Lower.accesses i s.machine, AccessAllowed s event)
    (region : Region) (member : region ∈ s.entry.regions) (readonly : region.writable = false)
    (address : Addr) (inside : region.Contains address) : written i s.machine address = false := by
  cases hit : written i s.machine address with
  | false => rfl
  | true =>
    obtain ⟨⟨base,bytes⟩,stored,hitByte⟩ := List.any_eq_true.mp hit
    obtain ⟨byte,small,equal⟩ := List.any_eq_true.mp hitByte
    have outside := Word.write_outside_immutable s compatible base bytes
      (safe _ (Word.store_access i s.machine base bytes stored)) region member readonly address inside
      byte (List.mem_range.mp small)
    exact False.elim (outside (beq_iff_eq.mp equal))

theorem pool_contains (a : EntryInput) (m : Mem) (contract : InputContract lexerS3 a m)
    (base : Addr) (member : thresholdRegion base ∈ entryRegions lexerS3 a)
    (byte : Nat) (bound : byte < 309) : (thresholdRegion base).Contains (base+BitVec.ofNat 64 byte) := by
  have nowrap := (contract.2.2.2.2.2.2.1 _ member).1
  change base.toNat+309 ≤ 2^64 at nowrap
  change base.toNat ≤ _ ∧ _ < base.toNat+309
  rw [coordinate_toNat base byte (by omega)]
  constructor <;> omega

theorem data_ghosts {c : Candidate} {e : Entry c} {p : Pairing e}
    {run : OldExecution p} {typing : Typing run} {k : Nat} {s t : MState}
    (checked : check c = true) (rel : Dscan.Related run typing k s t) (i : Instr)
    (stores : Conformance.stores i s.machine = Conformance.stores i t.machine)
    (oldSafe : ∀ event ∈ Lower.accesses i s.machine, AccessAllowed s event)
    (newSafe : ∀ event ∈ Lower.accesses i t.machine, AccessAllowed t event) :
    (∀ address, FixedByte p.a address → (Word.exec i s).initialized address = (Word.exec i t).initialized address) ∧
    (∀ byte, byte < 309 →
      (Word.exec i s).initialized (p.policy.oldPool+BitVec.ofNat 64 byte) =
      (Word.exec i t).initialized (p.policy.newPool+BitVec.ofNat 64 byte)) := by
  constructor
  · intro address fixed
    simp only [Word.exec,FragmentV1Machine.written,stores,rel.ghosts address fixed]
  · have regions := entry_regions rel
    have pools := paired_pools p checked
    have oldCompat : Word.CompatibleRegions s := by
      rw [Word.CompatibleRegions,regions.1]
      exact p.contract.2.2.2.2.2.2.2.1
    have newCompat : Word.CompatibleRegions t := by
      rw [Word.CompatibleRegions,regions.2]
      exact e.contract.2.2.2.2.2.2.2.1
    intro byte small
    have oldWritten := written_readonly i s oldCompat oldSafe _ (by rw [regions.1]; exact pools.1) rfl
      _ (pool_contains p.a p.memory p.contract _ pools.1 byte small)
    have newWritten := written_readonly i t newCompat newSafe _ (by rw [regions.2]; exact pools.2) rfl
      _ (pool_contains e.a e.memory e.contract _ pools.2 byte small)
    simpa only [Word.exec,oldWritten,newWritten,Bool.or_false] using rel.poolGhosts byte small

#print axioms placed_exec
#print axioms data_ghosts
end Layout.Dscan.SliceD
