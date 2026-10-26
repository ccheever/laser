import S4Homes.Recipe.Data.HomeSyntax
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Data.FieldLoad
import S4Homes.Recipe.Data.Shape

/-!
[observed] Syntax port of `S4Homes/R3/Data/LoadShape.lean` to the atomic recipe builder.

[inferred] Scalar-load inversion exposes each real builder substream, so
recipeExpression, address, field load, and destination write share actual offsets.
-- @ref LLP 0002.003#34-producers — retain the full scalar-load recipeStatement recipe.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.Data
open R3
open Showcase.FragmentV1 FragmentV1Alloc Validator.Lower.FragmentV1.Recipe
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 1000000

theorem lift_bind_run {action : LowerM α} {next : α → Build β} {input output : BuildState} {value : β}
    (run : (do let x ← liftM action; next x).run input = .ok (value, output)) :
    ∃ x, action = .ok x ∧ (next x).run input = .ok (value, output) := by
  cases action with
  | error message => cases run
  | ok x => exact ⟨x, rfl, run⟩

def loadAfterIndex (ctx : Context) (destination name field : Name) : Build Unit := do
  let (layout, fld) ← fieldLayout ctx name field
  fieldAddress ctx name layout fld
  loadField fld.ty
  writeHome ctx.options ctx.frame (← contextHome ctx destination) 0

private theorem bind_if (condition : Prop) [Decidable condition] (yes no : Build α) (next : α → Build β) :
    (if condition then yes else no) >>= next = if condition then yes >>= next else no >>= next := by
  split <;> rfl

theorem load_core (ctx : Context) (path : List Nat) (exits : Exits) (continuation : ControlPoint)
    (destination name : Name) (index : Expr) (field : Name) (check : Check) :
    statementCore ctx path exits continuation (.load destination name index field check) =
      (do recipeExpression ctx 0 index; loadAfterIndex ctx destination name field) := by
  simp only [statementCore, loadAfterIndex, loadField, bind_assoc, bind_if, pure_bind]

theorem load_shape {p : Program} {candidate : AllocationCandidate} {image : Image}
    (static : Static atomicWide p candidate image) {ir : Config} {ctx : Context} (context : ContextAt atomicWide p image ir ctx)
    {path : List Nat} {exits : Exits} {continuation : ControlPoint}
    {destination name : Name} {index : Expr} {field : Name} {check : Check} {fresh : Nat} {output : BuildState}
    (run : (S4Homes.recipeStatement ctx path exits continuation (.load destination name index field check)).run {fresh} = .ok ((), output)) :
    ∃ exprOutput layout fld addressFresh addressOutput home,
      (recipeExpression ctx 0 index).run {fresh := fresh+2} = .ok ((), exprOutput) ∧
      fieldLayout ctx name field = .ok (layout, fld) ∧
      (fieldAddress ctx name layout fld).run {fresh := addressFresh} = .ok ((), addressOutput) ∧
      contextHome ctx destination = .ok home ∧ fld.ty ≠ .lane128 ∧
      output.items.reverse = .label (labelAt fresh) :: (exprOutput.items.reverse ++ addressOutput.items.reverse ++
        (Validator.Lower.FragmentV1.Recipe.fieldLoad fld.ty ++ writeHomeCode ctx.frame home).map Encode.Item.instruction ++ [.label (labelAt (fresh+1))]) := by
  have body := statement_body_run run
  rw [load_core] at body
  simp only [bind_assoc] at body
  rw [StateT.run_bind] at body
  obtain ⟨pair, exprRun, afterExpr⟩ := (bind_ok _ _ _).mp body
  rcases pair with ⟨unitResult, exprEnd⟩
  cases unitResult
  obtain ⟨exprOutput, isolatedExpr, exprEq⟩ := isolate (tail_expression ctx 0 index) exprRun
  simp only [loadAfterIndex, bind_assoc] at afterExpr
  obtain ⟨pair, fieldSelected, afterLayout⟩ := lift_bind_run afterExpr
  rcases pair with ⟨layout, fld⟩
  rw [StateT.run_bind] at afterLayout
  obtain ⟨pair, addressRun, afterAddress⟩ := (bind_ok _ _ _).mp afterLayout
  rcases pair with ⟨unitResult, addressEnd⟩
  cases unitResult
  obtain ⟨addressOutput, isolatedAddress, addressEq⟩ := isolate (tail_fieldAddress ctx name layout fld) addressRun
  rw [StateT.run_bind] at afterAddress
  obtain ⟨pair, loadRun, afterLoad⟩ := (bind_ok _ _ _).mp afterAddress
  rcases pair with ⟨unitResult, loadEnd⟩
  cases unitResult
  have scalar := loadField_scalar loadRun
  have loadItems := action_items (loadField_recipe fld.ty scalar) loadRun
  obtain ⟨home, homeSelected, afterHome⟩ := lift_bind_run afterLoad
  rw [StateT.run_bind] at afterHome
  obtain ⟨pair, homeRun, finalMark⟩ := (bind_ok _ _ _).mp afterHome
  rcases pair with ⟨unitResult, homeEnd⟩
  cases unitResult
  have homeItems := action_items (atomic_writeHome_recipe ctx.frame home) (by simpa only [context.1] using homeRun)
  have outputEq : output = {homeEnd with items := .label (labelAt (fresh+1)) :: homeEnd.items} :=
    (congrArg Prod.snd (Except.ok.inj finalMark)).symm
  refine ⟨exprOutput, layout, fld, exprEnd.fresh, addressOutput, home,
    isolatedExpr, fieldSelected, isolatedAddress, homeSelected, scalar, ?_⟩
  simp only [outputEq, List.reverse_cons, homeItems, loadItems, addressEq, exprEq,
    appendTail, prefixState, List.reverse_append, List.reverse_cons, List.reverse_nil,
    List.nil_append, List.map_append, List.append_assoc, List.cons_append]

#print axioms load_shape
end Validator.Lower.FragmentV1.S4Homes.Recipe.Data
