import Validator.Lower.FragmentV1.Simulation.Boundary.RootEgressSlice
import Validator.Lower.FragmentV1.Simulation.Boundary.FirstExpression

/-!
[inferred] Package the independently resolved slices of one actual root
return. This record contains syntax and byte positions, not execution facts.
-- @ref LLP 0002.003#34-producers — keep all return stages tied to one certified node.
-/
namespace Validator.Lower.FragmentV1.Simulation.Boundary
open Showcase.FragmentV1 FragmentV1Machine Certificate Recipe
set_option Elab.async false

def resultCode (ctx : Context) (off : Nat) : List Arm64.Instr :=
  compactMemoryAt false .x 0 6 (ctx.frame.offset+off)

structure ReturnPlan (image : Image) (ctx : Context) (e0 e1 e2 : Expr) where
  r0 : Nat
  r1 : Nat
  r2 : Nat
  results : ctx.frame.results = [r0,r1,r2]
  b0 : Nat
  e0end : Nat
  b1 : Nat
  e1end : Nat
  b2 : Nat
  e2end : Nat
  jump : Nat
  target : Nat
  expr0 : ExpressionSlice image ctx 0 e0 b0 e0end
  store0 : CodeSlice image (resultCode ctx r0) e0end
  next0 : b1 = e0end+4*(resultCode ctx r0).length
  expr1 : ExpressionSlice image ctx 0 e1 b1 e1end
  store1 : CodeSlice image (resultCode ctx r1) e1end
  next1 : b2 = e1end+4*(resultCode ctx r1).length
  expr2 : ExpressionSlice image ctx 0 e2 b2 e2end
  store2 : CodeSlice image (resultCode ctx r2) e2end
  next2 : jump = e2end+4*(resultCode ctx r2).length
  branch : CodeSlice image [.branch false (BitVec.ofInt 64 ((target : Int)-(jump : Int)))] jump
  exitCode : CodeSlice image (egress (threeOffsets (ctx.frame.offset+r0) (ctx.frame.offset+r1)
    (ctx.frame.offset+r2)) (ctx.frame.offset+ctx.frame.savedLink)) target

