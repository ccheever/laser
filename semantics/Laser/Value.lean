import Laser.Syntax
import Laser.Binary64
import Lean.Data.Json

open Lean
namespace Laser

/-- Strings are UTF-8 byte sequences; construction validates, never replaces. -/
inductive Value where
  | int (kind : IntKind) (value : Int)
  | f64 (bits : Nat)
  | bool (value : Bool)
  | str (utf8 : List Nat)
  | bytes (value : List Nat)
  | unit
  | tuple (items : List Value)
  | list (items : List Value)
  | variant (family : String) (tag : Nat) (name : String) (items : List Value)
  | record (family : Nat) (fields : List (String × Value))
  | resource (id : Nat)
  | range (kind : IntKind) (lo hi : Int) (inclusive : Bool)
  deriving Repr, Inhabited

/-- Named portable failures of this slice. Exhaustion is separately unknown. -/
inductive Trap where
  | invariant | decreases
  | overflow | divideByZero | indexOutOfRange | unwrapNone | unwrapErr
  | accessConflict | iterInvalidated | unreachable | contract | refinement | resourceUnclosed | typeMismatch
  deriving Repr, BEq

def Trap.code : Trap → String
  | .invariant => "E_INVARIANT_FAILED"
  | .decreases => "E_DECREASES_FAILED"
  | .typeMismatch => "E_TYPE_MISMATCH"
  | .contract => "E_CONTRACT"
  | .refinement => "E_REFINEMENT"
  | .resourceUnclosed => "E_RESOURCE_UNCLOSED"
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
  | checkedFailure (reason : Trap) (values : List Value)
  | breakTo (label : String) (value : Value)
  | continueTo (label : String)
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
  -- i53's signed range needs 53 magnitude bits plus the sign, as in Pilot.
  -- @ref LLP 0001.002#6-numeric-semantics — counts are checked against the operand width; results still obey bounds
  | .i53 => 54
  | .size => 53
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
  | .f64 text =>
    if text.length > 10000 then .error (.unknown "float literal input budget exhausted")
    else match Binary64.parse text with
      | some b => .ok (.f64 b)
      | none => .error (.invalid "invalid float literal")
  | .int k n => checked k n
  | .bool b => .ok (.bool b)
  | .str bs => if validUtf8 bs then .ok (.str bs) else .error (.invalid "invalid UTF-8 literal")
  | .bytes bs => if bs.all (· < 256) then .ok (.bytes bs) else .error (.invalid "invalid byte")
  | .unit => .ok .unit

