import Tile.Q4

namespace Tile.Scalar

-- @ref LLP 0010#574-if-the-tile-compiler-is-built — [inferred] executable reference arithmetic, separate from device refinement.

inductive Element where
  | f32 | f16 | bf16 | i32 | u8 | q4b32
  deriving DecidableEq, Repr, BEq

/-- Floating values carry raw bits, including signaling NaNs and signed zero.
Integers carry their unsigned storage word. Packed values carry wire bytes.
The input boundary checks word widths and the eighteen-byte block length. -/
inductive Value where
  | word (element : Element) (bits : Nat)
  | packed (bytes : List Nat)
  deriving DecidableEq, Repr, BEq

def Value.element : Value → Element
  | .word e _ => e
  | .packed _ => .q4b32

def zero : Element → Value
  | .q4b32 => .packed (List.replicate 18 0)
  | e => .word e 0

def sign (w : Nat) : Bool := decide (w / 2^31 % 2 = 1)
def exp32 (w : Nat) : Nat := w / 2^23 % 256
def frac32 (w : Nat) : Nat := w % 2^23
def nan (w : Nat) : Bool := exp32 w == 255 && frac32 w != 0
def inf (w : Nat) : Bool := exp32 w == 255 && frac32 w == 0
def isZero (w : Nat) : Bool := w % 2^31 == 0
def signBit (s : Bool) : Nat := if s then 2^31 else 0
def infinity (s : Bool) : Nat := signBit s + 0x7f800000
def canonical (w : Nat) : Nat := if nan w then 0x7fc00000 else w
def negate (w : Nat) : Nat := w ^^^ 2^31

def unpack32 (w : Nat) : Binary.Number :=
  ⟨sign w, if exp32 w = 0 then frac32 w else 2^23 + frac32 w,
    if exp32 w = 0 then -149 else (exp32 w : Int) - 150⟩

def scaleNat (n : Nat) (e : Int) : Nat :=
  if e ≥ 0 then n * 2^e.toNat else n / 2^(-e).toNat

/-- Pack a representable finite dyadic; callers round before packing. -/
def pack32 (x : Binary.Number) : Nat :=
  let s := signBit x.negative
  if x.significand = 0 then s else
  let top := x.exponent + (x.significand.log2 : Int)
  if top < -126 then s + scaleNat x.significand (x.exponent + 149)
  else s + (top + 127).toNat * 2^23 +
    (scaleNat x.significand (23 - (x.significand.log2 : Int)) - 2^23)

def rounded (x : Binary.Number) : Nat :=
  match Binary.round32 x with
  | none => infinity x.negative
  | some y => pack32 y

def addExact (x y : Binary.Number) : Binary.Number :=
  let e := min x.exponent y.exponent
  let a := Binary.signed x * (2 : Int)^(x.exponent - e).toNat
  let b := Binary.signed y * (2 : Int)^(y.exponent - e).toNat
  let z := a + b
  ⟨decide (z < 0) || (z == 0 && x.negative && y.negative), z.natAbs, e⟩

/-- RNE addition, including exact cancellation and the IEEE zero sign rule. -/
def add32 (a b : Nat) : Nat :=
  if nan a || nan b then 0x7fc00000
  else if inf a && inf b && sign a != sign b then 0x7fc00000
  else if inf a then a else if inf b then b
  else rounded (addExact (unpack32 a) (unpack32 b))

/-- The product is rounded separately from any subsequent addition. -/
def mul32 (a b : Nat) : Nat :=
  let s := sign a ^^ sign b
  if nan a || nan b || (inf a && isZero b) || (isZero a && inf b) then 0x7fc00000
  else if inf a || inf b then infinity s
  else rounded (Binary.mul (unpack32 a) (unpack32 b))

def roundRatio (n d : Nat) : Nat :=
  let q := n / d
  let r := n % d
  if 2*r > d || (2*r == d && q % 2 == 1) then q+1 else q

/-- Round the exact rational quotient directly to its fp32 binade (or the
subnormal lattice). This avoids approximating 1/b or double rounding. -/
def divFinite (x y : Binary.Number) : Nat :=
  if x.significand = 0 then signBit (x.negative ^^ y.negative) else
  let m := x.significand
  let n := y.significand
  let guess := (m.log2 : Int) - (n.log2 : Int)
  let below := if guess ≥ 0 then m < n * 2^guess.toNat
    else m * 2^(-guess).toNat < n
  let top := x.exponent - y.exponent + guess - (if below then 1 else 0)
  let e := max (-149) (top - 23)
  let shift := x.exponent - y.exponent - e
  let q := if shift ≥ 0 then roundRatio (m * 2^shift.toNat) n
    else roundRatio m (n * 2^(-shift).toNat)
  rounded ⟨x.negative ^^ y.negative, q, e⟩

def div32 (a b : Nat) : Nat :=
  let s := sign a ^^ sign b
  if nan a || nan b || (inf a && inf b) || (isZero a && isZero b) then 0x7fc00000
  else if inf a || isZero b then infinity s
  else if inf b then signBit s
  else divFinite (unpack32 a) (unpack32 b)

def leFinite (a b : Nat) : Bool :=
  let x := unpack32 a
  let y := unpack32 b
  let e := min x.exponent y.exponent
  decide (Binary.signed x * (2 : Int)^(x.exponent-e).toNat ≤
    Binary.signed y * (2 : Int)^(y.exponent-e).toNat)

def max32 (a b : Nat) : Nat :=
  if nan a || nan b then 0x7fc00000
  else if isZero a && isZero b then a &&& b
  else if inf a then (if sign a then b else a)
  else if inf b then (if sign b then a else b)
  else if leFinite a b then b else a

