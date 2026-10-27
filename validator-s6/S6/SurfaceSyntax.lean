import Validator.Showcase.FragmentV1Relation

/-!
[inferred] A deliberately bounded source language for the frozen S6 fragment. Names,
parameter modes and source integer kinds are retained independently of the IR.
-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 source correspondence.
-/
namespace S6.Surface
open Validator.Showcase.FragmentV1

inductive IntTy where
  | u8 | u32 | size | i53 | i64
  deriving Repr, BEq, DecidableEq

def IntTy.width : IntTy → Width
  | .u8 => .w8 | .u32 => .w32 | .size | .i53 | .i64 => .w64

def IntTy.max : IntTy → Nat
  | .u8 => 255 | .u32 => 4294967295 | .size | .i53 => 9007199254740991 | .i64 => 9223372036854775807

/-- Pilot shift counts use the source kind, not its storage width (numbers.rs). -/
def IntTy.shiftBits : IntTy → Nat
  | .u8 => 8 | .u32 => 32 | .size => 53 | .i53 => 54 | .i64 => 64

def IntTy.text : IntTy → String
  | .u8 => "u8" | .u32 => "u32" | .size => "size" | .i53 => "i53" | .i64 => "i64"

inductive STy where
  | int (kind : IntTy) | bool | bytes | tokens | state | optionSize
  | named (name : String) | list (element : String)
  deriving Repr

def STy.text : STy → String
  | .int k => k.text | .bool => "bool" | .bytes => "[]u8"
  | .tokens => "List<Token>" | .state => "State" | .optionSize => "Option<size>"
  | .named n => n | .list n => "List<" ++ n ++ ">"

inductive Op where
  | add | sub | mul | eq | ne | lt | le | gt | ge | shl | shr | bitOr | andThen | orElse
  deriving Repr, BEq, DecidableEq

def Op.text : Op → String
  | .add => "+" | .sub => "-" | .mul => "*" | .eq => "==" | .ne => "!=" | .lt => "<"
  | .le => "<=" | .gt => ">" | .ge => ">=" | .shl => "<<" | .shr => ">>" | .bitOr => "|"
  | .andThen => "&&" | .orElse => "||"

def Op.precedence : Op → Nat
  | .orElse => 1 | .andThen => 2 | .eq | .ne => 3 | .lt | .le | .gt | .ge => 4
  | .bitOr => 5 | .shl | .shr => 6 | .add | .sub => 7 | .mul => 8

inductive Unary where
  | not | neg
  deriving Repr, BEq, DecidableEq

inductive Expr where
  | boolean (value : Bool)
  | unary (op : Unary) (value : Expr)
  | cast (value : Expr) (kind : IntTy)
  | isNone (value : Expr)
  | record (name : String) (fields : List (String × Expr × Bool))
  | recordIndex (buffer : String) (index : Expr)
  | select (value : Expr) (field : String)
  | matchNat (value : Expr) (arms : List (Option Nat × Expr))
  | newline (value : Expr)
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

/-- Parentheses preserve whole-root place identity, just as they preserve value
meaning. Projection inout places remain outside the frozen fragment. -/
def Expr.root? : Expr → Option String
  | .var n => some n | .group e | .newline e => e.root? | _ => none

/-- Assemble characters, then encode once. Repeated String.append forces large
ByteArray reductions in the kernel for full-function printer equalities. -/
def chars (s : String) : List Char := s.toList

def joinChars (separator : List Char) : List (List Char) → List Char
  | [] => [] | [s] => s | s :: ss => s ++ separator ++ joinChars separator ss

mutual
 def Expr.printCharsAt (prec : Nat) : Expr → List Char
  | .boolean b => chars (if b then "true" else "false")
  | .unary op e => chars (if op == .not then "!" else "-") ++ e.printCharsAt 9
  | .cast e k => e.printCharsAt 9 ++ chars " as " ++ chars k.text
  | .isNone e => e.printCharsAt 9 ++ chars ".is_none()"
  | .record n fs => chars n ++ chars " {" ++ joinChars (chars ", ") (printFieldsChars fs) ++ chars "}"
  | .recordIndex b i => chars b ++ chars "[" ++ i.printCharsAt 0 ++ chars "]"
  | .select e f => e.printCharsAt 9 ++ chars "." ++ chars f
  | .matchNat e arms => chars "match " ++ e.printCharsAt 0 ++ chars " {\n" ++
      joinChars (chars "\n") (printArmsChars arms) ++ chars "\n}"
  | .newline e => chars "\n" ++ e.printCharsAt prec
  | .var n => chars n
  | .num _ n => chars (toString n)
  | .field r f => chars r ++ chars "." ++ chars f
  | .len b => chars b ++ chars ".len()"
  | .index b i => chars b ++ chars "[" ++ i.printCharsAt 0 ++ chars "]"
  | .element b i f => chars b ++ chars "[" ++ i.printCharsAt 0 ++ chars "]." ++ chars f
  | .someSize v => chars "Some(" ++ v.printCharsAt 0 ++ chars ")"
  | .noneSize => chars "None"
  | .conditional c y n => chars "if " ++ c.printCharsAt 0 ++ chars " {\n" ++ y.printCharsAt 0 ++
      chars "\n} else {\n" ++ n.printCharsAt 0 ++ chars "\n}"
  | .binary op l r =>
    let text := l.printCharsAt op.precedence ++ chars " " ++ chars op.text ++
      (match r with | .newline _ => [] | _ => chars " ") ++ r.printCharsAt (op.precedence+1)
    if prec > op.precedence then chars "(" ++ text ++ chars ")" else text
  | .call n args => chars n ++ chars "(" ++ joinChars (chars ", ") (printArgsChars args) ++ chars ")"
  | .tryU32 a => chars "u32.try_from(" ++ a.printCharsAt 0 ++ chars ")"
  | .unwrap a => a.printCharsAt 9 ++ chars ".unwrap()"
  | .group a => chars "(" ++ a.printCharsAt 0 ++ chars ")"
 def printFieldsChars : List (String × Expr × Bool) → List (List Char)
  | [] => []
  | (n,e,pun) :: fs => (if pun then chars n else chars n ++ chars ": " ++ e.printCharsAt 0) :: printFieldsChars fs
 def printArmsChars : List (Option Nat × Expr) → List (List Char)
  | [] => []
  | (n,e) :: arms => (chars (match n with | none => "_" | some n => toString n) ++
      chars " => " ++ e.printCharsAt 0 ++ chars ",") :: printArmsChars arms
 def printArgsChars : List Expr → List (List Char)
  | [] => [] | e :: es => e.printCharsAt 0 :: printArgsChars es
