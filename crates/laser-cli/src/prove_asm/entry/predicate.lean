-- @ref LLP 0049.017.013.010#predicate-effects
namespace Local

-- Both expressions refer to the incoming register versions. A writer
-- constructs a new snapshot even if its data destination is dead.
structure Snapshot where
  zero : E
  borrow : Option (E × Nat) := none

inductive PredicateOp where
  | compare (a k : Nat)
  | mark (op : MathOp) (d a : Nat) (immediate : Bool) (b : Nat)
  | select (d a b : Nat) (eq : Bool)
  | inc (d a b : Nat) (eq : Bool)
  deriving DecidableEq

namespace PredicateOp

def decode (w : Nat) : Option PredicateOp := do
  let d := w%32
  let a := w/32%32
  let b := w/65536%32
  let k := w/1024%4096
  let fields := 32*a+d
  let args := 65536*b+fields
  guard (d < 16)
  if w = 0x1a800400 + args ∨ w = 0x1a801400 + args then
    guard ((a < 16 ∨ a = 31) ∧ (b < 16 ∨ b = 31))
    return .inc d a b (w = 0x1a800400 + args)
  guard (a < 16)
  if w = 0x31000000 + k*1024 + fields then return .mark .plus d a true k
  if w = 0x71000000 + k*1024 + fields then return .mark .minus d a true k
  guard (b < 16)
  if w = 0x2b000000 + args then return .mark .plus d a false b
  if w = 0x6b000000 + args then return .mark .minus d a false b
  guard (w = 0x6a000000 + args)
  return .mark .band d a false b

def keeps : PredicateOp → Bool
  | .compare .. | .mark .. => false
  | .select .. | .inc .. => true

def choose (eq : Bool) (z x y : E) := if eq then E.choose z x y else E.choose z y x

-- CSINC returns the first source when its encoded condition holds.
-- CINC uses the opposite encoding. The same factoring operation
-- as a portable conditional factors a common input before charging.
def increment (eq : Bool) (z x y : E) : E :=
  let bumped := E.calc .plus y (.lit 1)
  if eq then E.pick z x bumped else E.pick z bumped x

theorem increments (eq : Bool) (z x y : E) (a m : Inputs) :
    (increment eq z x y).eval a m =
      if decide (z.eval a m = 0) == eq then x.eval a m else y.eval a m + 1 := by
  cases eq <;> simp [increment,E.pick_eval,E.eval,operate]

def apply (op : PredicateOp) (writes : List Nat) (r : Env) (old : Option Snapshot) :
    Option (Env × Snapshot) := do
  let put := fun d x (next : Snapshot) => do
    guard (writes.contains d && Group.small x)
    return (assignReg r d (.data x),next)
  match op with
  | .compare a k =>
    guard (writes.contains 64)
    let x ← datum r a
    let z := if k == 0 then x else E.calc .minus x (.lit k)
    guard (Group.small z)
    return (r,⟨z,some (x,k)⟩)
  | .mark math d a fixed b =>
    guard (writes.contains 64)
    let x ← datum r a
    let y ← if fixed then some (.lit b) else datum r b
    let z := E.calc math x y
    let cmp := if fixed && math == .minus then some (x,b) else none
    put d z ⟨z,cmp⟩
  | .inc d a b eq | .select d a b eq =>
    let s ← old
    let x ← selectSource r a
    let y ← selectSource r b
    let f := if op == .inc d a b eq then increment else choose
    put d (f eq s.zero x y) s

-- Even when d equals a, the unsigned threshold belongs to the
-- original input. The zero predicate observes the new low word.
theorem markResult {math : MathOp} {d a b : Nat} {imm : Bool} {ws : List Nat}
    {r r' : Env} {s : Snapshot} {old : Option Snapshot}
    (ok : apply (.mark math d a imm b) ws r old = some (r',s)) :
    ∃ x y, datum r a = some x ∧
      (if imm then some (.lit b) else datum r b) = some y ∧
      ws.contains 64 ∧ ws.contains d ∧
      s.borrow = (if imm && math == .minus then some (x,b) else none) ∧
      r' = assignReg r d (.data s.zero) ∧
      ∀ args mem, s.zero.eval args mem = operate math (x.eval args mem) (y.eval args mem) := by
  cases imm <;> simp [apply, guard, Option.bind_eq_some_iff] at ok
  · obtain ⟨hw,x,hx,y,hy,⟨hd,_⟩,rfl,rfl⟩ := ok
    exact ⟨x,y,hx,hy,by simpa using hw,by simpa using hd,rfl,rfl,fun _ _ => rfl⟩
  · obtain ⟨hw,x,hx,⟨hd,_⟩,rfl,rfl⟩ := ok
    exact ⟨x,.lit b,hx,rfl,by simpa using hw,by simpa using hd,by simp,rfl,fun _ _ => rfl⟩

end PredicateOp
end Local
