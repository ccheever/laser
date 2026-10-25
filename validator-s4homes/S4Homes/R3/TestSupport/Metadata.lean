import S4Homes.R3.Contracts
import Validator.Lower.FragmentV1.Simulation.Statements.Source

/-!
[observed] Transport of S3 `Simulation/Statements/Metadata.lean` to the
configured executable builder. Only the S4 syntax representation is changed.
-- @ref LLP 0002.003#118-s4-the-route — reuse the proved S3 control proof for configured recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements (bind_ok)
set_option backward.isDefEq.respectTransparency false

 def NoNodes (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) → output.nodes = input.nodes

theorem nodes_pure (value : α) : NoNodes (pure value) := by
  intro input actual output h
  cases h
  rfl

theorem nodes_lift (action : LowerM α) : NoNodes (monadLift action) := by
  intro input actual output h
  cases action with
  | error e => cases h
  | ok value => cases h; rfl

theorem nodes_bind (action : Build α) (next : α → Build β)
    (ha : NoNodes action) (hb : ∀ value, NoNodes (next value)) : NoNodes (action >>= next) := by
  intro input value output h
  rw [StateT.run_bind] at h
  obtain ⟨pair, hfirst, hnext⟩ := (bind_ok _ _ _).mp h
  exact (hb pair.1 pair.2 value output hnext).trans (ha input pair.1 pair.2 hfirst)

theorem nodes_emit (item : Item) : NoNodes (emit item) := by
  intro input value output h
  cases h
  rfl

theorem nodes_freshLabel : NoNodes freshLabel := by
  intro input value output h
  cases h
  rfl

theorem nodes_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : NoNodes yes) (hn : NoNodes no) : NoNodes (if condition then yes else no) := by
  split <;> assumption

theorem nodes_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, NoNodes (body value acc)) : NoNodes (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact nodes_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact nodes_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact nodes_pure _
      | yield result => exact ih result)

theorem nodes_constant (dst : Arm64.Reg) (value : Addr) : NoNodes (constant dst value) := by
  unfold constant
  apply nodes_bind _ _ (nodes_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply nodes_bind
  · apply nodes_forIn
    intro k acc
    split
    · exact nodes_bind _ _ (nodes_emit _) (fun _ => nodes_pure _)
    · exact nodes_pure _
  · intro _; exact nodes_pure _

theorem nodes_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : NoNodes (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact nodes_emit _
  · exact nodes_bind _ _ (nodes_constant _ _) (fun _ =>
      nodes_bind _ _ (nodes_emit _) (fun _ => nodes_emit _))

theorem nodes_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    NoNodes (slot load r frame offset) := nodes_memoryAt _ _ _ _ _

theorem nodes_normalize (r : Arm64.Reg) (ty : Ty) : NoNodes (normalize r ty) := by
  unfold normalize
  split
  · exact nodes_emit _
  · exact nodes_pure _

theorem nodes_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    NoNodes (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact nodes_emit _
  · exact nodes_pure _

theorem nodes_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    NoNodes (readHome options frame home dst) := by
  unfold readHome
  repeat' (first
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_lift _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | apply nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h))

theorem nodes_writeHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    NoNodes (writeHome options frame home src) := by
  unfold writeHome
  repeat' (first
    | exact nodes_pure _
    | exact nodes_emit _
    | exact nodes_slot _ _ _ _
    | exact nodes_memoryAt _ _ _ _ _
    | exact nodes_lift _
    | (refine nodes_bind _ _ ?_ (fun value => ?_))
    | apply nodes_if
    | (dsimp only; split)
    | (intro input value output h; cases h))

theorem nodes_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    NoNodes (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · intro input value output h; cases h
  · split
    · split
      · exact nodes_constant _ _
      · exact nodes_emit _
    · exact nodes_bind _ _ (nodes_lift _) (fun _ => nodes_slot _ _ _ _)

set_option maxHeartbeats 2000000
attribute [local irreducible] expression

theorem nodes_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    NoNodes (expression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [expression]
    split
    · intro input value output h; cases h
    · exact nodes_bind _ _ (nodes_lift _) (fun _ => nodes_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [expression] <;> split <;>
      first | exact nodes_constant _ _ | (intro input value output h; cases h)
  | len buffer =>
    rw [expression]
    split
    · intro input value output h; cases h
    · exact nodes_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := nodes_expression ctx (depth+1) arg
    rw [expression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact nodes_pure _
        | exact nodes_emit _
        | exact nodes_lift _
        | exact nodes_normalize _ _
        | exact nodes_signedExtend _ _ _
        | (refine nodes_bind _ _ ?_ (fun value => ?_))
        | apply nodes_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := nodes_expression ctx (depth+1) lhs
    have hb := nodes_expression ctx (depth+1) rhs
    rw [expression]
    split
    · intro input value output h; cases h
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact nodes_pure _
        | exact nodes_emit _
        | exact nodes_lift _
        | exact nodes_normalize _ _
        | exact nodes_signedExtend _ _ _
        | exact nodes_slot _ _ _ _
        | (refine nodes_bind _ _ ?_ (fun value => ?_))
        | split
        | (intro input value output h; cases h)))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := nodes_expression ctx (depth+1) lhs
    all_goals have hb := nodes_expression ctx (depth+1) rhs
    all_goals rw [expression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_emit _
      | exact nodes_freshLabel
      | (refine nodes_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := nodes_expression ctx (depth+1) arg
    all_goals rw [expression]
    all_goals split
    all_goals try (intro input value output h; cases h)
    all_goals (repeat' (first
      | assumption
      | exact nodes_pure _
      | exact nodes_emit _
      | exact nodes_lift _
      | exact nodes_constant _ _
      | exact nodes_normalize _ _
      | exact nodes_signedExtend _ _ _
      | exact nodes_freshLabel
      | (refine nodes_bind _ _ ?_ (fun value => ?_))
      | apply nodes_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [expression]
    all_goals split <;> (intro input value output h; cases h)
termination_by structural expr

#print axioms nodes_expression
end Validator.Lower.FragmentV1.S4Homes.R3.TestSupport
