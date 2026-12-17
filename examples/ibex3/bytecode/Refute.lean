-- @ref LLP 0047.010.002#what-follows-from-the-words — a fault can
-- refute an existential result only if no step count can hide it.
namespace Faults
open BlockStep Update

-- The fuel bounds the search, not the refutation. On exhaustion we
-- learn nothing. Success requires reaching a rejected next step.
def misses (ws : List Nat) (accept : Exit → Bool) : Nat → Nat → State → Bool
  | 0, _, _ => false
  | k+1, pc, s =>
    !accept (observe (pc,s)) &&
      match ws[pc]?.bind (fun w => step pc w s) with
      | none => true
      | some (to,t) => misses ws accept k to t

theorem refute {ws pc s e} (fuel : Nat) (accept : Exit → Bool)
    (test : accept e) (bad : misses ws accept fuel pc s) :
    ¬ Reaches ws pc s e := by
  rintro ⟨n,h⟩
  unfold value at h
  induction n generalizing pc s fuel with
  | zero =>
    cases fuel with
    | zero => contradiction
    | succ k =>
      simp [run] at h
      subst e
      simp [misses, test] at bad
  | succ n ih =>
    cases fuel with
    | zero => contradiction
    | succ k =>
      rw [misses, Bool.and_eq_true] at bad
      have tail := bad.2
      rw [run] at h
      cases get : ws[pc]? with
      | none => simp [get] at h
      | some w =>
        cases next : step pc w s with
        | none => simp [get,next] at h
        | some p =>
          obtain ⟨to,t⟩ := p
          simp [get,next] at h tail
          exact ih k tail (by simpa using h)

def sample (pass : Word) (out uses : Vec) : State :=
  { x := fun i => if i = 5 then 32 else if i = 10 then pass else 0
    v := fun i => if i = 16 || i = 0 then out else if i = 6 then uses else (0,0)
    mem := fun i => if pass = 1 then 0 else if i = 0 then uses.1 else if i = 1 then uses.2 else 0
    zero := false }

def different := sample 1 (5,0) (1,0)

def returns (atPC i : Nat) (w : Word) (e : Exit) :=
  e.1 == atPC && e.2.1.memory i == w

end Faults
