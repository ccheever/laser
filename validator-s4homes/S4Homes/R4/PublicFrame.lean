import S4Homes.R4.EntryExecution

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/PublicFrame.lean`; S3 source stays unchanged.
[inferred] The prologue is safe with every public region read-only. Execution
does not inspect its ghost snapshot, so this stronger permission view proves
that both public bytes and their initialization bits remain unchanged.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ingress writes only private frame storage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

attribute [local irreducible] Word.execute preparationCode

theorem preparation_public (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw)) :
    ∀ r ∈ entryRegions p a, r.role ≠ .frames → ∀ addr, r.Contains addr →
      (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.mem addr = raw.mem addr ∧
      (Word.execute (preparationCode entry.homes) (lift p a raw)).initialized addr = entryInitialized p a addr := by
  let initial := lift p a raw
  let frozen := freezeState initial
  have compat : Word.CompatibleRegions frozen := freeze_regions initial hc.2.2.2.2.2.2.2.1
  have hregion : frameRegion p a ∈ frozen.entry.regions := by
    refine List.mem_map.mpr ⟨frameRegion p a, ?_, ?_⟩
    · simp [initial,frameRegion,privateFrameRegion,lift,entryRegions]
    · simp [freezeRegion,frameRegion]
  have safe := preparation_safe_from_base p candidate image h entry a frozen
    he.2.2.2.2.2.2.2.2 hregion ha.frameNoWrap
  intro r hr hn addr haddr
  have hmem : freezeRegion r ∈ frozen.entry.regions := List.mem_map.mpr ⟨r,hr,rfl⟩
  have hcontains : (freezeRegion r).Contains addr := by
    simpa only [Showcase.FragmentV1.Region.Contains,freeze_base,freeze_bytes] using haddr
  have hm := Word.execute_immutable (preparationCode entry.homes) frozen compat safe
    (freezeRegion r) hmem (freeze_public r hn) addr hcontains
  have hi := execute_readonly_initialized (preparationCode entry.homes) frozen compat safe
    (freezeRegion r) hmem (freeze_public r hn) addr hcontains
  have hsnapshot := execute_snapshot (preparationCode entry.homes) initial frozen.entry
  change Word.execute (preparationCode entry.homes) frozen =
    {Word.execute (preparationCode entry.homes) initial with entry := frozen.entry} at hsnapshot
  have hmdata := congrArg (fun state : FragmentV1Machine.State => state.machine.mem addr) hsnapshot
  have hidata := congrArg (fun state : FragmentV1Machine.State => state.initialized addr) hsnapshot
  exact ⟨hmdata.symm.trans hm,hidata.symm.trans hi⟩

#print axioms execute_readonly_initialized
#print axioms preparation_public
end Validator.Lower.FragmentV1.S4Homes.R4
