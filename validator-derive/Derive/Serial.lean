/-!
[inferred] The shape a reference must have to fit the certificate interface of
LLP 0006.043 §3.3 ("What qualifies"): a fold whose carried state is a
fixed-width value, whose step is a loop-free function of that state and one
element, which emits at most one position per element, and whose end-of-input
rule reads only the last state. Fixed width is not expressible without
`Fintype`; every instance in this project uses `Bool` fields only.

-- @ref LLP 0006.043#33-the-certificate-a-small-object-to-find-finite-obligations-to-check — what qualifies
-/
namespace Derive

structure Serial (σ α : Type) where
  init : σ
  step : σ → α → σ
  /-- Whether this element's position is emitted, from the state before it. -/
  emit : σ → α → Bool
  /-- The end-of-input rule: `false` refuses. -/
  accept : σ → Bool

namespace Serial
variable {σ α : Type} (R : Serial σ α)

def scan : σ → Nat → Array Nat → List α → σ × Array Nat
  | s, _, acc, [] => (s, acc)
  | s, i, acc, x :: xs => scan (R.step s x) (i + 1) (if R.emit s x then acc.push i else acc) xs

/-- The ordered emitted positions, or `none` for refusal. -/
def run (xs : List α) : Option (List Nat) :=
  let (s, out) := R.scan R.init 0 #[] xs
  if R.accept s then some out.toList else none

/-- The state before position `i`. -/
def before (xs : List α) (i : Nat) : σ := (xs.take i).foldl R.step R.init

end Serial
end Derive
