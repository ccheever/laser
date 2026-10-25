import Validator.Lower.FragmentV1.Simulation.Boundary.EntrySyntax
import Validator.Lower.FragmentV1.Simulation.Boundary.EntryValues

/-!
[inferred] The encoded prologue's actual instruction semantics reaches the
complete source entry node. Only data safety and the physical slot relation
remain to establish StateRel; the PC and source continuation are derived here.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive body control after executing raw ingress.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option Elab.async false

theorem reload_linear (slots : List RegisterSlot) : linear (reload slots) = true := by
  induction slots with
  | nil => rfl
  | cons slot slots ih =>
    simp only [reload_cons, linear_append, compactMemoryAt_linear, ih, Bool.and_self]

theorem preparation_linear {ctx : Certificate.Context} (homes : EntryHomes ctx) :
    linear (preparationCode homes) = true := by
  simp only [preparationCode, EntryHomes.ingressCode, linear_append, capture_linear,
    DescriptorInit.code_linear, compactConstant_linear, DescriptorInit.Op.linear, reload_linear,
    Bool.and_self]

theorem entry_completeControl (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (raw : Arm64.State) (ir : Config)
    (entry : EntrySyntax p candidate image)
    (ha : ArtifactEntryFor p image.toArtifact a (lift p a raw))
    (hir : entryStart p a raw.mem = .ok ir) :
    ControlContext.Current p image a ir
      (Word.execute (preparationCode entry.homes) (lift p a raw)) := by
  obtain ⟨fn,hfn,hname,_,_,_,htodo,_,_⟩ := entryStart_shape p a raw.mem ir hir
  have he : fn = entry.ctx.fn := Except.ok.inj (hfn.symm.trans entry.root)
  subst fn
  have hfunction : p.function ir.frame.function = .ok entry.ctx.fn := by
    rw [hname,entry.rootName]
    exact entry.root
  have hpc : (Word.execute (preparationCode entry.homes) (lift p a raw)).machine.pc =
      a.imageBase+BitVec.ofNat 64 entry.node.code.startByte := by
    rw [Word.execute_machine]
    change (Lower.execList (preparationCode entry.homes) raw).pc = _
    rw [linear_pc _ raw (preparation_linear entry.homes)]
    have entryOffset := h.certificate.2.1
    have hrawpc : raw.pc = a.imageBase := by simpa [entryOffset,lift] using ha.pc
    rw [hrawpc,entry.nodeStart]
  let source : ControlContext.Node := ⟨[],.statement entry.ctx.fn.body,[]⟩
  refine ⟨entry.ctx.fn,hfunction,source,?_,entry.node,entry.nodeMember,?_,?_,?_,?_,hpc⟩
  · apply List.mem_append_left
    rewrite [ControlContext.statement.eq_def]
    change source ∈ source :: _
    exact List.mem_cons_self
  · exact entry.nodeFunction.trans hname.symm
  · exact entry.nodePath
  · exact entry.nodeSource
  · simp only [source,ControlContext.Node.matches,htodo,List.map_cons,List.map_nil,ControlContext.point]

#print axioms preparation_linear
#print axioms entry_completeControl
end Validator.Lower.FragmentV1.Simulation.Boundary
