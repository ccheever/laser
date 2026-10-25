import Validator.Lower.FragmentV1.Simulation.Boundary.EntryBindings

/-!
[inferred] Assemble entry from the proved source, control, storage and ABI
facts. Descriptors.lean supplies the descriptor premise over the actual
executed prologue; public callers supply only the raw entry assumptions.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — assemble established ingress facts at the raw boundary.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem validated_function_names (p : Program) (h : p.validate = .ok ()) :
    (p.functions.map (·.name)).Nodup := by
  cases hn : distinct (p.functions.map (·.name)) with
  | false => simp [Program.validate,hn,bind,Except.bind] at h
  | true => exact Hoare.distinct_nodup hn

theorem frame_unique (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (x y : FunctionFrame)
    (hx : x ∈ image.allocation.frames) (hy : y ∈ image.allocation.frames)
    (he : x.function = y.function) : x = y := by
  have hn : (image.allocation.frames.map (·.function)).Nodup := by
    rw [h.allocation.1]
    exact validated_function_names p h.valid
  exact Hoare.member_eq_of_key hn hx hy he

attribute [local irreducible] preparationCode Word.execute

theorem entry_stateRel_of_descriptors (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (entry : EntrySyntax p candidate image)
    (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (hc : InputContract p a raw.mem)
    (he : MachineEntry p image.machine.mem image.machine.initialized image.machine.reg
      a raw.mem (lift p a raw))
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir)
    (descriptors : DescriptorRel a ir.frame entry.ctx.frame
      (Word.execute (preparationCode entry.homes) (lift p a raw))) :
    StateRel p image a ir (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  obtain ⟨fn,hfn,hname,_⟩ := entryStart_shape p a raw.mem ir hir
  have same : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  have saved := preparation_saves p candidate image h entry a raw ir he ha hir
  have bindings := preparation_bindingRel p candidate image h entry a raw ir he ha hir
  have storage := preparation_homeStorage p candidate image h entry a raw ir he ha hir
  apply entry_stateRel_of_private p candidate image h entry a raw ir hc he ha hir
  refine ⟨⟨entry.ctx.frame,entry.frameMember,entry.frameName.trans hname.symm,bindings,descriptors⟩,
    ?_,saved.1,saved.2⟩
  intro frame hm hf
  have eqFrame : frame = entry.ctx.frame := frame_unique p candidate image h frame entry.ctx.frame hm entry.frameMember
    (hf.trans (hname.trans entry.frameName.symm))
  subst frame
  exact storage

#print axioms frame_unique
#print axioms entry_stateRel_of_descriptors
end Validator.Lower.FragmentV1.Simulation.Boundary
