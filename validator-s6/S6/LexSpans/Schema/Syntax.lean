import S6.LexSpans.Schema.Values
import S6.ScanLine.CalleeResult
import S6.ScanLine.Plain.Memory

/-!
[inferred] Every function callable from scan_line constructs no new records,
and every State field write names a declared State field.
-- @ref LLP 0002.003.001#8-the-s6-pilot — a checked schema closure for the actual source call graph.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false

def unsignedKind (_ : IntTy) : Bool := true

def ContextOK (context : Surface.Context) : Prop := ∀ pair ∈ context.locals, ValueOK pair.2
def BindingsOK (bindings : List (String × Val)) : Prop := ∀ pair ∈ bindings, ValueOK pair.2
def FlowOK : Surface.Flow → Prop | .returned value => ValueOK value | _ => True
def OptionOK : Option Val → Prop | none => True | some value => ValueOK value

def names : List String := ["letter","digit","hex","space","word","at","ident_end","vendor_end","punct",
  "threshold_digit","number_overflows","emit","frame","template_end","declaration","trimmed_end","scan_line"]

mutual
  def exprOK : Surface.Expr → Bool
    | .num kind _ => unsignedKind kind
    | .cast value kind => exprOK value && unsignedKind kind
    | .record .. | .recordIndex .. => false
    | .call name args => names.contains name && argsOK args
    | .unary _ e | .select e _ | .isNone e | .newline e | .index _ e | .element _ e _
    | .someSize e | .tryU32 e | .unwrap e | .group e => exprOK e
    | .matchNat value arms => exprOK value && armsOK arms
    | .conditional condition yes no => exprOK condition && exprOK yes && exprOK no
    | .binary _ lhs rhs => exprOK lhs && exprOK rhs
    | _ => true
  def argsOK : List Surface.Expr → Bool
    | [] => true
    | expr::rest => exprOK expr && argsOK rest
  def armsOK : List (Option Nat × Surface.Expr) → Bool
    | [] => true
    | (_,expr)::rest => exprOK expr && armsOK rest
end

def placeOK : Place → Bool
  | .field _ field => stateNames.contains field
  | .element _ index _ => exprOK index
  | _ => true

def modeOK (op : Option Op) (place : Place) : Bool :=
  match place with
  | .field _ field => !(sizeNames.contains field) || op == some .add || op == some .sub
  | _ => true

mutual
  def bodyOK : List Surface.Stmt → Bool
    | [] => true
    | stmt::rest => stmtOK stmt && bodyOK rest
  def stmtOK : Surface.Stmt → Bool
    | .set place e => placeOK place && modeOK none place && exprOK e
    | .addAssign place e => placeOK place && modeOK (some .add) place && exprOK e
    | .subAssign place e => placeOK place && modeOK (some .sub) place && exprOK e
    | .letMut _ e | .binding _ _ _ e
    | .assert_ e | .earlyReturn e | .result e => exprOK e
    | .invoke name args => names.contains name && argsOK args
    | .branch e yes no => exprOK e && bodyOK yes && bodyOK no
    | .elseIf e yes next => exprOK e && bodyOK yes && stmtOK next
    | .loop e inv rank body => exprOK e && exprOK inv && exprOK rank && bodyOK body
    | .annotatedLoop e inv rank body => exprOK e && argsOK inv && exprOK rank && bodyOK body
    | .forRange _ lo hi body => exprOK lo && exprOK hi && bodyOK body
    | _ => true
end

def TargetOK (target : Target) (op : Option Op) : Prop :=
  match target with
  | .field _ field => field ∈ stateNames ∧ (field ∈ sizeNames → op = some .add ∨ op = some .sub)
  | _ => True

def LhsOK (target : Target) (op : Option Op) (lhs : Val) : Prop :=
  match target with
  | .field _ field => op.isSome = true → field ∈ sizeNames → SizeValue lhs
  | _ => True

def WriteOK (target : Target) (value : Val) : Prop :=
  match target with
  | .field _ field => FieldType field value
  | _ => True

def unaryOK : UnaryAction → Prop
  | .cast kind => unsignedKind kind = true
  | _ => True

def loopOK (condition : Surface.Expr) (inv : List Surface.Expr) (rank : Surface.Expr)
    (body rest : List Surface.Stmt) : Prop :=
  exprOK condition = true ∧ argsOK inv = true ∧ exprOK rank = true ∧ bodyOK body = true ∧ bodyOK rest = true

def kontOK : Kont → Prop
  | .binding _ _ rest | .discard rest | .assertion rest => bodyOK rest = true
  | .assignment target op lhs rest => TargetOK target op ∧ ValueOK lhs ∧ LhsOK target op lhs ∧ bodyOK rest = true
  | .placeIndex _ _ _ rhs rest => exprOK rhs = true ∧ bodyOK rest = true
  | .returnValue => True
  | .branch yes no rest => bodyOK yes = true ∧ bodyOK no = true ∧ bodyOK rest = true
  | .whileInvariant e inv remaining rank body rest _ flow => loopOK e inv rank body rest ∧ argsOK remaining = true ∧ FlowOK flow
  | .whileTest e inv rank body rest _ | .whileRank e inv rank body rest _ | .whileBody e inv rank body rest _ => loopOK e inv rank body rest
  | .rangeLo _ hi body rest => exprOK hi = true ∧ bodyOK body = true ∧ bodyOK rest = true
  | .rangeHi _ lo body rest => ValueOK lo ∧ bodyOK body = true ∧ bodyOK rest = true
  | .rangeBody _ kind _ _ old body rest => unsignedKind kind = true ∧ OptionOK old ∧ bodyOK body = true ∧ bodyOK rest = true
  | .unary op => unaryOK op
  | .binaryLeft _ rhs => exprOK rhs = true
  | .binaryRight _ lhs => ValueOK lhs
  | .conditional yes no => exprOK yes = true ∧ exprOK no = true
  | .index _ _ whole => whole = false
  | .matchNat arms => armsOK arms = true
  | .recordField .. => False
  | .argument fn _ _ _ args bindings _ _ _ => bodyOK fn.body = true ∧ argsOK args = true ∧ BindingsOK bindings
  | .callReturn caller _ _ _ => ContextOK caller

def controlOK : Control → Prop
  | .statements body => bodyOK body = true
  | .expression expr => exprOK expr = true
  | .value value => ValueOK value
  | .flow flow => FlowOK flow
  | .failed _ => True

def StackOK (stack : List Kont) : Prop := ∀ k ∈ stack, kontOK k
def MachineOK (machine : Machine) : Prop := ContextOK machine.context ∧ controlOK machine.control ∧ StackOK machine.stack

theorem callable_body (lookup : fullProgram.find? (·.name == name) = some fn) (allowed : names.contains name = true) :
    bodyOK fn.body = true := by
  simp only [names,List.contains_cons,List.contains_nil,Bool.or_eq_true,beq_iff_eq,Bool.false_eq_true,or_false] at allowed
  rcases allowed with rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl
  all_goals have same : some fn = _ := lookup.symm
  all_goals dsimp only [fullProgram,List.find?] at same
  all_goals cases same
  all_goals cbv

end S6.LexSpans.Schema