set_option maxHeartbeats 1000000 in
theorem return_plan (p : Program) (candidate : AllocationCandidate) (image : Image)
    (h : Static p candidate image) (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : StateRel p image a ir s) (hc : ir.callers = [])
    (node : NodeBoundary) (hm : node ∈ image.nodes) (hf : node.function = ir.frame.function)
    (e0 e1 e2 : Expr) (hs : node.source = .statement (.ret [e0,e1,e2]))
    (hpc : s.machine.pc = a.imageBase+BitVec.ofNat 64 node.code.startByte) :
    ∃ ctx, ∃ plan : ReturnPlan image ctx e0 e1 e2,
      ContextAt p image ir ctx ∧ s.machine.pc = a.imageBase+BitVec.ofNat 64 plan.b0 := by
  obtain ⟨symbolic,spec,labels,finish,all,source,ctx,hlower,_,hg,hp,hi,hrn,hctx,hrun⟩ :=
    static_return_run p candidate image h node hm [e0,e1,e2] hs
  obtain ⟨recipe⟩ := return_recipe ctx source e0 e1 e2 symbolic.items hrun
  obtain ⟨hfn,_,_,start,hlabel,hstart⟩ := resolveNode_properties labels source node hrn
  have context := return_context p candidate image h a ir s relation hc ctx hctx
    ((returnRun_function ctx source _ _ hrun).trans (hfn.symm.trans hf))
  have rootName := (returnRun_function ctx source _ _ hrun).trans
    (hfn.symm.trans (hf.trans (terminal_root p image a ir s relation hc)))
  obtain ⟨target,htarget,hexit⟩ := root_egress_slice p candidate image h ctx hctx
    (by simpa only [terminal_root p image a ir s relation hc] using context.2.2.1)
    rootName recipe.r0 recipe.r1 recipe.r2 recipe.results symbolic labels all finish hlower hg hi
  let c0 := resultCode ctx recipe.r0
  let c1 := resultCode ctx recipe.r1
  let c2 := resultCode ctx recipe.r2
  let p0 := recipe.before++[.label source.startLabel]
  let q0 := p0++recipe.out0.items.reverse
  let p1 := q0++c0.map Item.instruction
  let q1 := p1++recipe.out1.items.reverse
  let p2 := q1++c1.map Item.instruction
  let q2 := p2++recipe.out2.items.reverse
  let pj := q2++c2.map Item.instruction
  let after := [.label source.endLabel]++recipe.after
  let sj := [.branch false (returnLabel ctx.fn.name)]++after
  let s2 := c2.map Item.instruction++sj
  let s1 := c1.map Item.instruction++recipe.out2.items.reverse++s2
  let s0 := c0.map Item.instruction++recipe.out1.items.reverse++s1
  have eq0 : symbolic.items = p0++recipe.out0.items.reverse++s0 := by
    simp only [recipe.emitted,p0,s0,s1,s2,sj,after,c0,c1,c2,resultCode,List.append_assoc,
      List.singleton_append,List.cons_append,List.nil_append]
  have eq1 : symbolic.items = p1++recipe.out1.items.reverse++s1 := by
    simpa only [p1,q0,List.append_assoc,s0] using eq0
  have eq2 : symbolic.items = p2++recipe.out2.items.reverse++s2 := by
    simpa only [p2,q1,List.append_assoc,s1] using eq1
  have expr0 := resolved_expression_slice p candidate image h ctx 0 e0 recipe.f0 recipe.out0 p0 s0 labels all finish recipe.run0
    (by rw [← eq0]; exact hg) hp (by rw [← eq0]; exact hi)
  have expr1 := resolved_expression_slice p candidate image h ctx 0 e1 recipe.f1 recipe.out1 p1 s1 labels all finish recipe.run1
    (by rw [← eq1]; exact hg) hp (by rw [← eq1]; exact hi)
  have expr2 := resolved_expression_slice p candidate image h ctx 0 e2 recipe.f2 recipe.out2 p2 s2 labels all finish recipe.run2
    (by rw [← eq2]; exact hg) hp (by rw [← eq2]; exact hi)
  have store0 := codeSlice_instruction p candidate image h q0 (recipe.out1.items.reverse++s1) labels all c0
    (by simpa only [eq0,q0,s0,List.append_assoc] using hi)
  have store1 := codeSlice_instruction p candidate image h q1 (recipe.out2.items.reverse++s2) labels all c1
    (by simpa only [eq1,q1,s1,List.append_assoc] using hi)
  have store2 := codeSlice_instruction p candidate image h q2 sj labels all c2
    (by simpa only [eq2,q2,s2,List.append_assoc] using hi)
  have jump := codeSlice_resolved p candidate image h pj [.branch false (returnLabel ctx.fn.name)] after labels all
    [.branch false (BitVec.ofInt 64 ((target : Int)-(itemBytes pj : Int)))]
    (by simpa only [eq2,pj,q2,s2,sj,List.append_assoc] using hi)
    (by simp only [resolveItems,resolveItem,relativeLabel,htarget,bind,Except.bind,pure,Except.pure,Nat.add_zero,Int.ofNat_eq_natCast])
  have gathered := hg
  rw [recipe.emitted] at gathered
  simp only [List.append_assoc,List.cons_append] at gathered
  have hl := gather_label_offset recipe.before _ 0 {} labels source.startLabel finish Std.TreeMap.Raw.WF.empty gathered
  have startEq : node.code.startByte = itemBytes p0 := by
    have he := Except.ok.inj (hlabel.symm.trans hl)
    simp only [p0,itemBytes_append,itemBytes,Nat.add_zero,Nat.zero_add] at he ⊢
    exact hstart.trans he
  refine ⟨ctx,{
    r0 := recipe.r0
    r1 := recipe.r1
    r2 := recipe.r2
    results := recipe.results
    b0 := itemBytes p0
    e0end := itemBytes q0
    b1 := itemBytes p1
    e1end := itemBytes q1
    b2 := itemBytes p2
    e2end := itemBytes q2
    jump := itemBytes pj
    target := target
    expr0 := by simpa only [q0,itemBytes_append] using expr0
    store0 := store0
    next0 := by simp only [p1,itemBytes_append,itemBytes_instructionItems]; rfl
    expr1 := by simpa only [q1,itemBytes_append] using expr1
    store1 := store1
    next1 := by simp only [p2,itemBytes_append,itemBytes_instructionItems]; rfl
    expr2 := by simpa only [q2,itemBytes_append] using expr2
    store2 := store2
    next2 := by simp only [pj,itemBytes_append,itemBytes_instructionItems]; rfl
    branch := jump
    exitCode := hexit },context,by simpa only [startEq] using hpc⟩

#print axioms return_plan
end Validator.Lower.FragmentV1.Simulation.Boundary
