-- @ref LLP 0049.012.002#revision — reusable semantics for the
-- generated terms. No memory or object-code interpretation here.
namespace Laser.Machine.Caller

structure Block where
  program : Program
  proved : claim program

inductive Input where
  | scalar (x : Word)
  | view (xs : List Word)
  | view32 (xs : List (BitVec 32))

-- @ref LLP 0049.017.007#revision — pair only the required prefix.
def pack32 : List (BitVec 32) → Option (List Word)
  | [] => some []
  | x::y::xs => (pack32 xs).map ((x.setWidth 64 ||| (y.setWidth 64 <<< 32)) :: ·)
  | [_] => none

-- Consume exactly the declared parameters. Only a view's readable
-- prefix becomes input words. The layout stores byte counts.
def marshal : List (Nat × Nat) → List Input → Option (List Word)
  | [], [] => some []
  | (0, 0) :: ds, .scalar x :: args => (marshal ds args).map (x :: ·)
  | (4, n) :: ds, .view32 xs :: args => do
    guard (n % 8 = 0 ∧ n / 4 ≤ xs.length)
    let ws ← pack32 (xs.take (n / 4))
    return ws ++ (← marshal ds args)
  | (8, n) :: ds, .view xs :: args =>
    if n % 8 = 0 ∧ n / 8 ≤ xs.length then
      (marshal ds args).map (xs.take (n / 8) ++ ·)
    else none
  | _, _ => none

abbrev Dispatch := Block → List Input → Option (List Word)

def applyBlock (decode : Program → Option (List Value)) : Dispatch := fun b args => do
  let ws ← marshal b.program.layout args
  let vs ← decode b.program
  -- eval expects a total tape. Only the supplied prefix is addressed
  -- by the validated layout. No padding can satisfy a short view.
  pure (vs.map (eval fun i => ws[i]?.getD 0))

theorem dispatch_eq : applyBlock machine = applyBlock portable := by
  funext b args
  have h := b.proved
  unfold claim at h
  unfold applyBlock
  cases ha : machine b.program <;> cases hk : portable b.program <;>
    simp only [ha, hk] at h <;> try contradiction
  cases marshal b.program.layout args with
  | none => rfl
  | some ws => exact congrArg some (h fun i => ws[i]?.getD 0).symm

theorem transfer {α : Type} (body : Dispatch → α) :
    body (applyBlock machine) = body (applyBlock portable) :=
  congrArg body dispatch_eq

def requireTrue (p : Bool) : Option Unit := if p then some () else none
def plus (a b : Nat) : Option Nat := if a + b < 2^32 then some (a + b) else none
def minus (a b : Nat) : Option Nat := if b ≤ a then some (a - b) else none
def modulo (a b : Nat) : Option Nat := if b = 0 then none else some (a % b)
def suffix (xs : List Word) (n : Nat) : Option (List Word) :=
  if n ≤ xs.length then some (xs.drop n) else none
def first (xs : List Word) (n : Nat) : Option (List Word) :=
  if n ≤ xs.length then some (xs.take n) else none

-- A failed check, a successful exit and a back edge are distinct.
-- Each nested invocation starts with its own mathematical bound.
def iterate {S : Type} (step : S → Option (Option S)) : Nat → S → Option S
  | 0, _ => none
  | fuel+1, s => match step s with
    | none => none
    | some none => some s
    | some (some next) => iterate step fuel next

end Laser.Machine.Caller
