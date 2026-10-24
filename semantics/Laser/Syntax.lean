/-
The checked, handle-free test closure of Laser stage 0.
@ref LLP 0001.002#5-expressions-and-statements — expressions and control flow
@ref LLP 0001.018#313-determinism — left-to-right evaluation
Declaration identities are the checker's; execution and arithmetic are independent.
-/
namespace Laser
inductive IntKind where
  | i53 | i64 | u8 | size
  deriving Repr, BEq, Inhabited

inductive Literal where
  | int (kind : IntKind) (value : Int)
  | f64 (text : String)
  | bool (value : Bool)
  | str (utf8 : List Nat)
  | bytes (value : List Nat)
  | unit
  deriving Repr, Inhabited

inductive BinOp where
  | add | sub | mul | div | rem | eq | ne | lt | le | gt | ge
  | and | or | bitAnd | bitOr | bitXor | shl | shr
  deriving Repr, BEq, Inhabited

inductive Pattern where
  | wild
  | bind (id : Nat) (sub : Pattern)
  | lit (value : Literal)
  | range (lo hi : Int) (inclusive : Bool)
  | tuple (items : List Pattern)
  | variant (family : String) (tag : Nat) (items : List Pattern)
  | record (family : Nat) (fields : List (String × Pattern))
  deriving Repr, Inhabited

inductive Expr where
  | at (site : Nat × Nat × Nat) (value : Expr)
  | lit (value : Literal)
  | var (id : Nat)
  | tuple (items : List Expr)
  | list (items : List Expr)
  | variant (family : String) (tag : Nat) (name : String) (items : List Expr)
  -- @ref LLP 0001.002#42-composite-types — evaluate fields in source order, store in declared order
  | record (family : Nat) (layout : List String) (fields : List (String × Expr))
  | field (base : Expr) (name : String)
  | old (id : Nat)
  | nominal (family selfId : Nat) (predicate : Option Expr) (attempt : Bool) (value : Expr)
  | resource (family closeId : Nat) (layout : List String) (fields : List (String × Expr))
  | close (value : Expr)
  | cleanup (ids : List Nat) (items : List Expr)
  | call (id : Nat) (args : List Expr)
  | builtin (name : String) (args : List Expr)
  | index (base index : Expr)
  | neg (value : Expr)
  | not (value : Expr)
  | binary (op : BinOp) (left right : Expr)
  | toFloat (value : Expr)
  | cast (kind : IntKind) (value : Expr)
  | range (lo hi : Expr) (inclusive : Bool)
  | block (items : List Expr)
  | bind (pat : Pattern) (value : Expr)
  | assign (target : Expr) (op : Option BinOp) (value : Expr)
  | assert (cond : Expr) (message : Option Expr)
  | ifE (cond yes no : Expr)
  | matchE (value : Expr) (arms : List (Pattern × Option Expr × Expr))
  | forE (pat : Pattern) (iter body : Expr)
  | whileE (cond body : Expr)
  | loop (body : Expr)
  | whileSpec (label : Option String) (invariants : List Expr) (measure : Option Expr) (cond body : Expr)
  | forSpec (label : Option String) (invariants : List Expr) (measure : Option Expr) (pat : Pattern) (iter body : Expr)
  | loopAt (label : String) (body : Expr)
  | breakTo (label : String) (value : Expr)
  | continueTo (label : String)
  | ret (value : Expr)
  | breakE (value : Expr)
  | continueE
  | tryE (value : Expr)
  deriving Repr, Inhabited

def Expr.site : Expr → Option (Nat × Nat × Nat)
  | .at site _ => some site | _ => none
def Expr.unlocated : Expr → Expr
  | .at _ e => e.unlocated | e => e

def Expr.rooted : Expr → Bool
  | .at _ e => e.rooted
  | .var _ => true
  | .index base _ | .field base _ => base.rooted
  | _ => false

structure Function where
  id : Nat
  /-- Parameter identity, inout mode, and whether a default argument is borrowed. -/
  params : List (Nat × Bool × Bool)
  body : Expr
  decreases : Option Expr := .none
  requires : List Expr := []
  olds : List (Nat × Expr) := []
  resultId : Nat := 0
  ensures : List Expr := []
  deriving Repr, Inhabited

structure Test where
  name : String
  body : Expr
  deriving Repr, Inhabited

structure Program where
  functions : List Function
  tests : List Test
  deriving Repr, Inhabited
end Laser
