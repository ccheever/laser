import Validator.Showcase.FragmentV1Relation

/-!
[inferred] A deliberately bounded source language for the S6 pilot. Names,
parameter modes and source integer kinds are retained independently of the IR.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 source correspondence.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1

inductive IntTy where
  | u8 | u32 | size | i53
  deriving Repr, BEq

def IntTy.width : IntTy → Width
  | .u8 => .w8 | .u32 => .w32 | .size | .i53 => .w64

def IntTy.max : IntTy → Nat
  | .u8 => 255 | .u32 => 4294967295 | .size | .i53 => 9007199254740991

/-- Pilot shift counts use the source kind, not its storage width (numbers.rs). -/
def IntTy.shiftBits : IntTy → Nat
  | .u8 => 8 | .u32 => 32 | .size => 53 | .i53 => 54

def IntTy.text : IntTy → String
  | .u8 => "u8" | .u32 => "u32" | .size => "size" | .i53 => "i53"

inductive STy where
  | int (kind : IntTy) | bool | bytes | tokens | state | optionSize
  deriving Repr

def STy.text : STy → String
  | .int k => k.text | .bool => "bool" | .bytes => "[]u8"
  | .tokens => "List<Token>" | .state => "State" | .optionSize => "Option<size>"

inductive Op where
  | add | sub | eq | ne | lt | le | ge | shl | bitOr | andThen | orElse
  deriving Repr, BEq

def Op.text : Op → String
  | .add => "+" | .sub => "-" | .eq => "==" | .ne => "!=" | .lt => "<"
  | .le => "<=" | .ge => ">=" | .shl => "<<" | .bitOr => "|"
  | .andThen => "&&" | .orElse => "||"

def Op.precedence : Op → Nat
  | .orElse => 1 | .andThen => 2 | .eq | .ne => 3 | .lt | .le | .ge => 4
  | .bitOr => 5 | .shl => 6 | .add | .sub => 7

inductive Expr where
  | var (name : String)
  | num (kind : IntTy) (n : Nat)
  | field (record field : String)
  | len (buffer : String)
  | index (buffer : String) (index : Expr)
  | element (buffer : String) (index : Expr) (field : String)
  | someSize (value : Expr)
  | noneSize
  | conditional (condition yes no : Expr)
  | binary (op : Op) (lhs rhs : Expr)
  | call (name : String) (args : List Expr)
  | tryU32 (arg : Expr)
  | unwrap (arg : Expr)
  | group (arg : Expr)
  deriving Repr

mutual
 def Expr.printAt (prec : Nat) : Expr → String
  | .var n => n
  | .num _ n => toString n
  | .field r f => r ++ "." ++ f
  | .len b => b ++ ".len()"
  | .index b i => b ++ "[" ++ i.printAt 0 ++ "]"
  | .element b i f => b ++ "[" ++ i.printAt 0 ++ "]." ++ f
  | .someSize v => "Some(" ++ v.printAt 0 ++ ")"
  | .noneSize => "None"
  | .conditional c y n => "if " ++ c.printAt 0 ++ " {\n" ++ y.printAt 0 ++
      "\n} else {\n" ++ n.printAt 0 ++ "\n}"
  | .binary op l r =>
    let text := l.printAt op.precedence ++ " " ++ op.text ++ " " ++ r.printAt (op.precedence+1)
    if prec > op.precedence then "(" ++ text ++ ")" else text
  | .call n args => n ++ "(" ++ String.intercalate ", " (printArgs args) ++ ")"
  | .tryU32 a => "u32.try_from(" ++ a.printAt 0 ++ ")"
  | .unwrap a => a.printAt 9 ++ ".unwrap()"
  | .group a => "(" ++ a.printAt 0 ++ ")"
 def printArgs : List Expr → List String
  | [] => [] | e :: es => e.printAt 0 :: printArgs es
end

def Expr.print (e : Expr) : String := e.printAt 0

