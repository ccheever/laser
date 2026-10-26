import S4Homes.Recipe.R4.ReturnProgram

/-!
[observed] Ports the matching proved `S4Homes/R4/SyntaxReturnRecipe.lean` row.
[inferred] Only configured builders and expression slices vary; primitive
syntax laws, the defined-only home relation and runtime recipes are reused.
-- @ref LLP 0002.003#118-s4-the-route — transport the proved homes row to atomic operands.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R4.Syntax
open FragmentV1.Recipe
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure ReturnRecipe (ctx : S4Homes.Context) (node : SymbolicNode) (e0 e1 e2 : Expr)
    (items : List Item) where
  r0 : Nat
  r1 : Nat
  r2 : Nat
  results : ctx.frame.results = [r0,r1,r2]
  f0 : Nat
  f1 : Nat
  f2 : Nat
  out0 : BuildState
  out1 : BuildState
  out2 : BuildState
  run0 : (recipeExpression ctx 0 e0).run {fresh := f0} = .ok ((),out0)
  run1 : (recipeExpression ctx 0 e1).run {fresh := f1} = .ok ((),out1)
  run2 : (recipeExpression ctx 0 e2).run {fresh := f2} = .ok ((),out2)
  before : List Item
  after : List Item
  emitted : items = before ++ .label node.startLabel :: out0.items.reverse ++
    (compactMemoryAt false .x 0 6 (ctx.frame.offset+r0)).map Item.instruction ++ out1.items.reverse ++
    (compactMemoryAt false .x 0 6 (ctx.frame.offset+r1)).map Item.instruction ++ out2.items.reverse ++
    (compactMemoryAt false .x 0 6 (ctx.frame.offset+r2)).map Item.instruction ++
    .branch false (returnLabel ctx.fn.name) :: .label node.endLabel :: after

private theorem actionCode_next (action next : Build Unit) (code : List Arm64.Instr)
    (ha : ActionCode action code) (s t : BuildState)
    (h : (do action; next).run s = .ok ((),t)) :
    next.run {s with items := code.reverse.map Item.instruction ++ s.items} = .ok ((),t) := by
  change (do let (_,middle) ← action.run s; next.run middle) = _ at h
  rw [ha s] at h
  exact h

theorem return_recipe (ctx : S4Homes.Context) (node : SymbolicNode) (e0 e1 e2 : Expr) (items : List Item)
    (h : ReturnRun ctx node [e0,e1,e2] items) : Nonempty (ReturnRecipe ctx node e0 e1 e2 items) := by
  obtain ⟨s,t,path,exits,cont,hnode,hret,hr,pre,post,hitems⟩ := h
  have hb : (returnBody ctx exits ("L"++toString (s.fresh+1)) [e0,e1,e2]).run
      (markedStatement ctx path exits (.ret [e0,e1,e2]) s) = .ok ((),t) := by
    rw [recipeStatement.eq_def] at hr
    exact hr
  have arity : ctx.frame.results.length = 3 := by
    by_cases hn : ctx.frame.results.length = 3
    · exact hn
    have hne : ([e0,e1,e2].length != ctx.frame.results.length) = true := by simp; omega
    simp only [returnBody,hne,ite_true,StateT.run,StateT.bind,StateT.lift,bind,Except.bind] at hb
    contradiction
  obtain ⟨r0,r1,r2,results⟩ : ∃ r0 r1 r2, ctx.frame.results = [r0,r1,r2] := by
    exact ⟨_,_,_,List.eq_getElem_of_length_eq_three _ arity⟩
  simp only [returnBody,results,List.length_cons,List.length_nil,beq_self_eq_true,
    Bool.not_true,Bool.false_eq_true,ite_false,List.zip_cons_cons,List.zip_nil_left,
    List.forIn_cons,List.forIn_nil,bind_assoc,pure_bind] at hb
  let initial := markedStatement ctx path exits (.ret [e0,e1,e2]) s
  obtain ⟨unit,s1,he0,hb⟩ := bind_run_success (recipeExpression ctx 0 e0) _ initial t () hb
  cases unit
  obtain ⟨out0,ho0,hs1⟩ := modular_isolate _ (modular_expression ctx 0 e0) initial s1 () he0
  let stored0 : BuildState := {s1 with items :=
    (compactMemoryAt false .x 0 6 (ctx.frame.offset+r0)).reverse.map Item.instruction ++ s1.items}
  have hb := actionCode_next _ _ _ (action_memoryAt false .x 0 6 (ctx.frame.offset+r0)) s1 t hb
  obtain ⟨unit,s2,he1,hb⟩ := bind_run_success (recipeExpression ctx 0 e1) _ stored0 t () hb
  cases unit
  obtain ⟨out1,ho1,hs2⟩ := modular_isolate _ (modular_expression ctx 0 e1) stored0 s2 () he1
  let stored1 : BuildState := {s2 with items :=
    (compactMemoryAt false .x 0 6 (ctx.frame.offset+r1)).reverse.map Item.instruction ++ s2.items}
  have hb := actionCode_next _ _ _ (action_memoryAt false .x 0 6 (ctx.frame.offset+r1)) s2 t hb
  obtain ⟨unit,s3,he2,hb⟩ := bind_run_success (recipeExpression ctx 0 e2) _ stored1 t () hb
  cases unit
  obtain ⟨out2,ho2,hs3⟩ := modular_isolate _ (modular_expression ctx 0 e2) stored1 s3 () he2
  let stored2 : BuildState := {s3 with items :=
    (compactMemoryAt false .x 0 6 (ctx.frame.offset+r2)).reverse.map Item.instruction ++ s3.items}
  have hb := actionCode_next _ _ _ (action_memoryAt false .x 0 6 (ctx.frame.offset+r2)) s3 t hb
  have ht : t = {stored2 with items := (.label ("L"++toString (s.fresh+1)) :: .branch false exits.returned :: stored2.items)} := (Prod.mk.inj (Except.ok.inj hb)).2.symm
  refine ⟨{
    r0, r1, r2, results
    f0 := initial.fresh
    f1 := stored0.fresh
    f2 := stored1.fresh
    out0, out1, out2
    run0 := ho0
    run1 := ho1
    run2 := ho2
    before := pre++s.items.reverse
    after := post
    emitted := ?_ }⟩
  rw [← hitems,ht,hnode]
  simp only [stored2,stored1,stored0,hs3,hs2,hs1,appendBuild,initial,markedStatement,hret,
    List.reverse_append,List.reverse_cons,List.reverse_reverse,List.reverse_nil,List.nil_append,
    ← List.map_reverse,List.append_assoc,List.cons_append]

#print axioms return_recipe
end Validator.Lower.FragmentV1.S4Homes.Recipe.R4Syntax
