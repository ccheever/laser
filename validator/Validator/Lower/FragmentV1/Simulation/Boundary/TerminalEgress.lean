import Validator.Lower.FragmentV1.Simulation.Boundary.Descriptors
import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnSource

/-!
[inferred] Once the three return values have been copied into initialized
result slots, compact root egress derives access safety from StateRel's saved
host/link invariants and checked allocation bounds.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — reduce terminal handoff to result preparation and actual egress location.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem terminal_context (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : StateRel p image a ir s) (hc : ir.callers = []) :
    ∃ ctx, ContextAt p image ir ctx := by
  obtain ⟨entry⟩ := static_entry_syntax p candidate image h
  have root := terminal_root p image a ir s relation hc
  refine ⟨entry.ctx,entry.program,entry.allocation.trans h.allocationIdentity.symm,?_,?_,
    entry.frameMember,?_,entry.types,entry.locations⟩
  · rw [root]
    exact entry.root
  · exact entry.rootName.trans root.symm
  · exact entry.frameName.trans (entry.rootName.trans root.symm)

theorem terminal_node (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (relation : StateRel p image a ir s)
    (es : List Expr) (rest : List Task) (htodo : ir.todo = .stmt (.ret es)::rest) :
    ∃ node ∈ image.nodes, node.function = ir.frame.function ∧ node.source = .statement (.ret es) ∧
      s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte := by
  obtain ⟨node,hm,hfn,hsource,hpc⟩ := relation.control
  have hmatch : node.source.matches (.stmt (.ret es)::rest) := by rw [← htodo]; exact hsource
  have source : node.source = .statement (.ret es) := by
    cases he : node.source with
    | statement stmt =>
      have hs : stmt = .ret es := by simpa only [he,ControlPoint.matches] using hmatch
      exact congrArg ControlPoint.statement hs
    | _ => simp only [he,ControlPoint.matches] at hmatch
  exact ⟨node,hm,hfn,source,hpc⟩

theorem egress_safe (p : Program) (a : EntryInput) (s : FragmentV1Machine.State)
    (results : Fin 3 → Nat) (link : Nat) (hb : s.machine.x 6 = a.frames)
    (hm : frameRegion p a ∈ s.entry.regions) (hn : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (bounds : ∀ slot ∈ exitSlots results link, slot.2+8 ≤ p.entry.frameBytes)
    (initialized : ∀ slot ∈ exitSlots results link, SlotInitialized s (a.frames+BitVec.ofNat 64 slot.2)) :
    Word.Safe (egress results link) s := by
  rw [egress]
  apply (Word.safe_append _ _ s).mpr
  refine ⟨reload_safe p a _ s hb hm hn (fun slot hs => (exitSlots_no_scratch results link slot hs).1)
    bounds initialized,?_⟩
  simp only [Word.Safe,Lower.accesses,List.not_mem_nil,false_implies,implies_true,and_self]

theorem egress_completion_from_results (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (results : Fin 3 → Nat) (values : Fin 3 → Addr) (o : Observation)
    (data : DataRel p image a ir s) (hc : ir.callers = [])
    (bounds : ∀ j, results j+8 ≤ p.entry.frameBytes)
    (initialized : ∀ j, SlotInitialized s (a.frames+BitVec.ofNat 64 (results j)))
    (value : ∀ j, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (results j)) 8 = values j)
    (observed : observeChecked a s.machine.mem s.initialized
      (values 0).toNat (values 1).toNat (values 2).toNat = some o)
    (located : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Located image (egress results (layout.offset+layout.savedLink)) s) :
    MachineCompletion image a s o := by
  obtain ⟨pc,relation⟩ := data
  have saves : SavedLinkRel p image a s [ir.frame] [] := by
    simpa only [hc,List.map_nil,savedLinks_withPC] using relation.savedLinks
  obtain ⟨_,savedLayout,hsaved,hfunction,hlink,_⟩ := saves
  have hregion : frameRegion p a ∈ s.entry.regions := by
    have regions : s.entry.regions = entryRegions p a := relation.snapshot.2
    rw [regions]
    simp [frameRegion,privateFrameRegion,entryRegions]
  apply egress_completion p image a ir s results values o h.placement ⟨pc,relation⟩ hc value observed located
  intro layout hl hf
  have same : layout = savedLayout := frame_unique p candidate image h layout savedLayout hl hsaved (hf.trans hfunction.symm)
  subst layout
  obtain ⟨h80,_,_,hbound,_,hslots,_⟩ := h.allocation.2.2.1 savedLayout hsaved
  have linkBound : savedLayout.offset+savedLayout.savedLink+8 ≤ p.entry.frameBytes := by
    have hb := (hslots savedLayout.savedLink (by simp [FunctionFrame.slots])).2
    omega
  apply egress_safe p a s results (savedLayout.offset+savedLayout.savedLink)
    relation.frameBase hregion relation.artifactEntry.frameNoWrap
  · intro slot hm
    simp only [exitSlots,List.mem_append,List.mem_cons,List.not_mem_nil,or_false,List.mem_singleton] at hm
    rcases hm with ((rfl | rfl | rfl) | hm) | rfl
    · exact bounds 0
    · exact bounds 1
    · exact bounds 2
    · obtain ⟨j,_,rfl⟩ := List.mem_map.mp hm
      have := j.isLt
      change 8*j.val+8 ≤ p.entry.frameBytes
      omega
    · exact linkBound
  · intro slot hm
    simp only [exitSlots,List.mem_append,List.mem_cons,List.not_mem_nil,or_false,List.mem_singleton] at hm
    rcases hm with ((rfl | rfl | rfl) | hm) | rfl
    · exact initialized 0
    · exact initialized 1
    · exact initialized 2
    · obtain ⟨j,_,rfl⟩ := List.mem_map.mp hm
      simpa only [SlotInitialized,withPC_initialized] using (relation.savedHost j.val j.isLt).1
    · exact hlink

#print axioms terminal_node
#print axioms terminal_context
#print axioms egress_completion_from_results
end Validator.Lower.FragmentV1.Simulation.Boundary
