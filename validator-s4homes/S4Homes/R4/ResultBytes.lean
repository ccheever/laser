import S4Homes.R4.RootTransport
import Validator.Lower.FragmentV1.Simulation.Boundary.ResultBytes

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/ResultBytes.lean`; S3 source stays unchanged.
[inferred] Compact result stores modify precisely their eight destination
bytes. Their public footprint is proved under the read-only permission view.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — protect public outputs and earlier private slots.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false
attribute [-simp] Lower.exec_memory

theorem private_store_public (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (data : DataRel p image a ir s) (off : Nat)
    (hb : off+8 ≤ p.entry.frameBytes) :
    ∀ r ∈ entryRegions p a, r.role ≠ .frames → ∀ addr, r.Contains addr →
      (Word.execute (compactMemoryAt false .x 0 6 off) s).machine.mem addr = s.machine.mem addr ∧
      (Word.execute (compactMemoryAt false .x 0 6 off) s).initialized addr = s.initialized addr := by
  obtain ⟨pc,relation⟩ := data
  have regions : s.entry.regions = entryRegions p a := relation.snapshot.2
  let code := compactMemoryAt false .x 0 6 off
  let frozen := freezeState s
  have compat : Word.CompatibleRegions frozen := freeze_regions s
    (compatibleRegions p image a ir (withPC s pc) relation)
  have hregion : frameRegion p a ∈ frozen.entry.regions := by
    refine List.mem_map.mpr ⟨frameRegion p a,?_,?_⟩
    · rw [regions]
      simp [frameRegion,privateFrameRegion,entryRegions]
    · simp [freezeRegion,frameRegion]
  have hs : Word.Safe code frozen := compactSlot_safe p a frozen 0 off false
    relation.frameBase hregion relation.artifactEntry.frameNoWrap hb (by simp)
  intro r hr hn addr ha
  have hm : freezeRegion r ∈ frozen.entry.regions := List.mem_map.mpr ⟨r,by rw [regions]; exact hr,rfl⟩
  have hcontains : (freezeRegion r).Contains addr := by
    simpa only [Showcase.FragmentV1.Region.Contains,freeze_base,freeze_bytes] using ha
  have hmem := Word.execute_immutable code frozen compat hs (freezeRegion r) hm (freeze_public r hn) addr hcontains
  have hinit := execute_readonly_initialized code frozen compat hs (freezeRegion r) hm (freeze_public r hn) addr hcontains
  have he := execute_snapshot code s frozen.entry
  change Word.execute code frozen = {Word.execute code s with entry := frozen.entry} at he
  exact ⟨(congrArg (fun t : FragmentV1Machine.State => t.machine.mem addr) he).symm.trans hmem,
    (congrArg (fun t : FragmentV1Machine.State => t.initialized addr) he).symm.trans hinit⟩

#print axioms private_store_public
end Validator.Lower.FragmentV1.S4Homes.R4
