import S4Homes.Recipe.CallRows.OperandShape
import S4Homes.Recipe.CallRows.Contracts
import S4Homes.R3.Build

/-!
[observed] Port of S3 recipeCall-metadata writer laws with option-controlled home leaves.
-- @ref LLP 0002.003#118-s4-the-route — identify the saved recipeCall in the configured manifest.
-/
namespace Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume.Metadata
open R3
open Showcase.FragmentV1 FragmentV1Alloc
open Encode (Item)
set_option backward.isDefEq.respectTransparency false
def NoCalls (action : Build α) : Prop :=
  ∀ input value output, action.run input = .ok (value, output) → output.calls = input.calls

theorem calls_pure (value : α) : NoCalls (pure value) := by
  intro input result output run
  cases run
  rfl

theorem calls_error (error : CompileError) : NoCalls (throw error : Build α) := by
  intro input result output run
  cases run

theorem calls_lift (action : LowerM α) : NoCalls (monadLift action : Build α) := by
  intro input result output run
  cases action with
  | error e => cases run
  | ok value => cases run; rfl

theorem calls_emit (item : Item) : NoCalls (emit item) := by
  intro input value output run
  cases run
  rfl

theorem calls_freshLabel : NoCalls freshLabel := by
  intro input value output run
  cases run
  rfl

theorem calls_addNode (ctx : Context) (path : List Nat) (source : ControlPoint)
    (startLabel endLabel : String) (exits : Exits) :
    NoCalls (addNode ctx path source startLabel endLabel exits) := by
  intro input value output run
  cases run
  rfl

theorem calls_bind (action : Build α) (next : α → Build β)
    (first : NoCalls action) (last : ∀ value, NoCalls (next value)) : NoCalls (action >>= next) := by
  intro input result output run
  obtain ⟨value, middle, initial, final⟩ := R3.run_bind_ok run
  exact (last value middle result output final).trans (first input value middle initial)

theorem calls_if (condition : Prop) [Decidable condition] (yes no : Build α)
    (hy : NoCalls yes) (hn : NoCalls no) : NoCalls (if condition then yes else no) := by
  split <;> assumption

theorem calls_forIn (xs : List α) (initial : β) (body : α → β → Build (ForInStep β))
    (h : ∀ value acc, NoCalls (body value acc)) : NoCalls (forIn xs initial body) := by
  induction xs generalizing initial with
  | nil => exact calls_pure _
  | cons value xs ih =>
    rw [List.forIn_cons]
    exact calls_bind _ _ (h value initial) (fun step => by
      cases step with
      | done result => exact calls_pure _
      | yield result => exact ih result)

attribute [local irreducible] NoCalls

