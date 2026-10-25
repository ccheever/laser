import Validator.Lower.FragmentV1.Simulation.Boundary.PublicFrame
import Validator.Lower.FragmentV1.Simulation.Boundary.Slots

/-!
[inferred] Assemble the source shape, encoded execution, public storage,
control, placement and ABI invariants. PrivateEntry lists the remaining local
slot-value obligations explicitly; it is not supplied by public callers.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — isolate the remaining private ingress relation.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

structure PrivateEntry (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (body : FragmentV1Machine.State) : Prop where
  current : ∃ layout ∈ image.allocation.frames, layout.function = ir.frame.function ∧
    BindingRel image a ir body ir.frame layout true ∧ DescriptorRel a ir.frame layout body
  homeStorage : ∀ layout ∈ image.allocation.frames,
    layout.function = ir.frame.function → HomeStorage a layout body
  savedLinks : SavedLinkRel p image a body [ir.frame] []
  savedHost : ∀ (j : Nat) (_hj : j < 10),
    let slot := a.frames + BitVec.ofNat 64 (8*j)
    SlotInitialized body slot ∧ body.machine.mem.readLE slot 8 = body.entry.machine.x ⟨19+j,by omega⟩

theorem entryStart_constants (p : Program) (a : EntryInput) (mem : Mem) (ir : Config)
    (hir : entryStart p a mem = .ok ir) :
    ∀ buffer ∈ ir.frame.buffers, buffer.role = .constant → ∃ region ∈ poolRegions p a,
      buffer.region = region.name ∧ buffer.base = region.base ∧ buffer.length = region.bytes ∧
      buffer.layout = "u8" ∧ buffer.writable = false ∧
      (buffer.name ∈ p.constants.map (·.name) → buffer.name = region.name) := by
  obtain ⟨_,_,_,_,_,hbuffers,_⟩ := entryStart_shape p a mem ir hir
  intro buffer hm role
  rw [hbuffers] at hm
  simp only [entryBuffers,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hm
  rcases hm with (rfl | rfl | rfl | rfl | rfl | rfl) | hm
  all_goals try { cases role }
  obtain ⟨region,hr,rfl⟩ := List.mem_map.mp hm
  exact ⟨region,hr,rfl,rfl,rfl,rfl,rfl,fun _ => rfl⟩

attribute [local irreducible] preparationCode Word.execute

theorem entry_stateRel_of_private (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir)
    (privateValues : PrivateEntry p image a ir
      (Word.execute (preparationCode entry.homes) (lift p a raw))) :
    StateRel p image a ir (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  let body := Word.execute (preparationCode entry.homes) (lift p a raw)
  have hentry : body.entry = (lift p a raw).entry := Word.execute_entry _ _
  have hsnapshot : body.entry.machine = raw := congrArg Snapshot.machine hentry
  have pref := preparation_prefix p candidate image h entry a raw hc he ha
  obtain ⟨fn,hfn,hname,_,_,_,htodo,hcall,_,_,hmem,hinit,_⟩ := entryStart_shape p a raw.mem ir hir
  have hfnEq : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  have publicFacts := preparation_public p candidate image h entry a raw hc he ha
  have complete := entry_completeControl p candidate image h a raw ir entry ha hir
  have reserved := pref.reserved _ (Nat.le_refl _) body.machine pref.raw_run
  have hbase : body.machine.x 6 = a.frames := by
    have hr : ∀ i ∈ preparationCode entry.homes, ReservedInstruction i := by
      intro i hi
      obtain ⟨rest,hcode⟩ := entry.instructions
      apply h.placement.2.2.2.2.2.2.2.2.2.2.1 i
      rw [hcode]
      exact List.mem_append_left rest hi
    exact (Word.reserved_execute _ _ hr).2.1.trans he.2.2.2.2.2.2.2.2
  change StateRel p image a ir body
  refine {
    entryContract := ?_, rawEntry := ?_, artifactEntry := ?_, placed := ?_
    extent := ha.extent, snapshot := ?_, publicMemory := ?_, publicInitialized := ?_
    current := privateValues.current, callers := ?_, control := ?_, completeControl := complete
    suspendedControl := ?_, frameShape := ?_, cellShape := entryStart_cellShape p a raw.mem ir hir
    homeStorage := ?_, activeDistinct := ?_, savedLinks := ?_, savedHost := privateValues.savedHost
    reserved := ?_, constants := ?_, frameBase := hbase, stack := ?_ }
  · simpa only [hsnapshot] using hc
  · simpa only [hsnapshot] using he
  · simpa only [hsnapshot] using ha
  · apply Word.placed_of_memory_frame _ _ _ _ ha.placed
    intro j hj k hk
    have hnowrap : a.imageBase.toNat+4*image.words.length ≤ 2^64 := by
      rw [← ha.extent]
      exact ha.noWrap
    have inside : (Showcase.FragmentV1.Region.mk "$image" .constant a.imageBase a.imageBytes 4 false).Contains
        (a.imageBase+BitVec.ofNat 64 (4*j)+BitVec.ofNat 64 k) := by
      unfold Showcase.FragmentV1.Region.Contains
      rw [BitVec.add_assoc,← BitVec.ofNat_add,Lower.add_toNat _ (4*j+k) (by omega)]
      have hext := ha.extent
      dsimp only
      omega
    exact (publicFacts ⟨"$image",.constant,a.imageBase,a.imageBytes,4,false⟩
      (by simp [entryRegions]) (by change BufferRole.constant ≠ .frames; decide) _ inside).1
  · simpa only [hentry,lift] using (And.intro rfl rfl : a = a ∧ entryRegions p a = entryRegions p a)
  · intro r hr hn addr had
    exact (publicFacts r hr hn addr had).1.trans (congrFun hmem addr).symm
  · intro r hr hn addr had
    exact (publicFacts r hr hn addr had).2.trans (congrFun hinit addr).symm
  · simp only [hcall,List.not_mem_nil,false_implies,implies_true]
  · refine ⟨entry.node,entry.nodeMember,entry.nodeFunction.trans hname.symm,?_,?_⟩
    · simp only [entry.nodeSource,htodo,ControlPoint.matches]
    · obtain ⟨_,_,_,_,node,_,_,_,_,_,hpc⟩ := complete
      -- All entry-control witnesses use the resolved root node's start byte.
      change (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.pc = _
      rw [Word.execute_machine]
      change (Lower.execList (preparationCode entry.homes) raw).pc = _
      rw [linear_pc _ raw (preparation_linear entry.homes)]
      have hp : raw.pc = a.imageBase := by simpa [h.certificate.2.1,lift] using ha.pc
      rw [hp,entry.nodeStart]
  · simp only [hcall,ControlContext.Suspended]
  · exact ⟨entryStart_frameShape p a raw.mem ir h.certificate.2.2.1 hir,by simp [hcall]⟩
  · intro frame hframe layout hl hf
    have heq : frame = ir.frame := by simpa [hcall] using hframe
    subst frame
    exact privateValues.homeStorage layout hl hf
  · simp [hcall]
  · simpa only [hcall,List.map_nil] using privateValues.savedLinks
  · simpa only [hentry,lift] using reserved
  · intro frame hframe buffer hb role
    have heq : frame = ir.frame := by simpa [hcall] using hframe
    subst frame
    exact entryStart_constants p a raw.mem ir hir buffer hb role
  · simpa only [hentry,lift] using pref.stack _ (Nat.le_refl _) body.machine pref.raw_run

#print axioms entryStart_constants
#print axioms entry_stateRel_of_private
end Validator.Lower.FragmentV1.Simulation.Boundary
