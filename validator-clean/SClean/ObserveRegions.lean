import SClean.PoolEntry
import SPromote.Observation

/-!
[inferred] Reuse the existing initialized scanner-observation theorem after
extracting exact token/refusal byte agreement from named-region equality.
Image placement and pool addresses are absent from the observable result.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — transport actual initialized observations across relocated IR heaps.
-/
namespace SClean.ObserveRegions
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def machine (a : EntryInput) (s : State) : FragmentV1Machine.State :=
  ⟨{mem := s.mem},s.initialized,⟨{mem := s.mem},a,entryRegions lexerS3 a⟩⟩

theorem checked (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (source target : State) (equal : RegionMemory.EqualOn (RegionMemory.Public lexerS3 a) source target)
    (ntok nref consumed : Nat) (observation : Observation)
    (observed : observeChecked a source.mem source.initialized ntok nref consumed = some observation) :
    observeChecked a target.mem target.initialized ntok nref consumed = some observation := by
  apply SPromote.Observation.checked a (machine a source) (machine a target) ?_ ?_ ntok nref consumed observation observed
  · intro i bound
    let region : Region := ⟨lexerS3.entry.tokens,.tokens,a.tokens,a.tokenCapacity*16,4,true⟩
    have member : region ∈ entryRegions lexerS3 a := by simp [region,entryRegions]
    have nowrap := (contract.2.2.2.2.2.2.1 region member).1
    have inside := RegionMemory.region_range region a.tokens (16*a.tokenCapacity) nowrap (by exact Nat.le_refl _) (by simp [region,Nat.mul_comm]) i bound
    exact equal _ ⟨region,member,(by intro impossible; cases impossible),inside⟩
  · intro i bound
    let region : Region := ⟨lexerS3.entry.refusals,.refusals,a.refusals,240,4,true⟩
    have member : region ∈ entryRegions lexerS3 a := by simp [region,entryRegions]
    have nowrap := (contract.2.2.2.2.2.2.1 region member).1
    have inside := RegionMemory.region_range region a.refusals 240 nowrap (by exact Nat.le_refl _) (by exact Nat.le_refl _) i bound
    exact equal _ ⟨region,member,(by intro impossible; cases impossible),inside⟩

theorem reference (a : EntryInput) (base : Nat) (memory : Mem)
    (contract : InputContract lexerS3 (ReferenceEntry.input a base) memory)
    (source target : State) (equal : RegionMemory.EqualOn (RegionMemory.Public lexerS3 (ReferenceEntry.input a base)) source target)
    (ntok nref consumed : Nat) (observation : Observation)
    (observed : observeChecked (ReferenceEntry.input a base) source.mem source.initialized ntok nref consumed = some observation) :
    observeChecked a target.mem target.initialized ntok nref consumed = some observation :=
  checked (ReferenceEntry.input a base) memory contract source target equal ntok nref consumed observation observed

#print axioms checked
#print axioms reference
end SClean.ObserveRegions
