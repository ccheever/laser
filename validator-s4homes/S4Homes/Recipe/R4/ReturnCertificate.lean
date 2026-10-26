import S4Homes.Recipe.R4.ReturnProgram
import S4Homes.Recipe.R4.IngressSyntax
import S4Homes.R4.TerminalContext

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxReturnCertificate.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
open R4 (ContextAt terminal_root)
open Simulation.Boundary (mapM_member function_member frame_find)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem returnRun_function (ctx : S4Homes.Context) (node : SymbolicNode)
    (es : List Expr) (items : List Item) (h : ReturnRun ctx node es items) :
    ctx.fn.name = node.function := by
  obtain ⟨s,t,path,exits,cont,rfl,_⟩ := h
  rfl

theorem static_return_run (p : Program) (candidate : AllocationCandidate) (image : Image)
    (resolvedSyntax : ResolvedSyntax p candidate image)
    (node : NodeBoundary) (hm : node ∈ image.nodes)
    (es : List Expr) (hs : node.source = .statement (.ret es)) :
    ∃ source ctx, resolveNode resolvedSyntax.labels source = .ok node ∧
      BuiltContext p candidate ctx ∧ ReturnRun ctx source es resolvedSyntax.symbolic.items := by
  obtain ⟨source,hsource,hresolved⟩ := mapM_member (resolveNode resolvedSyntax.labels)
    resolvedSyntax.symbolic.nodes image.nodes resolvedSyntax.nodes node hm
  obtain ⟨_,_,hsrc,_⟩ := resolveNode_properties resolvedSyntax.labels source node hresolved
  have allReturns : AllReturns (BuiltContext p candidate)
      {resolvedSyntax.symbolic with items := resolvedSyntax.symbolic.items.reverse} := by
    have hl := resolvedSyntax.lowered
    unfold recipeProgram at hl
    cases hf : p.function p.entry.function with
    | error e => simp [hf,fromIR,Except.mapError,bind,Except.bind] at hl
    | ok root =>
      simp only [hf,fromIR,Except.mapError,bind,Except.bind] at hl
      apply functions_returns p candidate _ _ 0 resolvedSyntax.symbolic hl
      intro fn hm
      rcases List.mem_cons.mp hm with rfl | hm
      · exact function_member p p.entry.function _ hf
      · exact (List.mem_filter.mp hm).1
  obtain ⟨ctx,hctx,hrun⟩ := allReturns source hsource es (hsrc.symm.trans hs)
  exact ⟨source,ctx,hresolved,hctx,by simpa only [List.reverse_reverse] using hrun⟩

theorem return_context (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler atomicWide).compile_with p candidate = .ok image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : S4Homes.StateRel p image a ir s) (hc : ir.callers = [])
    (ctx : S4Homes.Context) (good : BuiltContext p candidate ctx)
    (name : ctx.fn.name = ir.frame.function) : R4.ContextAt p image ir (metadata ctx) := by
  have h := boundary_static atomicWide p candidate image compiled
  obtain ⟨_,hp,ha,hm,hf,ht,hl⟩ := good
  obtain ⟨entry⟩ := ingress_syntax p candidate image compiled
  have root := terminal_root p image a ir s relation hc
  have fnEq : ctx.fn = entry.ctx.fn := Hoare.member_eq_of_key
    (Simulation.Boundary.validated_function_names p h.valid)
    hm (function_member p p.entry.function entry.ctx.fn entry.root)
    (name.trans (root.trans entry.rootName.symm))
  obtain ⟨hframe,hframeName⟩ := frame_find candidate ctx.fn ctx.frame hf
  refine ⟨hp,ha.trans h.allocationIdentity.symm,?_,name,?_,hframeName.trans name,ht,hl⟩
  · change p.function ir.frame.function = .ok ctx.fn
    rw [root,fnEq]
    exact entry.root
  · simpa only [h.allocationIdentity,metadata] using hframe

#print axioms static_return_run
#print axioms return_context
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
