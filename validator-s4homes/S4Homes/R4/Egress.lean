import S4Homes.R4.EntrySyntax
import S4Homes.R4.Observation
import Validator.Lower.FragmentV1.Simulation.Boundary.TerminalEgress

/-!
[observed] Adapted from `validator/Validator/Lower/FragmentV1/Simulation/Boundary/Egress.lean`; S3 source stays unchanged.
[inferred] The compact egress has unchanged words and uses only the saved
link/host slots and defined result slots. Reuse S3's instruction, restoration,
observation and safety lemmas with the weaker S4 relation.
-- @ref LLP 0002.003#118-s4-the-route — terminal completion needs no undefined-home storage law.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

theorem frame_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (x y : FunctionFrame)
    (hx : x ∈ image.allocation.frames) (hy : y ∈ image.allocation.frames)
    (he : x.function = y.function) : x = y := by
  have hn : (image.allocation.frames.map (·.function)).Nodup := by
    rw [h.allocation.1]
    exact validated_function_names p h.valid
  exact Hoare.member_eq_of_key hn hx hy he

theorem egress_completion (p : Program) (image : Image) (a : EntryInput)
    (ir : Config) (s : FragmentV1Machine.State) (results : Fin 3 → Nat)
    (values : Fin 3 → Addr) (o : Observation)
    (hp : ImagePlacement p image) (hr : DataRel p image a ir s) (hcall : ir.callers = [])
    (hv : ∀ j, s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 (results j)) 8 = values j)
    (ho : observeChecked a s.machine.mem s.initialized
      (values 0).toNat (values 1).toNat (values 2).toNat = some o)
    (hlocated : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Located image (egress results (layout.offset+layout.savedLink)) s)
    (hsafe : ∀ layout ∈ image.allocation.frames, layout.function = ir.frame.function →
      Word.Safe (egress results (layout.offset+layout.savedLink)) s) :
    MachineCompletion image a s o := by
  obtain ⟨pc,h⟩ := hr
  have hb : s.machine.x 6 = a.frames := h.frameBase
  have hsaved : SavedLinkRel p image a s [ir.frame] [] := by
    simpa only [hcall, List.map_nil, savedLinks_withPC] using h.savedLinks
  obtain ⟨_, layout, hl, hf, _, hlink⟩ := hsaved
  let code := egress results (layout.offset+layout.savedLink)
  have hloc : Word.Located image code s := hlocated layout hl hf
  have hpres := Word.reserved_execute code s (fun i hi =>
    hp.2.2.2.2.2.2.2.2.2.2.1 i (Word.located_member image code s hloc i hi))
  have link : (Word.execute code s).machine.x 30 = s.entry.machine.x 30 := by
    rw [Word.execute_machine]
    exact (egress_value s.machine results (layout.offset+layout.savedLink) (30,layout.offset+layout.savedLink) (by simp [exitSlots])).trans
      (by simpa only [hb] using hlink)
  have host : ∀ j : Fin 10, (Word.execute code s).machine.x ⟨19+j.val,by omega⟩ =
      s.entry.machine.x ⟨19+j.val,by omega⟩ := by
    intro j
    rw [Word.execute_machine]
    exact (egress_value s.machine results _ _ (exitSlots_host results _ j)).trans
      (by simpa only [hb, withPC_mem, withPC_entry] using (h.savedHost j.val j.isLt).2)
  have habi : ABIFrame s.entry.machine (Word.execute code s).machine :=
    abi_of_restored s _ h.stack h.reserved
      ⟨hpres.1,hpres.2.2.1,hpres.2.2.2.1,hpres.2.2.2.2⟩ link host
  have hpc : (Word.execute code s).machine.pc = s.entry.machine.x 30 := by
    rw [Word.execute_machine]
    exact (egress_link s.machine results _).trans (by simpa only [hb] using hlink)
  exact dataRel_completion_of_located p image a ir s code o hp ⟨pc,h⟩ hloc (hsafe layout hl hf)
    hpc (egress_observation image a s results _ values o hv ho) habi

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

#print axioms frame_unique
#print axioms egress_completion
#print axioms egress_completion_from_results
end Validator.Lower.FragmentV1.S4Homes.R4
