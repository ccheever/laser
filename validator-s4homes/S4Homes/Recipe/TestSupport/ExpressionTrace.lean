import S4Homes.Recipe.Control.BinarySyntax
import S4Homes.R3.TestSupport.Trace
import S4Homes.R3.Contracts
import S4Homes.R3.TestSupport.ExpressionTrace
import S4Homes.Recipe.Transport
import S4Homes.Recipe.Resolution
import S4Homes.Recipe.Functions

/-!
[observed] Syntax transport of the matching proved nozeroWide R3 module.
Option-independent primitives and execution lemmas are imported unchanged.
-- @ref LLP 0002.003#118-s4-the-route — transport proved control rows to atomic operand recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open R3
open R3.TestSupport
open Simulation.Statements (bind_ok)
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000
private theorem builder_bind_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (next : α → Build β) :
    (if condition then yes else no) >>= next =
      if condition then yes >>= next else no >>= next := by split <;> rfl

open R3.ExpressionProof (binaryAction)
open Recipe.Control (binaryOperand binary_recipe)
attribute [local irreducible] recipeExpression

section Binary
variable (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)

theorem produces_binaryAction (ty : Ty) (op : BinOp) (sign : Signedness) :
    R3.TestSupport.Produces (binaryAction ty op sign) allowed pools := by
  cases op <;> unfold binaryAction
  all_goals (repeat' (first
    | exact R3.TestSupport.produces_pure _ _ _
    | exact R3.TestSupport.produces_instruction _ _ _
    | exact R3.TestSupport.produces_normalize _ _ _ _
    | exact R3.TestSupport.produces_signedExtend _ _ _ _ _
    | (refine R3.TestSupport.produces_bind _ _ _ _ ?_ (fun value => ?_))
    | apply R3.TestSupport.produces_if
    | (dsimp only; split)
    | (intro input value output h; cases h)))

theorem produces_binaryOperand (ctx : S4Homes.Context) (depth : Nat) (rhs : Expr)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name))
    (right : R3.TestSupport.Produces (recipeExpression ctx (depth+1) rhs) allowed pools) :
    R3.TestSupport.Produces (binaryOperand ctx depth rhs) allowed pools := by
  unfold binaryOperand
  split
  all_goals (repeat' (first
    | assumption
    | exact R3.TestSupport.produces_pure _ _ _
    | exact R3.TestSupport.produces_instruction _ _ _
    | exact R3.TestSupport.produces_constant _ _ _ _
    | exact R3.TestSupport.produces_readHome _ _ _ _ _ _
    | exact R3.TestSupport.produces_bufferPart _ _ _ _ _ _ names
    | exact R3.TestSupport.produces_slot _ _ _ _ _ _
    | exact R3.TestSupport.produces_lift _ _ _
    | (refine R3.TestSupport.produces_bind _ _ _ _ ?_ (fun value => ?_))
    | apply R3.TestSupport.produces_if
    | (dsimp only; split)))
end Binary

attribute [local irreducible] binaryOperand binaryAction