inductive Place where
  | local (name : String)
  | field (record field : String)
  | element (buffer : String) (index : Expr) (field : String)
  deriving Repr

def Place.print : Place → String
  | .local n => n | .field r f => r ++ "." ++ f
  | .element b i f => b ++ "[" ++ i.print ++ "]." ++ f

inductive Stmt where
  | letMut (name : String) (value : Expr)
  | binding (mutable_ : Bool) (name : String) (type : Option STy) (value : Expr)
  | invoke (name : String) (args : List Expr)
  | earlyReturn (value : Expr)
  | breakLoop | continueLoop
  | subAssign (place : Place) (value : Expr)
  | annotatedLoop (condition : Expr) (invariants : List Expr) (rank : Expr) (body : List Stmt)
  | elseIf (condition : Expr) (yes : List Stmt) (next : Stmt)
  | set (place : Place) (value : Expr)
  | addAssign (place : Place) (value : Expr)
  | branch (condition : Expr) (yes no : List Stmt)
  | loop (condition invariant rank : Expr) (body : List Stmt)
  | result (value : Expr)
  deriving Repr

mutual
 def Stmt.print : Stmt → String
  | .letMut n v => "let mut " ++ n ++ " = " ++ v.print
  | .binding m n ty v => "let " ++ (if m then "mut " else "") ++ n ++
      (match ty with | none => "" | some t => ": " ++ t.text) ++ " = " ++ v.print
  | .invoke n args => Expr.print (.call n args)
  | .earlyReturn v => "return " ++ v.print
  | .breakLoop => "break"
  | .continueLoop => "continue"
  | .subAssign p v => p.print ++ " -= " ++ v.print
  | .annotatedLoop c inv rank body => "while " ++ c.print ++
      String.join (inv.map (fun e => " invariant " ++ e.print)) ++
      " decreases " ++ rank.print ++ " {\n" ++ printStmts body ++ "\n}"
  | .elseIf c y n => "if " ++ c.print ++ " {\n" ++ printStmts y ++ "\n} else " ++ n.print
  | .set p v => p.print ++ " = " ++ v.print
  | .addAssign p v => p.print ++ " += " ++ v.print
  | .branch c y n => "if " ++ c.print ++ " {\n" ++ printStmts y ++ "\n}" ++
      (if n.isEmpty then "" else " else {\n" ++ printStmts n ++ "\n}")
  | .loop c inv rank body => "while " ++ c.print ++ " invariant " ++ inv.print ++
      " decreases " ++ rank.print ++ " {\n" ++ printStmts body ++ "\n}"
  | .result v => v.print
 def printStmts : List Stmt → String
  | [] => "" | [s] => s.print | s :: ss => s.print ++ "\n" ++ printStmts ss
end

structure Param where
  name : String
  type : STy
  inout_ : Bool := false
  deriving Repr

def Param.print (p : Param) : String :=
  (if p.inout_ then "inout " else "") ++ p.name ++ ": " ++ p.type.text

structure Function where
  name : String
  params : List Param
  result : Option STy
  body : List Stmt
  deriving Repr

def Function.print (f : Function) : String :=
  "fn " ++ f.name ++ "(" ++ String.intercalate ", " (f.params.map Param.print) ++ ")" ++
  (match f.result with | none => "" | some t => " -> " ++ t.text) ++
  " {\n" ++ printStmts f.body ++ "\n}"

structure RecordDecl where
  name : String
  public_ : Bool
  derives : List String
  fields : List (String × STy)

def RecordDecl.print (d : RecordDecl) : String :=
  "#[derive(" ++ String.intercalate ", " d.derives ++ ")]\n" ++
  (if d.public_ then "pub " else "") ++ "value type " ++ d.name ++ " = {\n" ++
  String.intercalate "\n" (d.fields.map (fun (n,t) => n ++ ": " ++ t.text ++ ",")) ++ "\n}"

end S6.Surface
