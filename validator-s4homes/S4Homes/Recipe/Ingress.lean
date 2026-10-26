import S4Homes.R4.Descriptors
import S4Homes.R4.IngressSyntax
import S4Homes.Recipe.CompilerFacts
import S4Homes.Recipe.Contracts

/-!
[inferred] Reuse the proved homes raw-entry assembly over every option.
Only the EntrySyntax witness remains open for the recipe builder.
The raw-entry assembly drops exactly S3's unconditional HomeStorage
field. All defined scalar cells, descriptors and ABI saves are established by
the actual shorter preparation; undefined homes have no byte/value premise.
-- @ref LLP 0002.003#118-s4-the-route — arbitrary bytes in undefined homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
open R4
set_option Elab.async false

theorem boundary_static (options : LoweringOptions) (p : Program)
    (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler options).compile_with p candidate = .ok image) :
    R4.Static p candidate image := by
  obtain ⟨valid, checked, identity, placement⟩ := (placementSound options).1 _ _ _ compiled
  refine ⟨valid, identity, ?_, placement, (CompilerFacts.compiled_shape p candidate image compiled).2⟩
  rw [identity]
  exact checkerSound options _ _ checked

theorem ingress_of_syntax (options : LoweringOptions) (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler options).compile_with p candidate = .ok image)
    (syntaxRow : Nonempty (R4.EntrySyntax p candidate image))
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    ∃ fuel body, Word.Prefix image a fuel (lift p a raw) body ∧
      S4Homes.StateRel p image a ir body := by
  have h := boundary_static options p candidate image compiled
  obtain ⟨entry⟩ := syntaxRow
  let body := Word.execute (R4.preparationCode entry.homes) (lift p a raw)
  refine ⟨(R4.preparationCode entry.homes).length, body,
    R4.preparation_prefix p candidate image h entry a raw hc he ha, ?_⟩
  apply R4.entry_stateRel_of_private p candidate image h entry a raw ir hc he ha hir
  have bindings := R4.preparation_bindingRel p candidate image h entry a raw ir he ha hir
  have descriptors := R4.preparation_descriptorRel p candidate image h entry a raw ir he ha hir
  have saved := R4.preparation_saves p candidate image h entry a raw ir he ha hir
  obtain ⟨fn,hfn,hname,_⟩ := entryStart_shape p a raw.mem ir hir
  have same : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  exact ⟨⟨entry.ctx.frame, entry.frameMember, entry.frameName.trans hname.symm,
    bindings, descriptors⟩, saved.1, saved.2⟩

#print axioms R4.preparation_bindingRel
#print axioms R4.preparation_descriptorRel
#print axioms R4.preparation_saves
#print axioms R4.entry_stateRel_of_private
#print axioms boundary_static
#print axioms ingress_of_syntax
end Validator.Lower.FragmentV1.S4Homes.Recipe
