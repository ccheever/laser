import S4Homes.R3.Build

/-!
[observed] Adapted from S3 Simulation.Statements builder proofs, using the
configured S4 recipes and executable allocator item representation.
-- @ref LLP 0002.003#118-s4-the-route — reuse control structure while changing home recipes.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements

set_option backward.isDefEq.respectTransparency false

def appendTail (head tail : BuildState) : BuildState :=
  { head with
    items := head.items ++ tail.items
    nodes := head.nodes ++ tail.nodes
    calls := head.calls ++ tail.calls }

@[simp] theorem appendTail_assoc (a b c : BuildState) :
    appendTail (appendTail a b) c = appendTail a (appendTail b c) := by
  simp [appendTail, List.append_assoc]

/-- Previous code and metadata are write-only to recipe actions. -/
def Tail (action : Build α) : Prop :=
  ∀ head tail, action.run (appendTail head tail) =
    (action.run head).map (fun (value, output) => (value, appendTail output tail))

theorem tail_pure (value : α) : Tail (pure value) := by intro head tail; rfl

theorem tail_lift (action : LowerM α) : Tail (monadLift action) := by
  intro head tail
  cases action <;> rfl

theorem tail_bind (action : Build α) (next : α → Build β)
    (ha : Tail action) (hb : ∀ value, Tail (next value)) : Tail (action >>= next) := by
  intro head tail
  simp only [StateT.run_bind]
  rw [ha head tail]
  cases he : action.run head with
  | error e => rfl
  | ok result =>
    rcases result with ⟨value, output⟩
    exact hb value output tail

theorem tail_emit (item : Item) : Tail (emit item) := by intro head tail; rfl

theorem tail_freshLabel : Tail freshLabel := by intro head tail; rfl

theorem tail_addNode (ctx : S4Homes.Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (exits : Exits) :
    Tail (S4Homes.addNode ctx path source startLabel endLabel exits) := by intro head tail; rfl

theorem tail_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : Tail yes) (hn : Tail no) : Tail (if condition then yes else no) := by
  split <;> assumption

theorem tail_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, Tail (body value acc)) : Tail (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact tail_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact tail_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact tail_pure _
      | yield result => exact ih result)

