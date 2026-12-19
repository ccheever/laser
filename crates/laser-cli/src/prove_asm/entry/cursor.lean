-- @ref LLP 0049.017.012.000#several-source-steps-per-visit
-- Each body sees a fresh sample namespace. Each visit sees a fresh
-- register namespace. Neither operation resets the caller's memory.
namespace Group

def charge (fuel : Nat) : E → Option Nat
  | .clip x => do
    let f+1 := fuel | none
    charge f x
  | .choose v y z => do
    let f+1 := fuel | none
    charge (← charge (← charge f v) y) z
  | .calc _ x y => do
    let f+1 := fuel | none
    charge (← charge f x) y
  | _ => if fuel = 0 then none else some (fuel-1)

def same (x y : E) : Bool :=
  (charge 256 x).isSome && (charge 256 y).isSome &&
    decide (Sums.canonical x = Sums.canonical y)

theorem same_eval {x y} (h : same x y) (a s : Inputs) : x.eval a s = y.eval a s := by
  simp only [same, Bool.and_eq_true, decide_eq_true_eq] at h
  rw [← Sums.sound x, h.2, Sums.sound]

structure Frame where
  index : E
  left : E
  values : List E

def Frame.args (f : Frame) (a s : Inputs) :=
  slots (f.index.eval a s) (f.left.eval a s) (f.values.map (fun x => x.eval a s))

def Frame.get (f : Frame) : Nat → E
  | 0 => f.index
  | 1 => f.left
  | k+2 => f.values[k]?.getD (.lit 0)

theorem Frame.get_eval (f : Frame) (j : Nat) (a s : Inputs) :
    (f.get j).eval a s = f.args a s j := by
  match j with
  | 0 | 1 => rfl
  | k+2 =>
    simp only [get, args, slots, List.getElem?_map]
    cases f.values[k]? <;> rfl

def plug (f : Frame) (b : Nat) : E → E
  | .arg i => f.get i
  | .sample j => .sample (b+j)
  | .clip x => plug f b x
  | .choose v y z => .choose (plug f b v) (plug f b y) (plug f b z)
  | .calc op x y => .calc op (plug f b x) (plug f b y)
  | .lit n => .lit n

def shift (b : Nat) (s : Inputs) : Inputs := fun j => s (b+j)

theorem plugged (f : Frame) (b : Nat) (x : E) (a s : Inputs) :
    (plug f b x).eval a s = x.eval (f.args a s) (shift b s) := by
  induction x <;> simp_all only [plug, E.eval, Frame.get_eval, shift]

def earlier (b : Nat) : E → Bool
  | .sample j => decide (j < b)
  | .calc _ x y => earlier b x && earlier b y
  | .clip x => earlier b x
  | .choose v y z => earlier b v && earlier b y && earlier b z
  | _ => true

def Frame.ready (f : Frame) (b : Nat) : Bool :=
  (f.index :: f.left :: f.values).all fun x => (charge 256 x).isSome && earlier b x

def put (s : Inputs) (n : Nat) (v : Word) : Inputs := fun j => if j = n then v else s j

theorem stable {b n : Nat} (le : b ≤ n) (x : E) (h : earlier b x)
    (a s : Inputs) (v : Word) : x.eval a (put s n v) = x.eval a s := by
  induction x with
  | sample j =>
    simp only [earlier, decide_eq_true_eq] at h
    simp only [E.eval, put, ite_eq_right (show j ≠ n by omega)]
  | «calc» op l r ih jh =>
    simp only [earlier, Bool.and_eq_true] at h
    rw [E.eval, E.eval, ih h.1, jh h.2]
  | choose t y z ht hy hz =>
    simp only [earlier, Bool.and_eq_true] at h
    rw [E.eval, E.eval, ht h.1.1, hy h.1.2, hz h.2]
  | clip x ih => exact ih h
  | _ => rfl

theorem Frame.stable_args {b n : Nat} {f : Frame} (h : f.ready b) (le : b ≤ n)
    (a s : Inputs) (v : Word) : f.args a (put s n v) = f.args a s := by
  simp only [ready, List.all_cons, Bool.and_eq_true, List.all_eq_true] at h
  unfold args
  rw [stable le _ h.1.2, stable le _ h.2.1.2]
  congr 1
  exact List.map_congr_left (fun x hx => stable le x (h.2.2 x hx).2 _ _ _)

def sameList : List E → List E → Bool
  | [], [] => true
  | x :: xs, y :: ys => same x y && sameList xs ys
  | _, _ => false

theorem sameList_eval {xs ys : List E} (h : sameList xs ys) (a s : Inputs) :
    xs.map (fun x => x.eval a s) = ys.map (fun x => x.eval a s) := by
  induction xs generalizing ys with
  | nil => cases ys <;> simp_all [sameList]
  | cons x xs ih =>
    cases ys with
    | nil => exact nomatch h
    | cons y ys =>
      simp only [sameList, Bool.and_eq_true] at h
      rw [List.map, List.map, same_eval h.1, ih h.2]

end Group

namespace Group