theorem calls_constant (dst : Arm64.Reg) (value : Addr) : NoCalls (constant dst value) := by
  unfold constant
  apply calls_bind _ _ (calls_emit _)
  intro _
  simp only [Std.Legacy.Range.forIn_eq_forIn_range']
  apply calls_bind
  · apply calls_forIn
    intro k acc
    split
    · exact calls_bind _ _ (calls_emit _) (fun _ => calls_pure _)
    · exact calls_pure _
  · intro _; exact calls_pure _

theorem calls_memoryAt (load : Bool) (size : Arm64.Size) (rt base : Arm64.Reg)
    (offset : Nat) : NoCalls (memoryAt load size rt base offset) := by
  unfold memoryAt
  split
  · exact calls_emit _
  · exact calls_bind _ _ (calls_constant _ _) (fun _ =>
      calls_bind _ _ (calls_emit _) (fun _ => calls_emit _))

theorem calls_slot (load : Bool) (r : Arm64.Reg) (frame : FunctionFrame) (offset : Nat) :
    NoCalls (slot load r frame offset) := calls_memoryAt _ _ _ _ _

theorem calls_normalize (r : Arm64.Reg) (ty : Ty) : NoCalls (normalize r ty) := by
  unfold normalize
  split
  · exact calls_emit _
  · exact calls_pure _

theorem calls_signedExtend (r : Arm64.Reg) (ty : Ty) (sign : Signedness) :
    NoCalls (signedExtend r ty sign) := by
  unfold signedExtend
  split
  · exact calls_emit _
  · exact calls_pure _

theorem calls_readHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    NoCalls (readHome options frame home dst) := by
  unfold readHome
  repeat' first
    | exact calls_pure _
    | exact calls_emit _
    | exact calls_lift _
    | exact calls_slot _ _ _ _
    | exact calls_memoryAt _ _ _ _ _
    | refine calls_bind _ _ ?_ (fun _ => ?_)
    | apply calls_if
    | split

theorem calls_writeHome (options : LoweringOptions) (frame : FunctionFrame) (home : Home) (src : Arm64.Reg) :
    NoCalls (writeHome options frame home src) := by
  unfold writeHome
  repeat' first
    | exact calls_pure _
    | exact calls_emit _
    | exact calls_lift _
    | exact calls_slot _ _ _ _
    | exact calls_memoryAt _ _ _ _ _
    | refine calls_bind _ _ ?_ (fun _ => ?_)
    | apply calls_if
    | split

theorem calls_bufferPart (ctx : Context) (buffer : Name) (length : Bool) (dst : Arm64.Reg) :
    NoCalls (bufferPart ctx buffer length dst) := by
  unfold bufferPart
  dsimp only
  split
  · exact calls_error _
  · split
    · split
      · exact calls_constant _ _
      · exact calls_emit _
    · exact calls_bind _ _ (calls_lift _) (fun _ => calls_slot _ _ _ _)

theorem calls_rhs (ctx : Context) (depth : Nat) (rhs : Expr)
    (recursive : NoCalls (recipeExpression ctx (depth+1) rhs)) :
    NoCalls (rhsAction ctx depth rhs) := by
  have fallback : NoCalls (do
      slot false 0 ctx.frame (ctx.frame.temporaries[depth]!)
      recipeExpression ctx (depth+1) rhs
      move 1 0
      slot true 0 ctx.frame (ctx.frame.temporaries[depth]!)) :=
    calls_bind _ _ (calls_slot _ _ _ _) (fun _ =>
      calls_bind _ _ recursive (fun _ =>
        calls_bind _ _ (calls_emit _) (fun _ => calls_slot _ _ _ _)))
  unfold rhsAction
  cases rhs with
  | lit value => cases value <;> first | exact calls_constant _ _ | exact fallback
  | «local» name =>
    dsimp only
    split
    · exact calls_bind _ _ (calls_lift _) (fun _ => calls_readHome _ _ _ _)
    · exact fallback
  | len buffer =>
    dsimp only
    split
    · exact calls_bufferPart _ _ _ _
    · exact fallback
  | _ => exact fallback

set_option maxHeartbeats 2000000
attribute [local irreducible] recipeExpression

theorem calls_expression (ctx : Context) (depth : Nat) (expr : Expr) :
    NoCalls (recipeExpression ctx depth expr) := by
  cases expr with
  | «local» name =>
    rw [recipeExpression]
    split
    · exact calls_error _
    · exact calls_bind _ _ (calls_lift _) (fun _ => calls_readHome _ _ _ _)
  | lit value =>
    cases value <;> rw [recipeExpression] <;> split <;>
      first | exact calls_constant _ _ | (exact calls_error _)
  | len buffer =>
    rw [recipeExpression]
    split
    · exact calls_error _
    · exact calls_bufferPart _ _ _ _
  | unary op sign arg =>
    have ha := calls_expression ctx (depth+1) arg
    rw [recipeExpression]
    split
    · exact calls_error _
    · cases op
      all_goals (repeat' (first
        | assumption
        | exact calls_pure _
        | exact calls_emit _
        | exact calls_lift _
        | exact calls_normalize _ _
        | exact calls_signedExtend _ _ _
        | (refine calls_bind _ _ ?_ (fun value => ?_))
        | apply calls_if
        | (dsimp only; split)))
  | binary op sign lhs rhs =>
    have ha := calls_expression ctx (depth+1) lhs
    have hb := calls_expression ctx (depth+1) rhs
    have operand := calls_rhs ctx depth rhs hb
    have suffix : NoCalls (binarySuffix ctx op sign lhs) := by
      unfold binarySuffix
      refine calls_bind _ _ (calls_lift _) (fun ty => ?_)
      cases op
      all_goals repeat' first
        | exact calls_pure _
        | exact calls_emit _
        | exact calls_lift _
        | exact calls_error _
        | exact calls_normalize _ _
        | exact calls_signedExtend _ _ _
        | refine calls_bind _ _ ?_ (fun _ => ?_)
        | split
    rw [binary_shape]
    repeat' first
      | assumption
      | exact calls_pure _
      | exact calls_lift _
      | exact calls_error _
      | refine calls_bind _ _ ?_ (fun _ => ?_)
      | split
  | andThen lhs rhs | orElse lhs rhs =>
    all_goals have ha := calls_expression ctx (depth+1) lhs
    all_goals have hb := calls_expression ctx (depth+1) rhs
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (exact calls_error _)
    all_goals (repeat' (first
      | assumption
      | exact calls_pure _
      | exact calls_emit _
      | exact calls_freshLabel
      | (refine calls_bind _ _ ?_ (fun value => ?_))))
  | boolNot arg | cast width sign arg | inRange sign arg lo hi =>
    all_goals have ha := calls_expression ctx (depth+1) arg
    all_goals rw [recipeExpression]
    all_goals split
    all_goals try (exact calls_error _)
    all_goals (repeat' (first
      | assumption
      | exact calls_pure _
      | exact calls_emit _
      | exact calls_lift _
      | exact calls_constant _ _
      | exact calls_normalize _ _
      | exact calls_signedExtend _ _ _
      | exact calls_freshLabel
      | (refine calls_bind _ _ ?_ (fun value => ?_))
      | apply calls_if
      | (dsimp only; split)))
  | safe op sign lhs rhs lo hi | lane op values =>
    all_goals rw [recipeExpression]
    all_goals split <;> (exact calls_error _)