-- @ref LLP 0001.002#42-composite-types — exact structural equality; incomparable values cannot establish agreement
mutual
 def compareValue : Value → Value → Except Outcome Ordering
  | .unit, .unit => .ok .eq
  | .resource a, .resource b => .ok (compare a b)
  | .int k a, .int k' b => if k == k' then .ok (compare a b) else .error (.invalid "integer kind mismatch")
  | .bool a, .bool b => .ok (compare a b)
  | .str a, .str b | .bytes a, .bytes b => .ok (compare a b)
  | .list a, .list b | .tuple a, .tuple b => compareValues a b
  | .record a xs, .record b ys =>
    if a == b then compareFields xs ys else .error (.invalid "record family mismatch")
  | .variant fam a _ xs, .variant fam' b _ ys =>
    if fam != fam' then .error (.invalid "variant family mismatch")
    else match compare a b with | .eq => compareValues xs ys | o => .ok o
  | .range k a b inclusive, .range k' a' b' inclusive' =>
    if k != k' then .error (.invalid "range kind mismatch")
    else .ok (match compare a a' with
      | .eq => match compare b b' with | .eq => compare inclusive inclusive' | o => o
      | o => o)
  | .f64 _, .f64 _ => .error (.invalid "floats have no structural Ord")
  | _, _ => .error (.invalid "incomparable value constructors")
 def compareValues : List Value → List Value → Except Outcome Ordering
  | [], [] => .ok .eq
  | [], _ => .ok .lt
  | _, [] => .ok .gt
  | x :: xs, y :: ys => do
    match ← compareValue x y with | .eq => compareValues xs ys | o => return o
 def compareFields : List (String × Value) → List (String × Value) → Except Outcome Ordering
  | [], [] => .ok .eq
  | [], _ => .ok .lt
  | _, [] => .ok .gt
  | (name, x) :: xs, (name', y) :: ys => do
    if name != name' then throw (.invalid "record field mismatch")
    match ← compareValue x y with | .eq => compareFields xs ys | o => return o
end

mutual
 def equalValue : Value → Value → Bool
  | .unit, .unit => true
  | .resource a, .resource b => a == b
  | .int k a, .int k' b => k == k' && a == b
  | .f64 a, .f64 b => Binary64.eq a b
  | .bool a, .bool b => a == b
  | .str a, .str b | .bytes a, .bytes b => a == b
  | .range k a b inclusive, .range k' a' b' inclusive' =>
    k == k' && a == a' && b == b' && inclusive == inclusive'
  | .tuple a, .tuple b | .list a, .list b => equalValues a b
  | .record a xs, .record b ys => a == b && equalFields xs ys
  | .variant fam a _ xs, .variant fam' b _ ys => fam == fam' && a == b && equalValues xs ys
  | _, _ => false
 def equalValues : List Value → List Value → Bool
  | [], [] => true
  | a :: xs, b :: ys => equalValue a b && equalValues xs ys
  | _, _ => false
 def equalFields : List (String × Value) → List (String × Value) → Bool
  | [], [] => true
  | (name, a) :: xs, (name', b) :: ys => name == name' && equalValue a b && equalFields xs ys
  | _, _ => false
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
 def Value.json (isOpen : Nat → Bool) : Value → Lean.Json
  | .f64 b => Binary64.json b
  | .int _ n => if n.natAbs > 2^53-1 then toJson (toString n) else toJson n
  | .bool b => toJson b
  | .str bs => toJson (String.fromUTF8! (byteArray bs))
  | .bytes bs => toJson bs
  | .unit => .null
  | .list vs | .tuple vs => .arr (valuesJson isOpen vs).toArray
  | .record _ fs => Lean.Json.mkObj (fieldsJson isOpen fs)
  | .variant fam tag _ vs => Lean.Json.mkObj [("type", toJson (if fam.startsWith "enum:" then "enum" else fam)), ("variant", toJson tag), ("payload", .arr (valuesJson isOpen vs).toArray)]
  | .resource id => Lean.Json.mkObj [("resource", toJson id), ("open", toJson (isOpen id))]
  | .range _ a b inclusive => toJson [toString a, toString b, toString inclusive]
 def valuesJson (isOpen : Nat → Bool) : List Value → List Lean.Json
  | [] => []
  | v :: vs => v.json isOpen :: valuesJson isOpen vs
 def fieldsJson (isOpen : Nat → Bool) : List (String × Value) → List (String × Lean.Json)
  | [] => []
  | (name, v) :: fs => (name, v.json isOpen) :: fieldsJson isOpen fs
end
end Laser

namespace Laser

def IntKind.name : IntKind → String
  | .i53 => "i53" | .i64 => "i64" | .u8 => "u8" | .size => "size"
mutual
 def Value.evidence : Value → Json
  | .int k n => Json.mkObj [("kind", toJson "int"), ("type", toJson k.name), ("value", toJson (toString n))]
  | .f64 bits => evidenceNode "f64" (toJson (toString bits))
  | .bool b => evidenceNode "bool" (toJson b)
  | .str bs => evidenceNode "string" (toJson (String.fromUTF8! (byteArray bs)))
  | .bytes bs => evidenceNode "bytes" (toJson bs)
  | .unit => evidenceNode "unit" .null
  | .tuple xs => evidenceNode "tuple" (.arr (evidenceItems xs).toArray)
  | .list xs => evidenceNode "list" (.arr (evidenceItems xs).toArray)
  | .record family fs => Json.mkObj [("kind", toJson "record"), ("family", toJson family),
      ("value", .arr (evidenceFields fs).toArray)]
  | .variant family tag _ xs => Json.mkObj [("kind", toJson "variant"), ("family", toJson family),
      ("tag", toJson tag), ("value", .arr (evidenceItems xs).toArray)]
  | .range k lo hi inclusive => Json.mkObj [("kind", toJson "range"), ("type", toJson k.name),
      ("value", toJson ([toJson (toString lo), toJson (toString hi), toJson inclusive] : List Json))]
  | .resource _ => evidenceNode "unsupported-resource-result" .null
 def evidenceItems : List Value → List Json
  | [] => [] | x :: xs => x.evidence :: evidenceItems xs
 def evidenceFields : List (String × Value) → List Json
  | [] => [] | (name, v) :: xs => toJson ([toJson name, v.evidence] : List Json) :: evidenceFields xs
 def evidenceNode (kind : String) (value : Json) : Json := Json.mkObj [("kind", toJson kind), ("value", value)]
end
end Laser