-- Compare one complete source step to a prefix of the machine tree.
-- A continuation can require more steps or a restored cut.
abbrev Check := Frame → Nat → Trip → Bool
-- @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
-- Fold the proved source counter once at each step. Copying a chain
-- of increments into every term needlessly charges quadratic space.
def Frame.next (f : Frame) (b : Nat) (vs : List E) : Frame :=
  ⟨Sums.simplify (.calc .plus f.index (.lit 1)), .calc .minus f.left (.lit 1), vs.map (plug f b)⟩

def one (f : Frame) (b : Nat) (go : Check) : Trip → Nat → Trip → Bool
  | .again i l vs dst, j, t =>
    decide (i = advance ∧ l = consume ∧ dst = 0) && go (f.next b vs) (b+j) t
  | .read i p, j, .read ix q =>
    decide (i = .arg 0) && same f.index ix && one f b go p (j+1) q
  | .write i x p, j, .write ix v q =>
    decide (i = .arg 0) && same f.index ix && same (plug f b x) v && one f b go p j q
  | .test x p r, j, .test v q t =>
    same (plug f b x) v && one f b go p j q && one f b go r j t
  | _, _, _ => false

theorem match_value {f : Frame} {b : Nat} {x v : E} (h : same (plug f b x) v)
    (a s : Inputs) :
    wordsAt (f.args a s) x (shift b s) = wordsAt a v s :=
  (plugged ..).symm.trans (same_eval h a s)

-- The fresh source slot j corresponds to physical sample b+j. Registers
-- at the start of a step only depend on earlier samples.
theorem shift_put (b j : Nat) (s : Inputs) (v : Word) :
    shift b (put s (b+j) v) = put (shift b s) j v := by
  funext k
  simp only [shift, put, Nat.add_right_inj]

def Fresh (s : Inputs) (b : Nat) := ∀ i, b ≤ i → s i = 0

theorem one_ok (f : Frame) (b : Nat) (go : Check)
    (ready : f.ready b) (a start : Inputs) (len : Nat) (k next : Next)
    (ih : ∀ vs j t m s, go (f.next b vs) (b+j) t → Fresh s (b+j) →
      f.args a s = start →
      Together len (k 0 (f.index.eval a s + 1) (f.left.eval a s - 1)
        (vs.map fun e => e.eval (f.args a s) (shift b s)) m)
        (t.run (wordsAt a) len next m s (b+j)))
    (p : Trip) (j : Nat) (t : Trip) (m : Cells) (s : Inputs)
    (ok : one f b go p j t) (fresh : Fresh s (b+j))
    (live : (start 0).toNat < len) (fixed : f.args a s = start) :
    Together len (p.run (wordsAt (f.args a s)) len k m (shift b s) j)
      (t.run (wordsAt a) len next m s (b+j)) := by
  induction p generalizing j t m s with
  | again i l vs dst =>
    simp only [one, Bool.and_eq_true, decide_eq_true_eq] at ok
    rw [Trip.run, ok.1.1, ok.1.2.1, ok.1.2.2]
    exact ih vs j t m s ok.2 fresh fixed
  | done | less | span => cases t <;> exact nomatch ok
  | test x p r ph rh =>
    cases t <;> simp only [one, Bool.and_eq_true, Bool.false_eq_true] at ok
    rw [Trip.run, Trip.run, match_value ok.1.1]
    split
    · exact ph _ _ _ _ ok.1.2 fresh fixed
    · exact rh _ _ _ _ ok.2 fresh fixed
  | read i p ph =>
    cases t <;> simp only [one, Bool.and_eq_true, decide_eq_true_eq, Bool.false_eq_true] at ok
    rename_i ix q
    have eq : wordsAt (f.args a s) i (shift b s) = f.index.eval a s := by rw [ok.1.1]; rfl
    have eq' : wordsAt a ix s = f.index.eval a s := (same_eval ok.1.2 a s).symm
    have bound : (f.index.eval a s).toNat < len := by
      change ((f.args a s) 0).toNat < len
      rw [fixed]
      exact live
    rw [Trip.run, Trip.run, eq, eq', ite_eq_left bound, ite_eq_left bound]
    let v := m (f.index.eval a s).toNat
    have stable := Frame.stable_args ready (Nat.le_add_right b j) a s v
    have fresh' : Fresh (put s (b+j) v) (b+(j+1)) := by
      intro i hi
      simp only [put, ite_eq_right (show i ≠ b+j by omega), fresh i (by omega)]
    have h := ph _ q m _ ok.2 fresh' (stable.trans fixed)
    rw [stable, shift_put] at h
    exact Together.before _ bound h
  | write i x p ph =>
    cases t <;> simp only [one, Bool.and_eq_true, decide_eq_true_eq, Bool.false_eq_true] at ok
    rename_i ix v q
    have eq : wordsAt (f.args a s) i (shift b s) = f.index.eval a s := by rw [ok.1.1.1]; rfl
    have eq' : wordsAt a ix s = f.index.eval a s := (same_eval ok.1.1.2 a s).symm
    have bound : (f.index.eval a s).toNat < len := by
      change ((f.args a s) 0).toNat < len
      rw [fixed]
      exact live
    rw [Trip.run, Trip.run, eq, eq', ite_eq_left bound, ite_eq_left bound, match_value ok.1.2]
    exact Together.before _ bound (ph _ q _ _ ok.2 fresh fixed)

end Group