theorem expression_produces (ctx : Context) (depth : Nat) (expr : Expr)
    (allowed : List Label) (pools : List FragmentV1Machine.PoolOffset)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name)) :
    R3.TestSupport.Produces (recipeExpression ctx depth expr) allowed pools := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact R3.TestSupport.produces_bind _ _ _ _ (R3.TestSupport.produces_lift _ _ _) (fun _ => R3.TestSupport.produces_readHome _ _ _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact R3.TestSupport.produces_constant _ _ _ _ | (intro input value output h; cases h)
  | len buffer =>
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · exact R3.TestSupport.produces_bufferPart _ _ _ _ _ _ names
  | unary op sign arg =>
    have ha := expression_produces ctx (depth+1) arg allowed pools names
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact R3.TestSupport.produces_pure _ _ _
        | exact R3.TestSupport.produces_instruction _ _ _
        | exact R3.TestSupport.produces_lift _ _ _
        | exact R3.TestSupport.produces_normalize _ _ _ _
        | exact R3.TestSupport.produces_signedExtend _ _ _ _ _
        | (refine R3.TestSupport.produces_bind _ _ _ _ ?_ (fun value => ?_))
        | apply R3.TestSupport.produces_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := expression_produces ctx (depth+1) lhs allowed pools names
    have hb := expression_produces ctx (depth+1) rhs allowed pools names
    rw [binary_recipe]
    repeat' (first
      | assumption
      | exact produces_binaryOperand allowed pools ctx depth rhs names hb
      | exact produces_binaryAction _ _ _ _ _
      | exact R3.TestSupport.produces_pure _ _ _
      | exact R3.TestSupport.produces_lift _ _ _
      | (refine R3.TestSupport.produces_bind _ _ _ _ ?_ (fun value => ?_))
      | apply R3.TestSupport.produces_if
      | (intro input value output h; cases h))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals apply R3.TestSupport.produces_bind _ _ _ _ (R3.TestSupport.produces_fresh _ _)
    all_goals intro doneLabel
    all_goals have ha := expression_produces ctx (depth+1) lhs (doneLabel::allowed) pools names
    all_goals have hb := expression_produces ctx (depth+1) rhs (doneLabel::allowed) pools names
    all_goals have hc : ∀ nonzero, R3.TestSupport.Produces (emit (.compareBranch .x64 nonzero 0 doneLabel)) (doneLabel::allowed) pools := by intro nonzero; apply R3.TestSupport.produces_emit <;> simp [R3.TestSupport.Scoped, R3.TestSupport.CodeRef, R3.TestSupport.PoolReferences, R3.TestSupport.PoolRef]
    all_goals have rangePrefix (nonzero : Bool) := R3.TestSupport.produces_bind _ _ _ _ ha (fun _ => R3.TestSupport.produces_bind _ _ _ _ (hc nonzero) (fun _ => hb))
    all_goals have closed (nonzero : Bool) := R3.TestSupport.produces_close_mark _ doneLabel allowed pools (rangePrefix nonzero)
    all_goals (first | simpa only [bind_assoc] using closed false | simpa only [bind_assoc] using closed true)
  | boolNot arg | cast width sign arg =>
    all_goals have ha := expression_produces ctx (depth+1) arg allowed pools names
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact R3.TestSupport.produces_pure _ _ _
      | exact R3.TestSupport.produces_instruction _ _ _
      | exact R3.TestSupport.produces_lift _ _ _
      | exact R3.TestSupport.produces_constant _ _ _ _
      | exact R3.TestSupport.produces_normalize _ _ _ _
      | exact R3.TestSupport.produces_signedExtend _ _ _ _ _
      | (refine R3.TestSupport.produces_bind _ _ _ _ ?_ (fun value => ?_))))
  | inRange sign arg lo hi =>
    have ha := expression_produces ctx (depth+1) arg allowed pools names
    rw [recipeExpression]
    split
    · intro input value output h; cases h
    · apply R3.TestSupport.produces_bind _ _ _ _ ha
      intro _
      apply R3.TestSupport.produces_bind _ _ _ _ (R3.TestSupport.produces_lift _ _ _)
      intro ty
      dsimp only
      apply R3.TestSupport.produces_if
      · exact R3.TestSupport.produces_constant _ _ _ _
      · apply R3.TestSupport.produces_bind _ _ _ _ (R3.TestSupport.produces_signedExtend _ _ _ _ _)
        intro _
        apply R3.TestSupport.produces_bind _ _ _ _ (R3.TestSupport.produces_fresh _ _)
        intro failed
        apply R3.TestSupport.produces_bind _ _ _ _ (R3.TestSupport.produces_fresh _ _)
        intro doneLabel
        let bits := bitsOf ty
        let domainLo : Int := if sign == .signed then -(2^(bits-1) : Nat) else 0
        let domainHi : Int := if sign == .signed then (2^(bits-1) : Nat)-1 else (2^bits : Nat)-1
        let rangePrefix : Build Unit := do
          if domainLo < lo then
            constant 1 (BitVec.ofInt 64 lo)
            S4Homes.compare 0 1
            emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .lt sign)) failed)
          if hi < domainHi then
            constant 1 (BitVec.ofInt 64 hi)
            S4Homes.compare 0 1
            emit (.branchCond (BitVec.ofNat 4 (comparisonCondition .gt sign)) failed)
          constant 0 1
          emit (.branch false doneLabel)
        have hp : R3.TestSupport.Produces rangePrefix (failed::doneLabel::allowed) pools := by
          dsimp only [rangePrefix]
          repeat' (first
            | exact R3.TestSupport.produces_pure _ _ _
            | exact R3.TestSupport.produces_instruction _ _ _
            | exact R3.TestSupport.produces_constant _ _ _ _
            | (exact R3.TestSupport.produces_emit _ _ _ (by simp [R3.TestSupport.Scoped, R3.TestSupport.CodeRef]) (by simp [R3.TestSupport.PoolReferences, R3.TestSupport.PoolRef]))
            | (refine R3.TestSupport.produces_bind _ _ _ _ ?_ (fun value => ?_))
            | apply R3.TestSupport.produces_if)
        have markedFailed := R3.TestSupport.produces_close_mark rangePrefix failed (doneLabel::allowed) pools hp
        have zero := R3.TestSupport.produces_bind _ _ _ _ markedFailed
          (fun _ => R3.TestSupport.produces_constant (doneLabel::allowed) pools 0 0)
        have closed := R3.TestSupport.produces_close_mark _ doneLabel allowed pools zero
        simpa only [rangePrefix, bits, domainLo, domainHi, bind_assoc, builder_bind_if] using closed
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (intro input value output h; cases h)
termination_by structural expr

theorem expression_references (ctx : Context) (depth : Nat) (expr : Expr)
    (pools : List FragmentV1Machine.PoolOffset)
    (names : pools.map (·.name) = ctx.program.constants.map (·.name))
    {fresh : Nat} {output : BuildState}
    (h : (recipeExpression ctx depth expr).run {fresh} = .ok ((), output)) :
    R3.TestSupport.LocalBranches output.items.reverse ∧ R3.TestSupport.PoolReferences output.items.reverse pools :=
  R3.TestSupport.produces_scoped_empty (expression_produces ctx depth expr [] pools names) h

#print axioms expression_references
end Validator.Lower.FragmentV1.S4Homes.Recipe.TestSupport
