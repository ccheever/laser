/- [inferred] Draft binary64 conversion model, using exact naturals and
round-to-nearest, ties-to-even. No Pilot or host floating arithmetic is called.
@ref LLP 0001.002#6-numeric-semantics — binary64 has IEEE comparisons
-/
import Lean.Data.Json
import Laser.Syntax
namespace Laser.Binary64

def signBit : Nat := 2^63
def infinity : Nat := 2047 * 2^52
def nan : Nat := infinity + 2^51
def negative (b : Nat) : Bool := b ≥ signBit
def magnitude (b : Nat) : Nat := b % signBit
def isNaN (b : Nat) : Bool := magnitude b > infinity
def isInfinite (b : Nat) : Bool := magnitude b == infinity
def neg (b : Nat) : Nat := if negative b then b - signBit else b + signBit

def roundEven (n d : Nat) : Nat :=
  let q := n / d
  let r := n % d
  if 2*r > d || (2*r == d && q % 2 == 1) then q+1 else q

def scale2 (n d : Nat) (e : Int) : Nat × Nat :=
  if e ≥ 0 then (n * 2^e.toNat, d) else (n, d * 2^(-e).toNat)

def encode (minus : Bool) (n d : Nat) : Nat := Id.run do
  let sign := if minus then signBit else 0
  if n == 0 then return sign
  let guess : Int := (n.log2 : Int) - (d.log2 : Int)
  let (a, b) := scale2 n d (-guess)
  let e := if a < b then guess - 1 else guess
  if e > 1023 then return sign + infinity
  let (a, b) := scale2 n d (if e < -1022 then 1074 else 52-e)
  let q := roundEven a b
  let bits := if e < -1022 then q else ((e+1023).toNat - 1) * 2^52 + q
  return sign + min bits infinity

def ratio (bits : Nat) : Nat × Nat :=
  let b := magnitude bits
  let e : Nat := b / 2^52
  let f := b % 2^52
  scale2 (if e == 0 then f else 2^52+f) 1 (if e == 0 then -1074 else (e : Int)-1075)

def digits (s : String) : Bool := !s.isEmpty && s.toList.all (fun c => '0' ≤ c && c ≤ '9')

/-- Strict JSON decimal grammar, retaining sign even for zero. -/
def decimal (text : String) : Option (Bool × Nat × Int) := do
  let minus := text.startsWith "-"
  let text := if minus then text.drop 1 |>.toString else text
  let exps := (text.replace "E" "e").splitOn "e"
  if exps.length > 2 then none else do
  let mantissa ← exps[0]?
  let e ← if exps.length == 1 then some 0 else do
    let t ← exps[1]?
    let minus := t.startsWith "-"
    let unsigned := if minus || t.startsWith "+" then t.drop 1 |>.toString else t
    if !digits unsigned then none else do
      let n ← unsigned.toNat?
      pure (if minus then -(n : Int) else n)
  let parts := mantissa.splitOn "."
  if parts.length > 2 then none else do
  let whole ← parts[0]?
  if !digits whole || (whole.length > 1 && whole.startsWith "0") then none else do
  let frac := (parts[1]?).getD ""
  if parts.length == 2 && !digits frac then none else do
  let n ← (whole ++ frac).toNat?
  return (minus, n, e - (frac.length : Int))

def parse (s : String) : Option Nat := do
  let (minus, n, e) ← decimal s
  if n == 0 then return if minus then signBit else 0
  -- Input work is bounded separately by the primitive adapter.
  if e > 4000 then return (if minus then signBit else 0) + infinity
  if e < -14000 then return if minus then signBit else 0
  if e ≥ 0 then return encode minus (n * 10^e.toNat) 1
  else return encode minus n (10^(-e).toNat)

/-- IEEE equality/ordering are partial at NaN; zero signs compare equal. -/
def eq (a b : Nat) : Bool :=
  !isNaN a && !isNaN b && (a == b || (magnitude a == 0 && magnitude b == 0))
