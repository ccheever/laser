import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnProgram
import Validator.Lower.FragmentV1.Simulation.Boundary.SliceExtraction

/-!
[inferred] A resolved return node supplies the exact context, symbolic labels
and successful return builder that emitted it.
-- @ref LLP 0002.003#34-producers — expose actual return recipes without a statement oracle.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate
set_option Elab.async false

theorem static_return_run (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (node : NodeBoundary) (hm : node ∈ image.nodes)
    (es : List Expr) (hs : node.source = .statement (.ret es)) :
    ∃ symbolic spec labels finish all source ctx,
      lowerProgram p candidate = .ok symbolic ∧ resolve image.poolOffsets symbolic = .ok spec ∧
      gatherLabels symbolic.items 0 {} = .ok (labels,finish) ∧
      withPools labels image.poolOffsets = .ok all ∧
      resolveItems labels all symbolic.items 0 = .ok image.intentions ∧
      resolveNode labels source = .ok node ∧ BuiltContext p candidate ctx ∧
      ReturnRun ctx source es symbolic.items := by
  obtain ⟨spec,he,_,hi,hn,_⟩ := Certificate.layout p candidate image h.certificate
  unfold expected at he
  cases hl : lowerProgram p candidate with
  | error e => simp [hl,bind,Except.bind] at he
  | ok symbolic =>
    have hr : resolve image.poolOffsets symbolic = .ok spec := by simpa only [hl,bind,Except.bind] using he
    obtain ⟨labels,finish,all,hg,hp,hins,hnodes,_⟩ := resolve_parts image.poolOffsets symbolic spec hr
    obtain ⟨source,hsource,hresolved⟩ := mapM_member (resolveNode labels) symbolic.nodes spec.nodes hnodes node (hn ▸ hm)
    obtain ⟨_,_,hsrc,_⟩ := resolveNode_properties labels source node hresolved
    have allReturns : AllReturns (BuiltContext p candidate) {symbolic with items := symbolic.items.reverse} := by
      unfold lowerProgram at hl
      cases hf : p.function p.entry.function with
      | error e => simp [hf,fromIR,Except.mapError,bind,Except.bind] at hl
      | ok root =>
        simp only [hf,fromIR,Except.mapError,bind,Except.bind] at hl
        apply functions_returns p candidate _ _ 0 symbolic hl
        intro fn hm
        rcases List.mem_cons.mp hm with rfl | hm
        · exact function_member p p.entry.function _ hf
        · exact (List.mem_filter.mp hm).1
    obtain ⟨ctx,hctx,hrun⟩ := allReturns source hsource es (hsrc.symm.trans hs)
    exact ⟨symbolic,spec,labels,finish,all,source,ctx,rfl,hr,hg,hp,(by simpa only [hi] using hins),hresolved,hctx,
      by simpa only [List.reverse_reverse] using hrun⟩

theorem return_context (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : StateRel p image a ir s) (hc : ir.callers = []) (ctx : Context)
    (good : BuiltContext p candidate ctx) (name : ctx.fn.name = ir.frame.function) :
    ContextAt p image ir ctx := by
  obtain ⟨hp,ha,hm,hf,ht,hl⟩ := good
  obtain ⟨entry⟩ := static_entry_syntax p candidate image h
  have root := terminal_root p image a ir s relation hc
  have fnEq : ctx.fn = entry.ctx.fn := Hoare.member_eq_of_key (validated_function_names p h.valid)
    hm (function_member p p.entry.function entry.ctx.fn entry.root)
    (name.trans (root.trans entry.rootName.symm))
  obtain ⟨hframe,hframeName⟩ := frame_find candidate ctx.fn ctx.frame hf
  refine ⟨hp,ha.trans h.allocationIdentity.symm,?_,name,?_,hframeName.trans name,ht,hl⟩
  · rw [root,fnEq]
    exact entry.root
  · simpa only [h.allocationIdentity] using hframe

#print axioms static_return_run
#print axioms return_context
end Validator.Lower.FragmentV1.Simulation.Boundary
