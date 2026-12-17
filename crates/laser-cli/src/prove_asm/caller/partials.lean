
-- @ref LLP 0049.012.008#revision — keep the initial value once.
-- Project rotating partial sums after every logical step, including
-- failures in the middle of a group. At cleanup return to scalar state.
namespace Schedule

abbrev State := Word × Nat
abbrev Parts := Word × List Word × Nat
abbrev Turn := State → Option (Option State)

def total : List Word → Word
  | [] => 0
  | x :: xs => x + total xs

def place (d : Word) : List Word → List Word
  | [] => [d]
  | x :: xs => xs ++ [x + d]

theorem placed (d : Word) (xs : List Word) : total (place d xs) = total xs + d := by
  have append_one (l : List Word) (x : Word) : total (l ++ [x]) = total l + x := by
    induction l <;> simp [total, *, BitVec.add_assoc]
  cases xs with
  | nil => simp [place, total]
  | cons x xs =>
    rw [place, append_one, total]
    ac_rfl

def project (p : Parts) : State := (p.1 + total p.2.1, p.2.2)

def plusWord (a : Word) (next : State) : State := (a + next.1, next.2)

def Additive (step : Turn) : Prop := ∀ (a : Word) (i : Nat),
  step (a,i) = ((step (0,i)).map (Option.map (plusWord a)))

def advance (step : Turn) (p : Parts) : Option (Option Parts) :=
  (step (0,p.2.2)).map (Option.map fun v => (p.1, place v.1 p.2.1, v.2))

theorem simulation (step : Turn) (add : Additive step) (p : Parts) :
    (advance step p).map (Option.map project) = step (project p) := by
  rw [advance, show step (project p) = _ from add (project p).1 p.2.2]
  cases h : step (0,p.2.2) with
  | none => rfl
  | some next => cases next <;> simp [project, plusWord, placed, BitVec.add_assoc]

variable {R : Type} (step : Turn) (watch : Watch State R)

def observe : Watch Parts R where
  failed p := watch.failed (project p)
  exhausted p := watch.exhausted (project p)
  exited p := watch.exited (project p)
  visit p := watch.visit (project p)

def lanes (width : Nat) : Nat → Nat → Parts → R
  | 0, f, p => single step watch f (project p)
  | g+1, f, p => chunk (advance step) (observe watch) (lanes width g) width f p

theorem project_chunk (add : Additive step) (width fuel : Nat) (p : Parts) :
    chunk (advance step) (observe watch) (fun f q => single step watch f (project q)) width fuel p =
      single step watch fuel (project p) := by
  induction width generalizing fuel p with
  | zero => rfl
  | succ n ih =>
    cases fuel with
    | zero => rfl
    | succ f =>
      rw [chunk, single, ← simulation step add p]
      cases h : advance step p with
      | none => rfl
      | some next =>
        cases next with
        | none => rfl
        | some q => exact congrArg (watch.visit (project p)) (ih f q)

theorem project_groups (add : Additive step) (width groups : Nat) :
    lanes step watch width groups = fun f q => single step watch f (project q) := by
  induction groups with
  | zero => rfl
  | succ n ih =>
    funext f q
    rw [lanes, ih, project_chunk step watch add]

def splitRun (width groups : Nat) (turn : Turn) (fuel : Nat) (s : State) : Option State :=
  lanes turn result width groups fuel (s.1, List.replicate width 0, s.2)

theorem split_eq (width groups : Nat) (add : Additive step) :
    splitRun width groups step = iterate step := by
  have zeros (n : Nat) : total (List.replicate n (0#64)) = 0#64 := by
    induction n <;> simp [List.replicate_succ, total, *]
  funext f p
  rw [splitRun, project_groups step result add, ← exact_loop step width groups, grouped, trace]
  simp [project, zeros]

end Schedule
