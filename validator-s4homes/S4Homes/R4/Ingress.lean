import S4Homes.R4.Descriptors
import S4Homes.R4.IngressSyntax

/-!
[inferred] The raw-entry assembly drops exactly S3's unconditional HomeStorage
field. All defined scalar cells, descriptors and ABI saves are established by
the actual shorter preparation; undefined homes have no byte/value premise.
-- @ref LLP 0002.003#118-s4-the-route — arbitrary bytes in undefined homes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1 FragmentV1Machine Recipe
open Simulation.Boundary
set_option Elab.async false

theorem ingress (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    ∃ fuel body, Word.Prefix image a fuel (lift p a raw) body ∧
      S4Homes.StateRel p image a ir body := by
  have h := static_of_compiled p candidate image compiled
  obtain ⟨entry⟩ := ingress_syntax p candidate image compiled
  let body := Word.execute (preparationCode entry.homes) (lift p a raw)
  refine ⟨(preparationCode entry.homes).length, body,
    preparation_prefix p candidate image h entry a raw hc he ha, ?_⟩
  apply entry_stateRel_of_private p candidate image h entry a raw ir hc he ha hir
  have bindings := preparation_bindingRel p candidate image h entry a raw ir he ha hir
  have descriptors := preparation_descriptorRel p candidate image h entry a raw ir he ha hir
  have saved := preparation_saves p candidate image h entry a raw ir he ha hir
  obtain ⟨fn,hfn,hname,_⟩ := entryStart_shape p a raw.mem ir hir
  have same : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  exact ⟨⟨entry.ctx.frame, entry.frameMember, entry.frameName.trans hname.symm,
    bindings, descriptors⟩, saved.1, saved.2⟩

#print axioms preparation_bindingRel
#print axioms preparation_descriptorRel
#print axioms preparation_saves
#print axioms entry_stateRel_of_private
#print axioms ingress
end Validator.Lower.FragmentV1.S4Homes.R4
