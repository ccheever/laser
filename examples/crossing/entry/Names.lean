-- @ref LLP 0049.019.004#name-facts-in-the-source
import Image
namespace Laser.Portable

def spelling (s : String) := s.toUTF8.data.toList.map UInt8.toNat

def unique? : List α → Option α
  | [a] => some a
  | _ => none

-- @ref LLP 0049.019.005#first-eligible-visit
-- Names suggest where to look. The consumer still has to establish
-- the meaning of the words there. Aliases at one position are legal.
abbrev Locations := List (List Nat × Nat)
def position? (words labels : List Nat) (table : Locations) (name : String) : Option Nat := do
  let pc ← unique? (table.filterMap fun (key,k) => if key = spelling name then some k else none)
  guard (pc < words.length ∧ pc ∈ labels)
  return pc

section BoundImage
def location? := position? Laser.Dispatch.words Laser.Dispatch.labels

abbrev location (table : Locations) (name : String)
    (ok : (location? table name).isSome := by decide +kernel) := (location? table name).get ok

def companion? (name : String) :=
  unique? (companions.filter fun d => d.name == spelling name)

abbrev companion (name : String) (ok : (companion? name).isSome := by decide +kernel) :=
  (companion? name).get ok

end BoundImage

def Definition.lookup (d : Definition) (name : String) : Option Nat :=
  unique? (d.bindings.filterMap fun (key, id) => if key = spelling name then some id else none)

abbrev Definition.slot (d : Definition) (name : String)
    (ok : (d.lookup name).isSome := by decide +kernel) := (d.lookup name).get ok

def Expr.uses (id : Nat) : Expr → Bool
  | .get i | .length i => i == id
  | .widen a | .narrow a => a.uses id
  | .calc _ a b | .calc64 _ a b => a.uses id || b.uses id
  | _ => false

def Test.uses (id : Nat) : Test → Bool
  | .lit _ => false
  | .cmp _ a b => a.uses id || b.uses id
  | .both p q | .either p q => p.uses id || q.uses id

inductive Anchor where
  | guard (name : String)
  | induction (name : String)

def Anchor.name : Anchor → String
  | .guard n | .induction n => n

def Anchor.matchesStmt (id : Nat) : Anchor → Stmt → Bool
  | .guard _, .loop cond .. => cond.uses id
  | .induction _, .counted iv .. => id == iv
  | _, _ => false

-- Match top-level loops only. A nested match would lose enclosing
-- continuations. The requested name is local to this definition.
def Anchor.suffixes (key : Anchor) (id : Nat) : List Stmt → List (List Stmt)
  | [] => []
  | head :: rest =>
    let tail := key.suffixes id rest
    if key.matchesStmt id head then (head :: rest) :: tail else tail

def Definition.loop? (d : Definition) (key : Anchor) : Option (List Stmt) := do
  unique? (key.suffixes (← d.lookup key.name) d.body)

def Definition.atLoop (d : Definition) (key : Anchor)
    (ok : (d.loop? key).isSome := by decide +kernel) := (d.loop? key).get ok

def progress (code : List Stmt) (i stop : Nat) : List Stmt :=
  match code with
  | .counted iv _ _ inv body :: rest => .progress iv i stop inv body :: rest
  | _ => []

-- A successful segment always reaches the requested continuation.
-- Any early return, failure or unaccounted write makes the check fail.
abbrev Writes := List (Nat × Nat)
def walk (mem : Memory) : Nat → Locals → List Stmt → Option (Writes × Locals × List Stmt)
  | 0, s, code => some ([],s,code)
  | k+1, s, code =>
    match tick mem s code with
    | some (.next t more) => walk mem k t more
    | some (.write p x more) =>
      (walk (update mem p x) k s more).map fun (w,u,c) => ((p,x)::w,u,c)
    | _ => none

def applyWrites (mem : Memory) : Writes → Memory
  | [] => mem
  | (p,x) :: more => applyWrites (update mem p x) more

def prependWrites : Writes → Outcome → Outcome
  | [], out => out
  | (p,x) :: more, out => .wrote p x (prependWrites more out)

theorem transfer {m k s c w t more} (h : walk m k s c = some (w,t,more)) (fuel : Nat) :
    run m (fuel+k) s c = prependWrites w (run (applyWrites m w) fuel t more) := by
  induction k generalizing m s c w with
  | zero =>
    simp [walk] at h
    obtain ⟨rfl,rfl,rfl⟩ := h
    rfl
  | succ k ih =>
    rw [walk] at h
    rw [Nat.add_succ,run]
    cases e : tick m s c with
    | none => rw [e] at h; contradiction
    | some step =>
      rw [e] at h
      cases step with
      | done => contradiction
      | next u d => exact ih h
      | write p x d =>
        simp only [Option.map_eq_some_iff] at h
        obtain ⟨⟨v,u,z⟩,e,pair⟩ := h
        simp only [Prod.mk.injEq] at pair
        obtain ⟨rfl,rfl,rfl⟩ := pair
        exact congrArg (Outcome.wrote p x) (ih e)

-- The author estimates how many steps to take. The walk and its
-- postcondition still have to prove that this is the right boundary.
def headSteps (d : Definition) (suffix : List Stmt) :=
  d.body.length - suffix.length

-- Cost proposal for straight-line code with top-level conditionals.
-- Each Boolean picks the arm to count. A wrong or incomplete route
-- cannot establish reachability. The step theorem still executes tick.
def pathSteps : List Stmt → List Bool → Nat
  | [], _ => 0
  | .branch _ yes no :: rest, b :: bs =>
    1 + (if b then yes else no).length + pathSteps rest bs
  | _ :: rest, bs => 1 + pathSteps rest bs

def entrySteps (d : Definition) (suffix : List Stmt) (choices : List Bool) :=
  pathSteps (d.body.take (headSteps d suffix)) choices

def bodyOf : List Stmt → List Stmt
  | .loop _ _ body :: _ | .counted _ _ _ _ body :: _ => body
  | _ => []

-- Evaluate just the closed slot in each equation. Keep the local
-- store and the fact on the right symbolic.
macro "resolve_slots " "[" ids:ident+ "]" : tactic => do
  let mut t ← `(tactic| skip)
  for h in ids do
    t ← `(tactic| ($t:tactic; conv at $h => lhs; arg 1; cbv))
  pure t

@[simp] theorem putAt (s : Locals) (id : Nat) (v : Value) (j : Nat) :
    put s id v j = if j = id then some v else s j := rfl

theorem resume_run (m k s c) : run m k s (resume c) = run m k s c := by
  cases c with
  | nil => rfl
  | cons x xs => cases x <;> first | rfl | cases k <;> rfl
end Laser.Portable
