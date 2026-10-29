/- [observed] Local source-monitor adaptation of `validator-promote/SPromote/ScopedIngress.lean`. Existing package files remain unchanged. -/
import SClean.Split.Values.Source.EntryScope

/-!
[inferred] The existing actual preparation establishes the complete source
home relation, now retaining its proved public-scope trace.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge strengthened source ingress at arbitrary real target callers.
-/
namespace SClean.Split.Values.Source.ScopedIngress
open SPromote
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open PublicLowering
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem ingress (caller : PublicLowering.Caller) (ir : Config)
    (started : entryStart SInline.inlineProgram caller.sourceInput caller.source.machine.mem = .ok ir) :
    ∃ body, Segment caller caller.source body ∧ Related caller ir body := by
  let raw := ShiftedEntry.raw caller.input caller.initial
  have lifted : lift SInline.inlineProgram caller.sourceInput raw = caller.source := by
    exact SInline.lift_eq caller.sourceInput raw
  have sourceContract := ShiftedContract.input caller.input caller.memory caller.initial caller.contract caller.machine caller.artifact
  have contract : InputContract SInline.inlineProgram caller.sourceInput raw.mem := by
    rw [SInline.input_contract_eq]
    exact sourceContract
  have sourceMachine := ShiftedEntry.machine_entry caller.input caller.memory caller.initial caller.machine
  have sourceArtifact := ShiftedEntry.artifact caller.input caller.initial caller.artifact
  have machine : MachineEntry SInline.inlineProgram SInline.inlineRecipeImage.machine.mem SInline.inlineRecipeImage.machine.initialized
      SInline.inlineRecipeImage.machine.reg caller.sourceInput raw.mem (lift SInline.inlineProgram caller.sourceInput raw) := by
    rw [lifted]
    simpa only [MachineEntry,SInline.regions_eq,SInline.initialized_eq,PublicLowering.Caller.source,PublicLowering.Caller.sourceInput,raw] using sourceMachine
  have artifact : ArtifactEntryFor SInline.inlineProgram SInline.inlineRecipeImage.toArtifact caller.sourceInput
      (lift SInline.inlineProgram caller.sourceInput raw) := by
    rw [lifted]
    exact (SInline.artifact_entry_iff _ _ _).mpr sourceArtifact
  obtain ⟨entry⟩ := S4Homes.Recipe.ingress_syntax SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage SInline.recipe_compiles
  have static := S4Homes.Recipe.boundary_static S4Homes.atomicWide SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage SInline.recipe_compiles
  have prepared : entryStart SInline.inlineProgram caller.sourceInput raw.mem = .ok ir := started
  obtain ⟨rest,code⟩ := entry.instructions
  have located := Word.located_of_linear_prefix SInline.inlineRecipeImage _ rest (lift SInline.inlineProgram caller.sourceInput raw)
    (S4Homes.R4.preparation_linear entry.homes) code (by simpa [entry.entryOffset,lift] using artifact.pc)
  have safe := S4Homes.R4.preparation_safe SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage static entry
    caller.sourceInput raw machine artifact
  have relation : S4Homes.StateRel SInline.inlineProgram SInline.inlineRecipeImage caller.sourceInput ir
      (Word.execute (S4Homes.R4.preparationCode entry.homes) (lift SInline.inlineProgram caller.sourceInput raw)) := by
    apply S4Homes.R4.entry_stateRel_of_private SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage static entry
      caller.sourceInput raw ir contract machine artifact prepared
    have bindings := S4Homes.R4.preparation_bindingRel SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage static entry
      caller.sourceInput raw ir machine artifact prepared
    have descriptors := S4Homes.R4.preparation_descriptorRel SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage static entry
      caller.sourceInput raw ir machine artifact prepared
    have saved := S4Homes.R4.preparation_saves SInline.inlineProgram SInline.inlineAllocation SInline.inlineRecipeImage static entry
      caller.sourceInput raw ir machine artifact prepared
    obtain ⟨fn,lookup,name,_rest⟩ := Simulation.Boundary.entryStart_shape SInline.inlineProgram caller.sourceInput raw.mem ir prepared
    have same : fn = entry.ctx.fn := Except.ok.inj (lookup.symm.trans entry.root)
    subst fn
    exact ⟨⟨entry.ctx.frame,entry.frameMember,entry.frameName.trans name.symm,bindings,descriptors⟩,saved.1,saved.2⟩
  rw [lifted] at located safe relation
  exact ⟨Word.execute (S4Homes.R4.preparationCode entry.homes) caller.source,
    ⟨_,rfl,located,safe,EntryScope.preparation_path entry caller.input.frames caller.input.imageBase caller.source⟩,relation⟩

#print axioms ingress
end SClean.Split.Values.Source.ScopedIngress
