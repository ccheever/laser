import Blocks.Core
import Std.Tactic.BVDecide.Reflect
/-!
# Formulas: what the checker asks a solver, and what `Sums.lean` settles without one
-/
namespace Blocks
open Std.Tactic.BVDecide

/-! ## Words of unknown bits. The library has no comparison that gives a bit, and no choice. -/

abbrev V := BVExpr

def V.or (a b : V w) : V w := .bin a .or b
def V.and (a b : V w) : V w := .bin a .and b
def V.not (a : V w) : V w := .un .not a
def V.add (a b : V w) : V w := .bin a .add b
def V.bit (b : Bool) : V 1 := .const (BitVec.ofBool b)

/-- With one more bit in front, `x + 11…1` reaches that bit unless `x` is 0. -/
def V.eq (a b : V w) : V 1 :=
  .not (.extract w 1 (.add (.append (.const 0#1) (.bin a .xor b) rfl) (.append (.const 0#1) (.const (BitVec.allOnes w)) rfl) : V (1 + w)))

/-- `b - a - 1` is below zero if `b ≤ a`. -/
def V.lt (a b : V w) : V 1 :=
  .not (.extract w 1 (.add (.append (.const 0#1) b rfl) (.not (.append (.const 0#1) a rfl)) : V (1 + w)))

def V.pick (c : V 1) (a b : V w) : V w :=
  let m : V w := .replicate w c (by omega)
  .or (.and m a) (.and (.not m) b)

/-- `255 - b` is `~b`, and solvers don't see that quickly. -/
def V.sub (a b : V w) : V w := if a = .const (BitVec.allOnes w) then .not b else .add a (.add (.not b) (.const 1))

/-! What gets simpler when it is put together. Solvers and `Sums.lean` see less then, and find the same thing in both places. -/

/-- `V.eq` and `V.lt` begin with a `not` that belongs to them, so that one stays. -/
def V.no (a : V w) : V w :=
  match a with
  | .const v => .const (~~~v)
  | .un .not b => match b with
    | .extract .. => .not (.not b)
    | _ => b
  | _ => .not a
def V.both (a b : V w) : V w := if a = .const (BitVec.allOnes w) then b else if b = .const (BitVec.allOnes w) then a else .and a b
def V.either (a b : V w) : V w := if a = .const 0 then b else if b = .const 0 then a else .or a b
def V.other (a b : V w) : V w := if a = .const (BitVec.allOnes w) then .no b else if b = .const (BitVec.allOnes w) then .no a else .bin a .xor b

def V.op (o : Op) (a b : V w) : V w :=
  match o with
  | .add => .add a b
  | .sub => .sub a b
  | .mul => .bin a .mul b
  | .and => .both a b
  | .or => .either a b
  | .xor => .other a b

def V.anyOf (f : Nat → V 1) : Nat → V 1
  | 0 => .const 0
  | n + 1 => .or (anyOf f n) (f n)

def V.sumOf (f : Nat → V w) : Nat → V w
  | 0 => .const 0
  | n + 1 => .add (sumOf f n) (f n)

def V.firstOf (v : Nat) (f : Nat → V 1) : Nat → Nat → V v
  | 0, a => .const (BitVec.ofNat v a)
  | n + 1, a => .pick (f a) (.const (BitVec.ofNat v a)) (firstOf v f n (a + 1))

/-! And what puts words together. -/

def V.choose (c : V 1) (a b : V w) : V w := if c = .const 1 then a else if c = .const 0 then b else .pick c a b

/-- `v` bits from `s` on, out of the part that they are in. -/
def V.cut (s v : Nat) : {w : Nat} → V w → V v
  | w, e =>
    if h : s = 0 ∧ v = w then h.2 ▸ e else
    match e with
    | .const c => .const (c.extractLsb' s v)
    | .extract s' _ a => if s + v ≤ w then V.cut (s' + s) v a else .extract s v e
    | .append (r := r) a b _ => if s + v ≤ r then V.cut s v b else if r ≤ s then V.cut (s - r) v a else .extract s v e
    | _ => .extract s v e

/-- `a` above `b`. If they were neighbours before, they are again. -/
def V.cat {v w : Nat} (a : V v) (b : V w) : V (v + w) :=
  match a, b with
  | .const x, .const y => .const (x ++ y)
  | .extract (w := p) s _ x, .extract (w := q) t _ y =>
    if h : q = p then if x = h ▸ y ∧ s = t + w then V.cut t (v + w) x else .append a b rfl else .append a b rfl
  | _, _ => .append a b rfl

/-- The one with the smaller hash first, so that `a == b` is `b == a`. -/
def V.same (a b : V w) : V 1 := if hash b < hash a then .eq b a else .eq a b

/-! ## Questions -/

abbrev Q := BVLogicalExpr

def Q.is (a : V 1) : Q := .literal (.bin a .eq (.const 1#1))
def Q.differ (a b : V w) : Q := .not (.literal (.bin a .eq b))
def Q.and (a b : Q) : Q := .gate .and a b
/-- Byte by byte, because that is easier than all at once. -/
def Q.bytes (a b : V w) : List Q := (List.range ((w + 7) / 8)).map fun k => .differ (.extract (8 * k) 8 a) (.extract (8 * k) 8 b)
def Q.all (l : List Q) : Q := l.foldr Q.and (.const true)

end Blocks