theorem tail_constant (dst : Arm64.Reg) (value : Addr) : Tail (constant dst value) := by
  unfold constant
  apply tail_bind _ _ (tail_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply tail_bind
  · apply tail_forIn
    intro k acc
    split
    · exact tail_bind _ _ (tail_emit _) (fun _ => tail_pure _)
    · exact tail_pure _
  · intro _; exact tail_pure _

theorem tail_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : Tail (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact tail_emit _
  · exact tail_bind _ _ (tail_constant _ _) (fun _ =>
      tail_bind _ _ (tail_emit _) (fun _ => tail_emit _))

theorem tail_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    Tail (slot load r frame offset) := tail_memoryAt _ _ _ _ _

theorem tail_normalize (r : Arm64.Reg) (ty : Ty) : Tail (normalize r ty) := by
  unfold normalize
  split
  · exact tail_emit _
  · exact tail_pure _

theorem tail_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    Tail (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact tail_emit _
  · exact tail_pure _

theorem tail_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tail (S4Homes.readHome options frame home dst) := by
  unfold S4Homes.readHome
  repeat' first
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_lift _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | refine tail_bind _ _ ?_ (fun value => ?_)
    | apply tail_if
    | split

theorem tail_writeHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    Tail (S4Homes.writeHome options frame home src) := by
  unfold S4Homes.writeHome
  repeat' first
    | exact tail_pure _
    | exact tail_emit _
    | exact tail_lift _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | refine tail_bind _ _ ?_ (fun value => ?_)
    | apply tail_if
    | split

theorem tail_bufferPart (ctx : S4Homes.Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    Tail (S4Homes.bufferPart ctx buffer length dst) := by
  unfold S4Homes.bufferPart
  dsimp only
  split
  · intro head tail; rfl
  · split
    · split
      · exact tail_constant _ _
      · exact tail_emit _
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_slot _ _ _ _)

set_option maxHeartbeats 2000000
attribute [local irreducible] S4Homes.expression

theorem tail_expression (ctx : S4Homes.Context) (depth : Nat) (expr : Expr) :
    Tail (S4Homes.expression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [S4Homes.expression]
    split
    · intro head tail; rfl
    · exact tail_bind _ _ (tail_lift _) (fun _ => tail_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [S4Homes.expression] <;> split <;>
      first | exact tail_constant _ _ | (intro head tail; rfl)
  | len buffer =>
    rw [S4Homes.expression]
    split
    · intro head tail; rfl
    · exact tail_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := tail_expression ctx (depth+1) arg
    rw [S4Homes.expression]
    split
    · intro head tail; rfl
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact tail_pure _
        | exact tail_emit _
        | exact tail_lift _
        | exact tail_normalize _ _
        | exact tail_signedExtend _ _ _
        | (refine tail_bind _ _ ?_ (fun value => ?_))
        | apply tail_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := tail_expression ctx (depth+1) lhs
    have hb := tail_expression ctx (depth+1) rhs
    rw [S4Homes.expression]
    split
    · intro head tail; rfl
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact tail_pure _
        | exact tail_emit _
        | exact tail_lift _
        | exact tail_normalize _ _
        | exact tail_signedExtend _ _ _
        | exact tail_slot _ _ _ _
        | (refine tail_bind _ _ ?_ (fun value => ?_))
        | split
        | (intro head tail; rfl)))
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := tail_expression ctx (depth+1) lhs
    all_goals have hb := tail_expression ctx (depth+1) rhs
    all_goals rw [S4Homes.expression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_freshLabel
      | (refine tail_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := tail_expression ctx (depth+1) arg
    all_goals rw [S4Homes.expression]
    all_goals split
    all_goals try (intro head tail; rfl)
    all_goals (repeat' (first
      | assumption
      | exact tail_pure _
      | exact tail_emit _
      | exact tail_lift _
      | exact tail_constant _ _
      | exact tail_normalize _ _
      | exact tail_signedExtend _ _ _
      | exact tail_freshLabel
      | (refine tail_bind _ _ ?_ (fun value => ?_))
      | apply tail_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [S4Homes.expression]
    all_goals split <;> (intro head tail; rfl)
termination_by structural expr

/-- A successful isolated run is the exact suffix of a run with earlier output. -/
theorem isolate {action : Build α} (ha : Tail action) {input output : BuildState} {value : α}
    (h : action.run input = .ok (value, output)) :
    ∃ isolated, action.run {fresh := input.fresh} = .ok (value, isolated) ∧
      output = appendTail isolated input := by
  have he : appendTail {fresh := input.fresh} input = input := by
    cases input
    rfl
  have hx := ha {fresh := input.fresh} input
  rw [he, h] at hx
  cases hr : action.run {fresh := input.fresh} with
  | error e => simp [hr, Except.map] at hx
  | ok result =>
    rcases result with ⟨result, isolated⟩
    simp only [hr, Except.map, Except.ok.injEq, Prod.mk.injEq] at hx
    exact ⟨isolated, by rw [hx.1], hx.2⟩

#print axioms isolate
end Validator.Lower.FragmentV1.S4Homes.R3.Control

namespace Validator.Lower.FragmentV1.S4Homes.R3.Control
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item Label)
open Simulation.Statements
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 3000000

theorem tail_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    Tail (FragmentV1Alloc.homePointer frame home dst) := by
  unfold FragmentV1Alloc.homePointer
  split
  · exact tail_slot _ _ _ _
  · exact tail_bind _ _ (tail_constant _ _) (fun _ => tail_emit _)

theorem tail_fieldAddress (ctx : S4Homes.Context) (buffer : Name) (layout : Layout) (field : Field) :
    Tail (S4Homes.fieldAddress ctx buffer layout field) := by
  unfold S4Homes.fieldAddress
  repeat' (first
    | exact tail_pure _
    | exact tail_constant _ _
    | exact tail_emit _
    | exact tail_bufferPart _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | apply tail_if)

theorem tail_spill (frame : FunctionFrame) (load : Bool) : Tail (S4Homes.spill frame load) := by
  unfold S4Homes.spill
  apply tail_bind
  · apply tail_forIn
    intro home acc
    split
    · exact tail_bind _ _ (tail_slot _ _ _ _) (fun _ => tail_pure _)
    · exact tail_pure _
  · intro _; exact tail_pure _

theorem tail_prepareArgument (ctx : S4Homes.Context) (callee : FunctionFrame) (param : Param) (arg : CallArg) :
    Tail (S4Homes.prepareArgument ctx callee param arg) := by
  unfold S4Homes.prepareArgument
  split
  all_goals (repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_expression _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_homePointer _ _ _
    | exact tail_bufferPart _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

theorem tail_call (ctx : S4Homes.Context) (path : List Nat) (continuation : ControlPoint)
    (destinations : List Name) (name : Name) (args : List CallArg) :
    Tail (S4Homes.call ctx path continuation destinations name args) := by
  unfold S4Homes.call
  repeat' (first
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_spill _ _
    | exact tail_freshLabel
    | exact tail_emit _
    | exact tail_slot _ _ _ _
    | exact tail_writeHome _ _ _ _
    | exact tail_prepareArgument _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (intro head tail; rfl))

attribute [local irreducible] S4Homes.expression

theorem tail_statement (ctx : S4Homes.Context) (path : List Nat) (exits : Exits)
    (continuation : ControlPoint) (stmt : Stmt) : Tail (S4Homes.statement ctx path exits continuation stmt) := by
  induction stmt generalizing path exits continuation
  all_goals rw [S4Homes.statement]
  all_goals (repeat' (first
    | assumption
    | apply_assumption
    | exact tail_pure _
    | exact tail_lift _
    | exact tail_freshLabel
    | exact tail_emit _
    | exact tail_addNode _ _ _ _ _ _
    | exact tail_expression _ _ _
    | exact tail_writeHome _ _ _ _
    | exact tail_slot _ _ _ _
    | exact tail_memoryAt _ _ _ _ _
    | exact tail_fieldAddress _ _ _ _
    | exact tail_call _ _ _ _ _ _
    | (refine tail_bind _ _ ?_ (fun value => ?_))
    | (refine tail_forIn _ _ _ (fun value acc => ?_))
    | apply tail_if
    | (dsimp only; split)
    | (intro head tail; rfl)))

#print axioms tail_statement
end Validator.Lower.FragmentV1.S4Homes.R3.Control