def lt (a b : Nat) : Bool :=
  if isNaN a || isNaN b || eq a b then false
  else if negative a != negative b then negative a
  else if negative a then magnitude a > magnitude b else magnitude a < magnitude b

def arithmetic (op : BinOp) (a b : Nat) : Nat := Id.run do
  if isNaN a || isNaN b then return nan
  let minus := negative a != negative b
  let signed (s : Bool) (m : Nat) := (if s then signBit else 0) + m
  if op == .sub then return ← pure (add a (neg b))
  if op == .add then return add a b
  if op == .mul then
    if (isInfinite a && magnitude b == 0) || (isInfinite b && magnitude a == 0) then return nan
    if isInfinite a || isInfinite b then return signed minus infinity
    let (n, d) := ratio a
    let (m, e) := ratio b
    return encode minus (n*m) (d*e)
  if op == .div then
    if (isInfinite a && isInfinite b) || (magnitude a == 0 && magnitude b == 0) then return nan
    if isInfinite a || magnitude b == 0 then return signed minus infinity
    if isInfinite b then return signed minus 0
    let (n, d) := ratio a
    let (m, e) := ratio b
    return encode minus (n*e) (d*m)
  if op == .rem then
    if isInfinite a || magnitude b == 0 then return nan
    if isInfinite b then return a
    let (n, d) := ratio a
    let (m, e) := ratio b
    let q := (n*e)/(d*m)
    return encode (negative a) (n*e-q*m*d) (d*e)
  return nan
where
  add (a b : Nat) : Nat := Id.run do
    if isInfinite a && isInfinite b && negative a != negative b then return nan
    if isInfinite a then return a
    if isInfinite b then return b
    let (n, d) := ratio a
    let (m, e) := ratio b
    let x : Int := if negative a then -(n : Int) else n
    let y : Int := if negative b then -(m : Int) else m
    let sum := x*e + y*d
    return encode (sum < 0 || (sum == 0 && negative a && negative b)) sum.natAbs (d*e)

def fixedDecimal (n : Nat) (scale : Int) : String :=
  let ds := toString n
  if scale ≥ 0 then ds ++ String.ofList (List.replicate scale.toNat '0')
  else
    let places := (-scale).toNat
    let ds := if ds.length ≤ places then String.ofList (List.replicate (places + 1 - ds.length) '0') ++ ds else ds
    let cut := ds.length - places
    let left := String.ofList (ds.toList.take cut)
    let right := String.ofList ((ds.toList.drop cut).reverse.dropWhile (· == '0')).reverse
    if right.isEmpty then left else left ++ "." ++ right

/-- Search shortest round-tripping decimal, then expand it without exponent
notation, as the core Display surface requires. Ties use an even last digit. -/
def format (bits : Nat) : String := Id.run do
  if isNaN bits then return "NaN"
  let sign := if negative bits then "-" else ""
  if isInfinite bits then return sign ++ "inf"
  if magnitude bits == 0 then return sign ++ "0"
  let (n, d) := ratio bits
  let guess : Int := ((toString n).length : Int) - ((toString d).length : Int)
  let below := if guess ≥ 0 then n < d * 10^guess.toNat else n * 10^(-guess).toNat < d
  let e := if below then guess-1 else guess
  for precision in List.range 17 do
    let scale := e - (precision : Int)
    let (a, b) := if scale ≥ 0 then (n, d * 10^scale.toNat) else (n * 10^(-scale).toNat, d)
    let q := a / b
    -- At powers of two the rounding interval is asymmetric: the nearest
    -- decimal may miss it while the other adjacent decimal round-trips.
    let nearest := roundEven a b
    let other := if nearest == q then q+1 else q
    for digits in [nearest, other] do
      let candidate := fixedDecimal digits scale
      if parse candidate == some (magnitude bits) then return sign ++ candidate
  return sign ++ fixedDecimal (roundEven (n * 10^17) d) (-17)

def json (bits : Nat) : Lean.Json :=
  if isNaN bits || isInfinite bits then Lean.toJson (format bits)
  else (Lean.Json.parse (format bits)).toOption.getD Lean.Json.null
end Laser.Binary64