termination_by structural expr

theorem calls_spill (frame : FunctionFrame) (load : Bool) : NoCalls (spill frame load) := by
  unfold spill
  apply calls_bind
  · apply calls_forIn
    intro home acc
    split
    · exact calls_bind _ _ (calls_slot _ _ _ _) (fun _ => calls_pure _)
    · exact calls_pure _
  · intro _; exact calls_pure _

theorem calls_homePointer (frame : FunctionFrame) (home : Home) (dst : Arm64.Reg) :
    NoCalls (homePointer frame home dst) := by
  unfold homePointer
  split
  · exact calls_slot _ _ _ _
  · exact calls_bind _ _ (calls_constant _ _) (fun _ => calls_emit _)

theorem calls_prepareArgument (ctx : Context) (callee : FunctionFrame)
    (param : Param) (arg : CallArg) : NoCalls (recipePrepareArgument ctx callee param arg) := by
  cases param <;> cases arg <;> simp only [recipePrepareArgument]
  all_goals (repeat' (first
    | exact calls_pure _
    | exact calls_emit _
    | exact calls_lift _
    | exact calls_expression _ _ _
    | exact calls_slot _ _ _ _
    | exact calls_bufferPart _ _ _ _
    | exact calls_homePointer _ _ _
    | apply calls_forIn
    | apply calls_bind
    | (intro value)
    | split
    | (unfold NoCalls; intro input value output run; cases run)))

theorem calls_fieldAddress (ctx : Context) (buffer : Name) (layout : Layout) (field : Field) :
    NoCalls (fieldAddress ctx buffer layout field) := by
  unfold fieldAddress
  refine calls_bind _ _ (calls_constant _ _) (fun _ => ?_)
  refine calls_bind _ _ (calls_emit _) (fun _ => ?_)
  refine calls_bind _ _ (calls_bufferPart _ _ _ _) (fun _ => ?_)
  refine calls_bind _ _ (calls_emit _) (fun _ => ?_)
  split
  · exact calls_bind _ _ (calls_constant _ _) (fun _ => calls_emit _)
  · exact calls_pure _


#print axioms calls_expression

end Validator.Lower.FragmentV1.S4Homes.Recipe.CallRows.ReturnResume.Metadata
