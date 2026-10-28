import S6.ScanLine.RecordTransport.Calls

/-!
[inferred] Every runtime continuation component is retained. Only source values
and captured contexts may differ, through record field lookup correspondence.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source machine relation for the local record adapter.
-/
namespace S6.ScanLine.RecordTransport
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

inductive FlowRel : Surface.Flow → Surface.Flow → Prop where
  | normal : FlowRel .normal .normal
  | returned (value : ValueRel x y) : FlowRel (.returned x) (.returned y)
  | break_ : FlowRel .breakLoop .breakLoop
  | continue_ : FlowRel .continueLoop .continueLoop

inductive ControlRel : Control → Control → Prop where
  | statements (body : List Surface.Stmt) : ControlRel (.statements body) (.statements body)
  | expression (expr : Surface.Expr) : ControlRel (.expression expr) (.expression expr)
  | value (related : ValueRel x y) : ControlRel (.value x) (.value y)
  | flow (related : FlowRel x y) : ControlRel (.flow x) (.flow y)
  | failed (error : Surface.Error) : ControlRel (.failed error) (.failed error)

inductive KontRel : Kont → Kont → Prop where
  | binding : KontRel (.binding name mut rest) (.binding name mut rest)
  | placeIndex : KontRel (.placeIndex buffer field op rhs rest) (.placeIndex buffer field op rhs rest)
  | assignment (value : ValueRel x y) : KontRel (.assignment target op x rest) (.assignment target op y rest)
  | discard : KontRel (.discard rest) (.discard rest)
  | returnValue : KontRel .returnValue .returnValue
  | assertion : KontRel (.assertion rest) (.assertion rest)
  | branch : KontRel (.branch yes no rest) (.branch yes no rest)
  | whileInvariant (flow : FlowRel a b) :
      KontRel (.whileInvariant condition inv remaining rank body rest prev a) (.whileInvariant condition inv remaining rank body rest prev b)
  | whileTest : KontRel (.whileTest condition inv rank body rest prev) (.whileTest condition inv rank body rest prev)
  | whileRank : KontRel (.whileRank condition inv rank body rest prev) (.whileRank condition inv rank body rest prev)
  | whileBody : KontRel (.whileBody condition inv rank body rest prev) (.whileBody condition inv rank body rest prev)
  | rangeLo : KontRel (.rangeLo name hi body rest) (.rangeLo name hi body rest)
  | rangeHi (value : ValueRel x y) : KontRel (.rangeHi name x body rest) (.rangeHi name y body rest)
  | rangeBody (old : FieldRel x y) : KontRel (.rangeBody name kind cursor limit x body rest) (.rangeBody name kind cursor limit y body rest)
  | unary : KontRel (.unary op) (.unary op)
  | binaryLeft : KontRel (.binaryLeft op rhs) (.binaryLeft op rhs)
  | binaryRight (value : ValueRel x y) : KontRel (.binaryRight op x) (.binaryRight op y)
  | conditional : KontRel (.conditional yes no) (.conditional yes no)
  | index : KontRel (.index buffer field whole) (.index buffer field whole)
  | matchNat : KontRel (.matchNat arms) (.matchNat arms)
  | recordField (bindings : BindingsRel left right) : KontRel (.recordField name left rest) (.recordField name right rest)
  | argument (bindings : BindingsRel left right) :
      KontRel (.argument fn param actual params args left copies reservations loans)
        (.argument fn param actual params args right copies reservations loans)
  | callReturn (contexts : ContextRel left right) : KontRel (.callReturn left copies loans ro) (.callReturn right copies loans ro)

abbrev StackRel := ListRel KontRel

structure MachineRel (left right : Machine) : Prop where
  control : ControlRel left.control right.control
  context : ContextRel left.context right.context
  stack : StackRel left.stack right.stack
  loans : left.localLoans = right.localLoans
  readonly : left.readonly = right.readonly

theorem flow_refl : FlowRel flow flow := by cases flow <;> constructor; exact .same _
theorem kont_refl : KontRel k k := by
  cases k <;> constructor
  all_goals first | exact .same _ | exact flow_refl | exact option_refl | exact bindings_refl | exact context_refl

theorem stack_refl : StackRel stack stack := by
  induction stack with
  | nil => exact .nil
  | cons k rest ih => exact .cons kont_refl ih

theorem next (related : MachineRel left right) (controls : ControlRel a b) :
    MachineRel (left.next a) (right.next b) :=
  ⟨controls,related.context,related.stack,related.loans,related.readonly⟩

theorem push (related : MachineRel left right) (konts : KontRel a b) :
    MachineRel (left.push a expr) (right.push b expr) :=
  ⟨.expression _,related.context,.cons konts related.stack,related.loans,related.readonly⟩

theorem accept (related : MachineRel left right) (values : EvalRel ValueRel a b) :
    MachineRel (left.accept a) (right.accept b) := by
  cases values with
  | error error => exact next related (.failed error)
  | ok h => exact next related (.value h)

#print axioms kont_refl
end S6.ScanLine.RecordTransport
