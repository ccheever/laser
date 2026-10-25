import Validator.Lower.FragmentV1.Simulation.Boundary.ReturnRecipe

/-!
[inferred] The first return expression executes at the resolved return node's
actual PC. Its slice and context come entirely from the checked certificate.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — invoke only the shared expression correctness hypothesis.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 Certificate
set_option Elab.async false

theorem returnRun_function (ctx : Context) (node : SymbolicNode) (es : List Expr) (items : List Item)
    (h : ReturnRun ctx node es items) : ctx.fn.name = node.function := by
  obtain ⟨s,t,path,exits,cont,rfl,_⟩ := h
  rfl

theorem first_return_expression (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (expressions : ExpressionCorrect p candidate image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : StateRel p image a ir s) (hc : ir.callers = [])
    (node : NodeBoundary) (hm : node ∈ image.nodes) (hf : node.function = ir.frame.function)
    (e0 e1 e2 : Expr) (hs : node.source = .statement (.ret [e0,e1,e2]))
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte)
    (value : Value) (he : Showcase.FragmentV1.eval ir.frame ir.state e0 = .ok value) :
    ∃ ctx source items, ∃ recipe : ReturnRecipe ctx source e0 e1 e2 items, ∃ t,
      ContextAt p image ir ctx ∧ Word.Segment image s t ∧
      t.machine.pc = a.imageBase+BitVec.ofNat 64 (itemBytes recipe.before+itemBytes recipe.out0.items.reverse) ∧
      t.machine.x 0 = valueBits value ∧ DataRel p image a ir t ∧ EvaluationFrame a ctx 0 s t := by
  obtain ⟨symbolic,spec,labels,finish,all,source,ctx,_,_,hg,hp,hi,hrn,hctx,hrun⟩ :=
    static_return_run p candidate image h node hm [e0,e1,e2] hs
  obtain ⟨recipe⟩ := return_recipe ctx source e0 e1 e2 symbolic.items hrun
  obtain ⟨hfn,_,_,start,hlabel,hstart⟩ := resolveNode_properties labels source node hrn
  have context := return_context p candidate image h a ir s relation hc ctx hctx
    ((returnRun_function ctx source _ _ hrun).trans (hfn.symm.trans hf))
  let tail := (Recipe.compactMemoryAt false .x 0 6 (ctx.frame.offset+recipe.r0)).map Item.instruction ++
    recipe.out1.items.reverse ++ (Recipe.compactMemoryAt false .x 0 6 (ctx.frame.offset+recipe.r1)).map Item.instruction ++
    recipe.out2.items.reverse ++ (Recipe.compactMemoryAt false .x 0 6 (ctx.frame.offset+recipe.r2)).map Item.instruction ++
    .branch false (returnLabel ctx.fn.name) :: .label source.endLabel :: recipe.after
  have gathered : gatherLabels (recipe.before ++ .label source.startLabel :: recipe.out0.items.reverse ++ tail) 0 {} = .ok (labels,finish) := by
    simpa only [tail,List.append_assoc,List.cons_append,recipe.emitted] using hg
  have hl := gather_label_offset recipe.before (recipe.out0.items.reverse++tail) 0 {} labels
    source.startLabel finish Std.TreeMap.Raw.WF.empty (by simpa only [List.cons_append,List.append_assoc] using gathered)
  have startEq : node.code.startByte = itemBytes recipe.before := hstart.trans
    (by have he := Except.ok.inj (hlabel.symm.trans hl); simpa only [Nat.zero_add] using he)
  have slice := resolved_expression_slice p candidate image h ctx 0 e0 recipe.f0 recipe.out0
    (recipe.before++[.label source.startLabel]) tail labels all finish recipe.run0
    (by simpa only [List.append_assoc,List.singleton_append] using gathered) hp
    (by simpa only [recipe.emitted,tail,List.append_assoc,List.cons_append,List.singleton_append,List.nil_append] using hi)
  simp only [itemBytes_append,itemBytes,Nat.add_zero] at slice
  obtain ⟨t,segment,pc,hvalue,data,frame,older⟩ := expressions a ir s ctx 0 e0 _ _ value
    context ⟨s.machine.pc,by simpa only [withPC] using relation⟩ slice
    (by simpa only [startEq] using hpc) he
  exact ⟨ctx,source,symbolic.items,recipe,t,context,segment,pc,hvalue,data,frame⟩

#print axioms first_return_expression
end Validator.Lower.FragmentV1.Simulation.Boundary