/-- Bit conversions preserve payloads; arithmetic canonicalization is separate. -/
def halfTo32 (w : Nat) : Nat :=
  let s := if w / 32768 % 2 = 1 then 2^31 else 0
  let e := w / 1024 % 32
  let f := w % 1024
  if e = 31 then s + 0x7f800000 + f * 8192
  else pack32 (Q4.halfSpec w)

def toHalf (w : Nat) : Nat :=
  let s := if sign w then 32768 else 0
  let e := exp32 w
  let f := frac32 w
  if e = 255 then s + 0x7c00 + (if f = 0 then 0 else max 1 (f / 8192))
  else if e > 142 then s + 0x7c00
  else if e < 102 then s
  else if e < 113 then s + Binary.roundShift (f + 2^23) (126-e)
  else s + (e-112)*1024 + Binary.roundShift f 13

def toBfloat (w : Nat) : Nat :=
  if nan w then w / 65536 ||| (if w / 65536 % 128 = 0 then 1 else 0)
  else ((w + 0x7fff + (w / 65536 % 2)) % 2^32) / 65536

def signed32 (w : Nat) : Int :=
  if w < 2^31 then (w : Int) else (w : Int) - 2^32

def wrap (z : Int) (width : Nat) : Nat := (z % (2 : Int)^width).toNat

def asFloat : Value → Except String Nat
  | .word .f32 w => .ok w
  | .word .f16 w => .ok (halfTo32 w)
  | .word .bf16 w => .ok (w * 65536)
  | .word .i32 w => .ok (rounded (Binary.ofInt (signed32 w)))
  | .word .u8 w => .ok (rounded (Binary.ofInt w))
  | _ => .error "packed arithmetic"

def trunc32 (w : Nat) : Int :=
  let x := unpack32 w
  let n := scaleNat x.significand x.exponent
  if x.negative then -(n : Int) else n

def saturate (w : Nat) (lo hi : Int) : Int :=
  if nan w then 0
  else if inf w then (if sign w then lo else hi)
  else max lo (min hi (trunc32 w))

def fromFloat (w : Nat) : Element → Except String Value
  | .f32 => .ok (.word .f32 w)
  | .f16 => .ok (.word .f16 (toHalf w))
  | .bf16 => .ok (.word .bf16 (toBfloat w))
  | .i32 => .ok (.word .i32 (wrap (saturate w (-2^31) (2^31-1)) 32))
  | .u8 => .ok (.word .u8 (saturate w 0 255).toNat)
  | .q4b32 => .error "convert to packed"

def convert (v : Value) (to : Element) : Except String Value := do
  if v.element = to then return v
  match v, to with
  | .word .i32 w, .u8 => return .word .u8 (w % 256)
  | .word .u8 w, .i32 => return .word .i32 w
  | _, _ => fromFloat (← asFloat v) to

inductive BinOp where
  | add | sub | mul | div | max
  deriving DecidableEq, Repr, BEq

def binary (op : BinOp) (a b : Value) : Except String Value := do
  if a.element != b.element then throw "binary type mismatch"
  match a, b with
  | .word .i32 x, .word .i32 y | .word .u8 x, .word .u8 y =>
    let isI := a.element == .i32
    let x := if isI then signed32 x else (x : Int)
    let y := if isI then signed32 y else (y : Int)
    let z ← match op with
      | .add => pure (x+y)
      | .sub => pure (x-y)
      | .mul => pure (x*y)
      | .max => pure (max x y)
      | .div => if y = 0 then throw "E_DIV_ZERO" else pure (x.tdiv y)
    return .word a.element (wrap z (if isI then 32 else 8))
  | _, _ =>
    let x ← asFloat a
    let y ← asFloat b
    let z := match op with
      | .add => add32 x y
      | .sub => add32 x (negate y)
      | .mul => mul32 x y
      | .div => div32 x y
      | .max => max32 x y
    fromFloat (canonical z) a.element

def canonicalValue (v : Value) : Except String Value :=
  match v.element with
  | .f32 | .f16 | .bf16 => do fromFloat (canonical (← asFloat v)) v.element
  | _ => .ok v

def block (bytes : List Nat) : Q4.Block := fun i => ⟨bytes[i.val]!.mod 256, Nat.mod_lt _ (by decide)⟩

instance (w : Nat) : Decidable (Q4.Finite16 w) :=
  inferInstanceAs (Decidable (Q4.exponent16 w < 31))

/-- The finite branch reuses the proved Q4 implementation, hence Q4.decode;
nonfinite scales use the explicit IEEE multiplication above. -/
def dequant (bytes : List Nat) (i : Fin 32) : Nat :=
  let b := block bytes
  if Q4.Finite16 (Q4.scaleWord b) then
    match Q4.implementation b i with
    | some x => pack32 x
    | none => infinity false
  else mul32 (halfTo32 (Q4.scaleWord b))
    (rounded (Binary.ofInt (Q4.centered (Q4.nibbleSpec b i))))

theorem dequant_uses_decode (bytes : List Nat) (i : Fin 32)
    (hf : Q4.Finite16 (Q4.scaleWord (block bytes))) :
    (Q4.implementation (block bytes) i).map Binary.value = some (Q4.decode (block bytes) i) :=
  Q4.implementation_eq_spec _ _ hf

theorem dequant_finite (bytes : List Nat) (i : Fin 32)
    (hf : Q4.Finite16 (Q4.scaleWord (block bytes))) :
    dequant bytes i = pack32 (Binary.mul (Q4.halfSpec (Q4.scaleWord (block bytes)))
      (Binary.ofInt (Q4.centered (Q4.nibbleSpec (block bytes) i)))) := by
  simp [dequant, hf, Q4.dequantization_exact _ _ hf]

end Tile.Scalar
