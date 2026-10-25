import Validator.Lower.FragmentV1.Simulation.Boundary.EntryExecution

/-!
[inferred] The prologue is safe with every public region read-only. Execution
does not inspect its ghost snapshot, so this stronger permission view proves
that both public bytes and their initialization bits remain unchanged.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — ingress writes only private frame storage.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

def freezeRegion (r : Showcase.FragmentV1.Region) : Showcase.FragmentV1.Region :=
  if r.role = .frames then r else {r with writable := false}

@[simp] theorem freeze_base (r : Showcase.FragmentV1.Region) : (freezeRegion r).base = r.base := by
  unfold freezeRegion
  split <;> rfl
@[simp] theorem freeze_bytes (r : Showcase.FragmentV1.Region) : (freezeRegion r).bytes = r.bytes := by
  unfold freezeRegion
  split <;> rfl

theorem freeze_readonly (r : Showcase.FragmentV1.Region) (h : r.writable = false) : freezeRegion r = r := by
  unfold freezeRegion
  split
  · rfl
  · rw [← h]

theorem freeze_public (r : Showcase.FragmentV1.Region) (h : r.role ≠ .frames) :
    (freezeRegion r).writable = false := by simp [freezeRegion,h]

theorem freeze_compatible (r t : Showcase.FragmentV1.Region) (h : r.Compatible t) :
    (freezeRegion r).Compatible (freezeRegion t) := by
  rcases h with hd | hi | hi
  · exact Or.inl (by simpa only [Showcase.FragmentV1.Region.Disjoint,freeze_base,freeze_bytes] using hd)
  · have hip := hi
    obtain ⟨_,_,_,hr,ht,_,_⟩ := hi
    rw [freeze_readonly r hr,freeze_readonly t ht]
    exact Or.inr (Or.inl hip)
  · have hip := hi
    obtain ⟨_,_,_,ht,hr,_,_⟩ := hi
    rw [freeze_readonly r hr,freeze_readonly t ht]
    exact Or.inr (Or.inr hip)

def freezeState (s : FragmentV1Machine.State) : FragmentV1Machine.State :=
  {s with entry := {s.entry with regions := s.entry.regions.map freezeRegion}}

theorem freeze_regions (s : FragmentV1Machine.State) (h : Word.CompatibleRegions s) :
    Word.CompatibleRegions (freezeState s) := by
  intro r hr t ht hne
  obtain ⟨originalR,hmr,rfl⟩ := List.mem_map.mp hr
  obtain ⟨originalT,hmt,rfl⟩ := List.mem_map.mp ht
  exact freeze_compatible originalR originalT (h originalR hmr originalT hmt
    (fun he => hne (congrArg freezeRegion he)))

theorem execute_snapshot (code : List Arm64.Instr) (s : FragmentV1Machine.State) (snapshot : Snapshot) :
    Word.execute code {s with entry := snapshot} = {Word.execute code s with entry := snapshot} := by
  induction code generalizing s with
  | nil => rfl
  | cons i code ih =>
    change Word.execute code {Word.exec i s with entry := snapshot} = _
    exact ih (Word.exec i s)

theorem exec_readonly_initialized (i : Arm64.Instr) (s : FragmentV1Machine.State)
    (hc : Word.CompatibleRegions s)
    (hs : ∀ e ∈ Lower.accesses i s.machine, FragmentV1Machine.AccessAllowed s e)
    (r : Showcase.FragmentV1.Region) (hr : r ∈ s.entry.regions) (hw : r.writable = false)
    (addr : Addr) (ha : r.Contains addr) : (Word.exec i s).initialized addr = s.initialized addr := by
  have hwrite : written i s.machine addr = false := by
    cases he : written i s.machine addr with
    | false => rfl
    | true =>
      obtain ⟨base,bytes,hstore,k,hk,heq⟩ := written_iff i s.machine addr |>.mp he
      have access := hs _ (Word.store_access i s.machine base bytes hstore)
      exact False.elim (Word.write_outside_immutable s hc base bytes access r hr hw addr ha k hk heq)
  change (s.initialized addr || written i s.machine addr) = s.initialized addr
  rw [hwrite,Bool.or_false]

theorem execute_readonly_initialized (code : List Arm64.Instr) (s : FragmentV1Machine.State)
    (hc : Word.CompatibleRegions s) (hs : Word.Safe code s)
    (r : Showcase.FragmentV1.Region) (hr : r ∈ s.entry.regions) (hw : r.writable = false)
    (addr : Addr) (ha : r.Contains addr) : (Word.execute code s).initialized addr = s.initialized addr := by
  induction code generalizing s with
  | nil => rfl
  | cons i code ih =>
    exact (ih (Word.exec i s) hc hs.2 hr).trans
      (exec_readonly_initialized i s hc hs.1 r hr hw addr ha)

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
end Validator.Lower.FragmentV1.Simulation.Boundary
