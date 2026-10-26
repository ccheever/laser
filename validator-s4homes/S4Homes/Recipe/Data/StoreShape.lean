import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.Temporary
import S4Homes.Recipe.Data.LoadShape

/-!
[observed] Syntax port of `S4Homes/R3/Data/StoreShape.lean` to the atomic recipe builder.

[inferred] Store inversion retains both recipeExpression slices and the exact
address spill/reload around the depth-one value recipeExpression.
-- @ref LLP 0002.003#34-producers — retain actual store recipe substreams and fresh-label supplies.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def storeField (ty : Ty) : Build Unit := do memoryAt false (← sizeOf ty) 0 1 0

theorem storeField_scalar {ty : Ty} {input output : BuildState}
    (run : (storeField ty).run input = .ok ((), output)) : ty ≠ .lane128 := by
  intro same; subst ty; cases run

theorem storeField_recipe (ty : Ty) (scalar : ty ≠ .lane128) : ActionCode (storeField ty) (fieldStore ty) := by
  unfold storeField fieldStore
  have size : (liftM (sizeOf ty) : Build Arm64.Size) = pure (scalarSize ty) := by rw [scalar_sizeOf ty scalar]; rfl
  rw [size]
  simp only [pure_bind]
  exact action_memoryAt false (scalarSize ty) 0 1 0

def storeAfterIndex (ctx : Context) (name field : Name) (value : Expr) : Build Unit := do
  let (layout, fld) ← fieldLayout ctx name field
  fieldAddress ctx name layout fld
  slot false 0 ctx.frame ctx.frame.temporaries[0]!
  recipeExpression ctx 1 value
  slot true 1 ctx.frame ctx.frame.temporaries[0]!
  storeField fld.ty

theorem store_core (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (name : Name) (index : Expr) (field : Name) (value : Expr) (check : Check) :
    statementCore ctx path exits continuation (.store name index field value check) =
      (do recipeExpression ctx 0 index; storeAfterIndex ctx name field value) := by
  simp only [statementCore, storeAfterIndex, storeField]

theorem store_shape {ctx : Context} {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {name : Name} {index : Expr} {field : Name} {value : Expr} {check : Check} {fresh : Nat} {output : BuildState}
    (run : (S4Homes.recipeStatement ctx path exits continuation (.store name index field value check)).run {fresh} = .ok ((), output)) :
    ∃ exprOutput layout fld addressFresh addressOutput valueFresh valueOutput,
      (recipeExpression ctx 0 index).run {fresh := fresh+2} = .ok ((), exprOutput) ∧
      fieldLayout ctx name field = .ok (layout, fld) ∧
      (fieldAddress ctx name layout fld).run {fresh := addressFresh} = .ok ((), addressOutput) ∧
      (recipeExpression ctx 1 value).run {fresh := valueFresh} = .ok ((), valueOutput) ∧ fld.ty ≠ .lane128 ∧
      output.items.reverse = .label (labelAt fresh) :: (exprOutput.items.reverse ++ addressOutput.items.reverse ++
        (compactMemoryAt false .x 0 6 (tempOffset ctx)).map Encode.Item.instruction ++ valueOutput.items.reverse ++
        (compactMemoryAt true .x 1 6 (tempOffset ctx) ++ fieldStore fld.ty).map Encode.Item.instruction ++ [.label (labelAt (fresh+1))]) := by
  have body := statement_body_run run
  rw [store_core] at body
  simp only [bind_assoc] at body
  rw [StateT.run_bind] at body
  obtain ⟨pair, exprRun, afterExpr⟩ := (bind_ok _ _ _).mp body
  rcases pair with ⟨unitResult, exprEnd⟩
  cases unitResult
  obtain ⟨exprOutput, isolatedExpr, exprEq⟩ := isolate (tail_expression ctx 0 index) exprRun
  simp only [storeAfterIndex, bind_assoc] at afterExpr
  obtain ⟨pair, fieldSelected, afterLayout⟩ := lift_bind_run afterExpr
  rcases pair with ⟨layout, fld⟩
  rw [StateT.run_bind] at afterLayout
  obtain ⟨pair, addressRun, afterAddress⟩ := (bind_ok _ _ _).mp afterLayout
  rcases pair with ⟨unitResult, addressEnd⟩
  cases unitResult
  obtain ⟨addressOutput, isolatedAddress, addressEq⟩ := isolate (tail_fieldAddress ctx name layout fld) addressRun
  rw [StateT.run_bind] at afterAddress
  obtain ⟨pair, saveRun, afterSave⟩ := (bind_ok _ _ _).mp afterAddress
  rcases pair with ⟨unitResult, saved⟩
  cases unitResult
  have saveItems := action_items (action_memoryAt false .x 0 6 (tempOffset ctx)) saveRun
  rw [StateT.run_bind] at afterSave
  obtain ⟨pair, valueRun, afterValue⟩ := (bind_ok _ _ _).mp afterSave
  rcases pair with ⟨unitResult, valueEnd⟩
  cases unitResult
  obtain ⟨valueOutput, isolatedValue, valueEq⟩ := isolate (tail_expression ctx 1 value) valueRun
  rw [StateT.run_bind] at afterValue
  obtain ⟨pair, reloadRun, afterReload⟩ := (bind_ok _ _ _).mp afterValue
  rcases pair with ⟨unitResult, reloaded⟩
  cases unitResult
  have reloadItems := action_items (action_memoryAt true .x 1 6 (tempOffset ctx)) reloadRun
  rw [StateT.run_bind] at afterReload
  obtain ⟨pair, storeRun, finalMark⟩ := (bind_ok _ _ _).mp afterReload
  rcases pair with ⟨unitResult, stored⟩
  cases unitResult
  have scalar := storeField_scalar storeRun
  have storeItems := action_items (storeField_recipe fld.ty scalar) storeRun
  have outputEq : output = {stored with items := .label (labelAt (fresh+1)) :: stored.items} :=
    (congrArg Prod.snd (Except.ok.inj finalMark)).symm
  refine ⟨exprOutput, layout, fld, exprEnd.fresh, addressOutput, saved.fresh, valueOutput,
    isolatedExpr, fieldSelected, isolatedAddress, isolatedValue, scalar, ?_⟩
  simp only [outputEq, List.reverse_cons, storeItems, reloadItems, valueEq, saveItems, addressEq, exprEq,
    appendTail, prefixState, List.reverse_append, List.reverse_nil, List.reverse_cons, List.map_append,
    List.nil_append, List.append_assoc, List.cons_append]

#print axioms store_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
