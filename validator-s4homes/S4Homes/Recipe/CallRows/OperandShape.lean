import S4Homes.Recipe.CallRows.Contracts
import S4Homes.R3.CallEntry.Tail

/-!
[observed] The RHS action is exactly the recipe emitter's binary operand
block. Isolating it lets the existing writer proof compose the operator suffix
without expanding every RHS constructor for every binary operator.
-- @ref LLP 0002.003#118-s4-the-route — port expression-local syntax using the existing writer laws.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
open Showcase.FragmentV1 FragmentV1Alloc R3.CallEntry
set_option Elab.async false

def rhsAction (ctx : Context) (depth : Nat) (rhs : Expr) : Build Unit := do
  match rhs with
  | .lit (.bool b) => constant 1 (if b then 1 else 0)
  | .lit (.bits _ b) => constant 1 (b.setWidth 64)
  | .local name =>
    if ctx.options.atomicOperands then readHome ctx.options ctx.frame (← contextHome ctx name) 1
    else
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
  | .len buffer =>
    if ctx.options.atomicOperands then bufferPart ctx buffer true 1
    else
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)
  | _ =>
    slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
    recipeExpression ctx (depth+1) rhs
    move 1 0
    slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)

def binarySuffix (ctx : Context) (op : BinOp) (sign : Signedness) (lhs : Expr) : Build Unit := do
  let ty ← expressionType ctx lhs
  match op with
  | .add | .sub =>
    ins (.addSub .x64 (op == .sub) false 0 0 (.shifted 1 .lsl 0)); normalize 0 ty
  | .mul => ins (.multiply .x64 false 0 0 1 31); normalize 0 ty
  | .and | .or | .xor =>
    ins (.logical .x64 (if op == .and then .and else if op == .or then .orr else .eor)
      false 0 0 (.shifted 1 .lsl 0))
    normalize 0 ty
  | .shl | .shr =>
    if op == .shr then signedExtend 0 ty sign
    ins (.shiftVar .x64 (if op == .shl then .lsl else if sign == .signed then .asr else .lsr) 0 0 1)
    normalize 0 ty
  | .eq | .ne | .lt | .le | .gt | .ge =>
    signedExtend 0 ty sign
    signedExtend 1 ty sign
    compare 0 1
    setCondition 0 (comparisonCondition op sign)
  | .div | .rem => throw (.unsupported "integer division/remainder")

theorem operand_bind_if {α β : Type} (condition : Prop) [Decidable condition]
    (yes no : Build α) (next : α → Build β) :
    (if condition then yes else no) >>= next =
      (if condition then yes >>= next else no >>= next) := by split <;> rfl

theorem operand_throw_bind {α β : Type} (error : CompileError) (next : α → Build β) :
    (throw error : Build α) >>= next = throw error := rfl

theorem binary_shape (ctx : Context) (depth : Nat) (op : BinOp) (sign : Signedness)
    (lhs rhs : Expr) :
    recipeExpression ctx depth (.binary op sign lhs rhs) = (do
      if depth ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      if op == .div || op == .rem then throw (.unsupported "integer division/remainder")
      recipeExpression ctx (depth+1) lhs
      if depth+1 ≥ 64 then throw (.unsupported "expression nesting exceeds 64 temporaries")
      rhsAction ctx depth rhs
      binarySuffix ctx op sign lhs) := by
  rw [recipeExpression]
  by_cases outer : depth ≥ 64
  · simp only [outer, ite_true, operand_throw_bind]
  · simp only [outer, ite_false]
    by_cases bad : (op == .div || op == .rem) = true
    · simp only [bad, ite_true, operand_throw_bind]
    · simp only [bad, ite_false]
      by_cases deep : depth + 1 ≥ 64
      · simp only [deep, ite_true, operand_throw_bind]
      · simp only [deep, ite_false]
        cases rhs <;> simp only [rhsAction, binarySuffix, bind_assoc, operand_bind_if]
        all_goals try rfl
        case lit value => cases value <;> simp only [bind_assoc] <;> rfl

theorem tail_rhs (ctx : Context) (depth : Nat) (rhs : Expr)
    (recursive : Tail (recipeExpression ctx (depth+1) rhs)) : Tail (rhsAction ctx depth rhs) := by
  have fallback : Tail (do
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)) :=
    tail_bind _ _ (tail_slot _ _ _ _) (fun _ =>
      tail_bind _ _ recursive (fun _ =>
        tail_bind _ _ (tail_emit _) (fun _ => tail_slot _ _ _ _)))
  unfold rhsAction
  cases rhs with
  | lit value => cases value <;> first | exact tail_constant _ _ | exact fallback
  | «local» name =>
    dsimp only
    split
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_readHome _ _ _ _)
    · exact fallback
  | len buffer =>
    dsimp only
    split
    · exact tail_bufferPart _ _ _ _
    · exact fallback
  | _ => exact fallback

#print axioms tail_rhs
end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows
