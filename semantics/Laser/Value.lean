import Laser.Syntax
import Lean.Data.Json

open Lean
namespace Laser

/-- Strings are UTF-8 byte sequences; construction validates, never replaces. -/
inductive Value where
  | int (kind : IntKind) (value : Int)
  | bool (value : Bool)
  | str (utf8 : List Nat)
  | bytes (value : List Nat)
  | unit
  | tuple (items : List Value)
  | list (items : List Value)
  | variant (family : String) (tag : Nat) (name : String) (items : List Value)
  | record (family : Nat) (fields : List (String × Value))
  | range (kind : IntKind) (lo hi : Int) (inclusive : Bool)
  deriving Repr, Inhabited

/-- Named portable failures of this slice. Exhaustion is separately unknown. -/
inductive Trap where
  | overflow | divideByZero | indexOutOfRange | unwrapNone | unwrapErr
  | accessConflict | iterInvalidated | unreachable
  deriving Repr, BEq

def Trap.code : Trap → String
  | .overflow => "E_OVERFLOW"
  | .divideByZero => "E_DIVIDE_BY_ZERO"
  | .indexOutOfRange => "E_INDEX_OUT_OF_RANGE"
  | .unwrapNone => "E_UNWRAP_NONE"
  | .unwrapErr => "E_UNWRAP_ERR"
  | .accessConflict => "E_ACCESS_CONFLICT"
  | .iterInvalidated => "E_ITER_INVALIDATED"
  | .unreachable => "E_UNREACHABLE"

inductive Outcome where
  | trap (reason : Trap)
  | failed (values : List Value)
  | unknown (reason : String)
  | invalid (reason : String)
  | ret (value : Value)
  | breakE (value : Value)
  | continueE
  deriving Repr

-- @ref LLP 0001.002#41-primitive-types — portable exact ranges
def IntKind.bounds : IntKind → Int × Int
  | .i53 => (-(2^53-1), 2^53-1)
  | .i64 => (-(2^63), 2^63-1)
  | .u8 => (0, 255)
  | .size => (0, 2^53-1)

def IntKind.bits : IntKind → Nat
  | .i53 | .size => 53
  | .i64 => 64
  | .u8 => 8

def checked (k : IntKind) (n : Int) : Except Outcome Value :=
  if k.bounds.1 ≤ n && n ≤ k.bounds.2 then .ok (.int k n) else .error (.trap .overflow)

def byteArray (ns : List Nat) : ByteArray := ⟨(ns.map UInt8.ofNat).toArray⟩

/-- RFC 3629: restricted leading second bytes exclude overlongs, surrogates,
and scalars above U+10FFFF. The remaining continuations are 80..BF. -/
def validUtf8 : List Nat → Bool
  | [] => true
  | a :: xs =>
    if a < 128 then validUtf8 xs
    else if 194 ≤ a && a ≤ 223 then
      match xs with
      | b :: rest => 128 ≤ b && b ≤ 191 && validUtf8 rest
      | _ => false
    else if 224 ≤ a && a ≤ 239 then
      match xs with
      | b :: c :: rest =>
        (if a == 224 then 160 ≤ b && b ≤ 191
         else if a == 237 then 128 ≤ b && b ≤ 159
         else 128 ≤ b && b ≤ 191) && 128 ≤ c && c ≤ 191 && validUtf8 rest
      | _ => false
    else if 240 ≤ a && a ≤ 244 then
      match xs with
      | b :: c :: d :: rest =>
        (if a == 240 then 144 ≤ b && b ≤ 191
         else if a == 244 then 128 ≤ b && b ≤ 143
         else 128 ≤ b && b ≤ 191) &&
        128 ≤ c && c ≤ 191 && 128 ≤ d && d ≤ 191 && validUtf8 rest
      | _ => false
    else false

def literal : Literal → Except Outcome Value
  | .int k n => checked k n
  | .bool b => .ok (.bool b)
  | .str bs => if validUtf8 bs then .ok (.str bs) else .error (.invalid "invalid UTF-8 literal")
  | .bytes bs => if bs.all (· < 256) then .ok (.bytes bs) else .error (.invalid "invalid byte")
  | .unit => .ok .unit

mutual
 def compareValue : Value → Value → Ordering
  | .int _ a, .int _ b => compare a b
  | .bool a, .bool b => compare a b
  | .str a, .str b | .bytes a, .bytes b => compare a b
  | .list a, .list b | .tuple a, .tuple b => compareValues a b
  | .record a xs, .record b ys =>
    match compare a b with | .eq => compareFields xs ys | o => o
  | .variant _ a _ xs, .variant _ b _ ys =>
    match compare a b with | .eq => compareValues xs ys | o => o
  | _, _ => .eq
 def compareValues : List Value → List Value → Ordering
  | [], [] => .eq
  | [], _ => .lt
  | _, [] => .gt
  | x :: xs, y :: ys => match compareValue x y with | .eq => compareValues xs ys | o => o
 def compareFields : List (String × Value) → List (String × Value) → Ordering
  | [], [] => .eq
  | [], _ => .lt
  | _, [] => .gt
  | (_, x) :: xs, (_, y) :: ys =>
    match compareValue x y with | .eq => compareFields xs ys | o => o
end

def none : Value := .variant "Option" 0 "None" []
def some (v : Value) : Value := .variant "Option" 1 "Some" [v]
def ok (v : Value) : Value := .variant "Result" 0 "Ok" [v]
def err (v : Value) : Value := .variant "Result" 1 "Err" [v]

def Value.asBool : Value → Except Outcome Bool
  | .bool b => .ok b
  | _ => .error (.invalid "expected bool")
def Value.asNat : Value → Except Outcome Nat
  | .int _ n => if n < 0 then .error (.trap .indexOutOfRange) else .ok n.toNat
  | _ => .error (.invalid "expected integer index")

mutual
 def Value.json : Value → Lean.Json
  | .int _ n => if n.natAbs > 2^53-1 then toJson (toString n) else toJson n
  | .bool b => toJson b
  | .str bs => toJson (String.fromUTF8! (byteArray bs))
  | .bytes bs => toJson bs
  | .unit => .null
  | .list vs | .tuple vs => .arr (valuesJson vs).toArray
  | .record _ fs => Lean.Json.mkObj (fieldsJson fs)
  | .variant fam tag _ vs => Lean.Json.mkObj [("type", toJson (if fam.startsWith "enum:" then "enum" else fam)), ("variant", toJson tag), ("payload", .arr (valuesJson vs).toArray)]
  | .range _ a b inclusive => toJson [toString a, toString b, toString inclusive]
 def valuesJson : List Value → List Lean.Json
  | [] => []
  | v :: vs => v.json :: valuesJson vs
 def fieldsJson : List (String × Value) → List (String × Lean.Json)
  | [] => []
  | (name, v) :: fs => (name, v.json) :: fieldsJson fs
end
end Laser
