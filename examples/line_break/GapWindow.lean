import Std

/- @ref LLP 0038#paid-gap-windows — detached model of a single
   window. The flags are seen place, seen empty, marked, split.
   A zero mark mask means no newly acquired mark. -/
namespace GapWindow

abbrev State := BitVec 4
abbrev Mask := BitVec 32
abbrev Result := State × Mask

def place (s : State) (split : Bool) : State :=
  if s &&& 2 == 0 || s &&& 4 != 0 then s ||| 1
  else if s &&& 1 == 0 then s ||| 5
  else if split then s ||| 12
  else s

def window (s : State) (p e : Mask) (split : Bool) : Result :=
  let suffix := p &&& -e
  let a := if suffix != p then place s split else s
  let b := if e != 0 then a ||| 2 else a
  let c := if suffix != 0 then place b split else b
  let candidates := if s &&& 2 != 0 then p else suffix
  (c, if (s ^^^ c) &&& 4 == 0 then 0 else candidates &&& -candidates)

def step (s : State) (p e : Mask) (split : Bool) : State :=
  if p &&& 1 != 0 then place s split
  else if e &&& 1 != 0 then s ||| 2 else s

def prepend (s t : State) (r : Result) : Result :=
  (r.1, (r.2 <<< 1) ||| (if (s ^^^ t) &&& 4 != 0 then 1 else 0))

def scalar (s : State) (p e : Mask) (split : Bool) : Nat → Result
  | 0 => (s, 0)
  | n + 1 =>
    let t := step s p e split
    prepend s t (scalar t (p >>> 1) (e >>> 1) split n)

set_option maxHeartbeats 3000000 in
private theorem head_cell (s : State) (p e : Mask) (split : Bool)
    (h : p &&& e = 0) :
    window s p e split =
      prepend s (step s p e split)
        (window (step s p e split) (p >>> 1) (e >>> 1) split) := by
  apply Prod.ext <;> simp only [window, prepend, step, place] <;> bv_decide

theorem agrees (s : State) (p e : Mask) (split : Bool) (n : Nat)
    (h : p &&& e = 0) (hp : p >>> n = 0) (he : e >>> n = 0) :
    window s p e split = scalar s p e split n := by
  induction n generalizing s p e with
  | zero =>
    simp at hp he
    subst p e
    simp [scalar, window]
  | succ n ih =>
    rw [head_cell s p e split h, scalar]
    have hd : (p >>> 1) &&& (e >>> 1) = 0 := by rw [← BitVec.ushiftRight_and_distrib, h]; rfl
    rw [ih _ _ _ hd (by rw [← BitVec.shiftRight_add, Nat.add_comm]; exact hp)
      (by rw [← BitVec.shiftRight_add, Nat.add_comm]; exact he)]

#print axioms agrees
end GapWindow