end

def Expr.printAt (prec : Nat) (e : Expr) : String := String.ofList (e.printCharsAt prec)
def Expr.print (e : Expr) : String := e.printAt 0
def printArgs (args : List Expr) : List String := (printArgsChars args).map String.ofList

inductive Place where
  | local (name : String)
  | field (record field : String)
  | element (buffer : String) (index : Expr) (field : String)
  deriving Repr

def Place.print : Place → String
  | .local n => n | .field r f => r ++ "." ++ f
  | .element b i f => b ++ "[" ++ i.print ++ "]." ++ f

inductive Stmt where
  | assert_ (condition : Expr)
  | forRange (name : String) (begin end_ : Expr) (body : List Stmt)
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
 def Stmt.printChars : Stmt → List Char
  | .assert_ e => chars "assert " ++ e.printCharsAt 0
  | .forRange n lo hi body => chars "for " ++ chars n ++ chars " in " ++ lo.printCharsAt 0 ++
      chars ".." ++ hi.printCharsAt 0 ++ chars " {\n" ++ printStmtsChars body ++ chars "\n}"
  | .letMut n v => chars "let mut " ++ chars n ++ chars " = " ++ v.printCharsAt 0
  | .binding m n ty v => chars "let " ++ chars (if m then "mut " else "") ++ chars n ++
      (match ty with | none => [] | some t => chars ": " ++ chars t.text) ++ chars " = " ++ v.printCharsAt 0
  | .invoke n args => Expr.printCharsAt 0 (.call n args)
  | .earlyReturn v => chars "return " ++ v.printCharsAt 0
  | .breakLoop => chars "break"
  | .continueLoop => chars "continue"
  | .subAssign p v => chars p.print ++ chars " -= " ++ v.printCharsAt 0
  | .annotatedLoop c inv rank body => chars "while " ++ c.printCharsAt 0 ++
      (inv.flatMap (fun e => chars " invariant " ++ e.printCharsAt 0)) ++
      chars " decreases " ++ rank.printCharsAt 0 ++ chars " {\n" ++ printStmtsChars body ++ chars "\n}"
  | .elseIf c y n => chars "if " ++ c.printCharsAt 0 ++ chars " {\n" ++ printStmtsChars y ++
      chars "\n} else " ++ n.printChars
  | .set p v => chars p.print ++ chars " = " ++ v.printCharsAt 0
  | .addAssign p v => chars p.print ++ chars " += " ++ v.printCharsAt 0
  | .branch c y n => chars "if " ++ c.printCharsAt 0 ++ chars " {\n" ++ printStmtsChars y ++ chars "\n}" ++
      (if n.isEmpty then [] else chars " else {\n" ++ printStmtsChars n ++ chars "\n}")
  | .loop c inv rank body => chars "while " ++ c.printCharsAt 0 ++ chars " invariant " ++ inv.printCharsAt 0 ++
      chars " decreases " ++ rank.printCharsAt 0 ++ chars " {\n" ++ printStmtsChars body ++ chars "\n}"
  | .result v => v.printCharsAt 0
 def printStmtsChars : List Stmt → List Char
  | [] => [] | [s] => s.printChars | s :: ss => s.printChars ++ chars "\n" ++ printStmtsChars ss
end

def Stmt.print (s : Stmt) : String := String.ofList s.printChars
def printStmts (ss : List Stmt) : String := String.ofList (printStmtsChars ss)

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
  public_ : Bool := false
  effects : List String := []
  deriving Repr

def Function.print (f : Function) : String := String.ofList (
  chars (if f.public_ then "pub " else "") ++ chars "fn " ++ chars f.name ++ chars "(" ++
  joinChars (chars ", ") (f.params.map (fun p => chars p.print)) ++ chars ")" ++
  (match f.result with | none => [] | some t => chars " -> " ++ chars t.text) ++
  (if f.effects.isEmpty then [] else chars " ! {" ++ joinChars (chars ", ") (f.effects.map chars) ++ chars "}") ++
  chars " {\n" ++ printStmtsChars f.body ++ chars "\n}")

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
