import Validator.Showcase.Fragment

/-!
[inferred] S2 named, scalarized IR. S1's embedding stays unchanged.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — explicit typed operations.
-/
namespace Validator.Showcase.FragmentV1
abbrev Name := String

inductive Width where
  | w8 | w16 | w32 | w64
  deriving Repr, DecidableEq, BEq

def Width.bits : Width → Nat
  | .w8 => 8 | .w16 => 16 | .w32 => 32 | .w64 => 64

inductive Signedness where
  | unsigned | signed
  deriving Repr, DecidableEq, BEq

/-- Source metadata does not change arithmetic; source range checks are explicit. -/
inductive SourceKind where
  | machine | size | i53
  deriving Repr, DecidableEq, BEq

inductive Ty where
  | bool
  | int (width : Width) (sign : Signedness) (source : SourceKind := .machine)
  | lane128
  deriving Repr, DecidableEq, BEq

inductive Value where
  | bool (value : Bool)
  | bits (width : Width) (value : BitVec width.bits)
  | lane128 (value : V128)
  deriving Repr, DecidableEq

structure Local where
  name : Name
  ty : Ty
  root : Name
  deriving Repr, DecidableEq

structure Site where
  file : String := ""
  line : Nat := 0
  column : Nat := 0
  inlineFrames : List String := []
  deriving Repr, DecidableEq, Inhabited

inductive BinOp where
  | add | sub | mul | div | rem | and | or | xor | shl | shr
  | eq | ne | lt | le | gt | ge
  deriving Repr, DecidableEq, BEq

inductive UnOp where
  | neg | not | ctz | clz
  deriving Repr, DecidableEq, BEq

inductive LaneOp where
  | splat | eq | gt | ge | and | or | bic | not | tbl | shrn4
  | fromHalves | low64 | high64
  | extract (index : Fin 16)
  | shr (amount : Fin 8)
  | ext (offset : Fin 16)
  deriving Repr, DecidableEq

/-- No loads or calls in expressions: their preparation is printed statements. -/
inductive Expr where
  | local (name : Name)
  | lit (value : Value)
  | len (buffer : Name)
  | unary (op : UnOp) (sign : Signedness) (arg : Expr)
  | binary (op : BinOp) (sign : Signedness) (lhs rhs : Expr)
  | andThen (lhs rhs : Expr)
  | orElse (lhs rhs : Expr)
  | boolNot (arg : Expr)
  | cast (width : Width) (sign : Signedness) (arg : Expr)
  | inRange (sign : Signedness) (arg : Expr) (lo hi : Int)
  | safe (op : BinOp) (sign : Signedness) (lhs rhs : Expr) (lo hi : Int)
  | lane (op : LaneOp) (args : List Expr)
  deriving Repr

inductive Origin where
  | source | entry | invariant (loopName : Name)
  deriving Repr, DecidableEq

structure Fact where
  name : Name
  proposition : Expr
  origin : Origin
  site : Site
  deriving Repr

inductive Check where
  | guard (site : Site) (code : String)
  | fact (name : Name) (origin : Origin) (site : Site)
  deriving Repr, DecidableEq

structure Field where
  name : Name
  offset : Nat
  ty : Ty
  deriving Repr, DecidableEq

structure Layout where
  name : Name
  stride : Nat
  alignment : Nat
  fields : List Field
  deriving Repr, DecidableEq

inductive BufferRole where
  | source | tokens | refusals | levels | saved | frames | constant
  deriving Repr, DecidableEq, BEq

structure BufferParam where
  name : Name
  layout : Name
  writable : Bool
  deriving Repr, DecidableEq

inductive Param where
  | value (localName : Name)
  | inout (localNames : List Name)
  | buffer (spec : BufferParam)
  deriving Repr, DecidableEq

inductive CallArg where
  | value (expr : Expr)
  | inout (localNames : List Name)
  | buffer (name : Name)
  deriving Repr

structure Clause where
  proposition : Expr
  site : Site
  deriving Repr

structure LoopAnn where
  name : Name
  invariants : List Clause
  rank : Expr
  site : Site
  rankChecks : List Clause := []
  extraRanks : List Clause := []
  iterationInvariants : List Clause := []
  deriving Repr

inductive Stmt where
  | skip
  | assign (dst : Name) (value : Expr)
  | seq (first second : Stmt)
  | guard (condition : Expr) (site : Site) (code : String)
  | fact (fact : Fact)
  | invariant (clause : Clause)
  | checkAccess (buffer : Name) (index : Expr) (fields : List Name) (write : Bool) (check : Check)
  | loadLane (dst buffer : Name) (byteOffset : Expr) (check : Check)
  | storeLane (buffer : Name) (byteOffset value : Expr) (check : Check)
  | load (dst buffer : Name) (index : Expr) (field : Name) (check : Check)
  | store (buffer : Name) (index : Expr) (field : Name) (value : Expr) (check : Check)
  | ite (prep : Stmt) (condition : Expr) (yes no : Stmt)
  | while (prep : Stmt) (condition : Expr) (annotation : LoopAnn) (body : Stmt)
  | call (dst : List Name) (function : Name) (args : List CallArg) (site : Site)
  | ret (values : List Expr)
  | breakLoop
  | continueLoop
  deriving Repr

def block (stmts : List Stmt) : Stmt := stmts.foldr .seq .skip

structure Function where
  name : Name
  declarationId : String
  locals : List Local
  params : List Param
  results : List Ty
  body : Stmt
  deriving Repr

structure Constant where
  name : Name
  bytes : List Byte
  alignment : Nat
  deriving Repr, DecidableEq

structure EntryBinding where
  function : Name
  source : Name
  logicalLength : Name
  tokens : Name
  tokenCapacity : Name
  refusals : Name
  levels : Name
  saved : Name
  frameArea : Name
  frameBytes : Nat
  frameAlignment : Nat := 8
  maxInput : Nat := 16777214
  paddingBytes : Nat := 64
  paddingByte : Byte := 10
  levelCount : Nat := 5793
  levelStride : Nat := 16
  deriving Repr, DecidableEq

structure Provenance where
  format : String := "fragment-v1"
  sourceRevision : String
  semanticsHash : String
  relationHash : String
  primitiveIdentities : List String := []
  elaborations : List String := []
  deriving Repr, DecidableEq

structure Program where
  provenance : Provenance
  layouts : List Layout
  constants : List Constant
  functions : List Function
  entry : EntryBinding
  deriving Repr

/-- Immutable descriptor; region identity survives forwarding. -/
structure Buffer where
  name : Name
  region : Name
  role : BufferRole
  base : Addr
  length : Nat
  layout : Name
  writable : Bool
  deriving Repr, DecidableEq

inductive AnnotationKind where
  | fact | invariant | rank | decrease
  deriving Repr, DecidableEq

inductive Outcome where
  | normal
  | returned (values : List Value)
  | guardFailure (site : Site) (code : String)
  | annotationFailure (kind : AnnotationKind) (site : Site)
  | exhausted
  | malformed (message : String)
  deriving Repr, DecidableEq

structure Access where
  region : Name
  role : BufferRole
  write : Bool
  addr : Addr
  bytes : Nat
  site : Site
  deriving Repr, DecidableEq

end Validator.Showcase.FragmentV1
