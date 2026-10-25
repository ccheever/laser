import Validator.Lower.FragmentV1.Simulation.Boundary.RootTransport

/-!
[inferred] Compact result stores modify precisely their eight destination
bytes. Their public footprint is proved under the read-only permission view.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — protect public outputs and earlier private slots.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false
attribute [-simp] Lower.exec_memory

theorem compactAddress_no_writes (base : Fin 31) (off : Nat) :
    ∀ i ∈ compactAddress 17 base off, ∀ state addr, written i state addr = false := by
  unfold compactAddress compactConstant widePart
  split <;> split <;> split
  all_goals
    intro i hi state addr
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hi
    repeat' first
      | (rcases hi with hi | hi)
      | (subst i; simp [written,Arm64.Conformance.stores,Recipe.add])
  all_goals simp [written,Arm64.Conformance.stores,Recipe.add]

theorem compactStore_byte_frame (s : FragmentV1Machine.State) (off : Nat) (addr : Addr)
    (hne : ∀ j, j < 8 → addr ≠ s.machine.x 6+BitVec.ofNat 64 off+BitVec.ofNat 64 j) :
    (Word.execute (compactMemoryAt false .x 0 6 off) s).machine.mem addr = s.machine.mem addr ∧
    (Word.execute (compactMemoryAt false .x 0 6 off) s).initialized addr = s.initialized addr := by
  constructor
  · rw [Word.execute_machine,compactMemoryAt_store _ .x 0 6 off (by decide) (by decide) (by decide)]
    exact Showcase.writeLE_frame _ _ _ 8 _ hne
  · unfold compactMemoryAt
    split
    · change (Word.exec (.memory false .x 0 6 (.offset (BitVec.ofNat 64 off))) s).initialized addr = _
      apply exec_initialized_outside
      intro base bytes hm k hk
      have he : base = s.machine.x 6+BitVec.ofNat 64 off ∧ bytes = 8 := by
        simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,read_reg,Arm64.Size.bytes] using hm
      obtain ⟨rfl,rfl⟩ := he
      exact hne k hk
    · rw [Word.execute_append]
      let middle := Word.execute (compactAddress 17 6 off) s
      have ha : middle.machine.x 17 = s.machine.x 6+BitVec.ofNat 64 off := by
        rw [Word.execute_machine]
        exact compactAddress_value s.machine 17 6 off (by decide)
      have hi : middle.initialized = s.initialized := initialized_of_no_writes _ s (compactAddress_no_writes 6 off)
      have hh : (Word.exec (.memory false .x 0 17 (.offset 0)) middle).initialized addr = middle.initialized addr := by
        apply exec_initialized_outside
        intro base bytes hm k hk
        have he : base = s.machine.x 6+BitVec.ofNat 64 off ∧ bytes = 8 := by
          simpa [Arm64.Conformance.stores,Arm64.address,Arm64.State.readX,read_reg,Arm64.Size.bytes,ha] using hm
        obtain ⟨rfl,rfl⟩ := he
        exact hne k hk
      exact hh.trans (congrFun hi addr)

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
    (Word.compatibleRegions_of_stateRel p image a ir (withPC s pc) relation)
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

#print axioms compactStore_byte_frame
#print axioms private_store_public
end Validator.Lower.FragmentV1.Simulation.Boundary
