-- @ref LLP 0049.017.012.000#pure-conditional-values
namespace Group

-- Bound the inputs before comparing, normalizing or substituting them.
-- Machine terms are also charged at each comparison by same.
def small (x : E) := (charge 256 x).isSome

def bounded : Trip → Bool
  | .again i l vs _ => small i && small l && vs.all small
  | .span i _ t => small i && bounded t
  | .done st x more => small st && small x && more.all small
  | .test v y z | .less v _ y z => small v && bounded y && bounded z
  | .read i t => small i && bounded t
  | .write i x t => small i && small x && bounded t

def picks (v : E) : List E → List E → Option (List E)
  | [], [] => some []
  | y :: ys, z :: zs => do
    let x := E.pick v y z
    guard (small x)
    return x :: (← picks v ys zs)
  | _, _ => none

theorem picked {v : E} {ys zs xs : List E} (h : picks v ys zs = some xs) (a s : Inputs) :
    xs.map (wordsAt a · s) =
      if v.eval a s = 0 then ys.map (wordsAt a · s) else zs.map (wordsAt a · s) := by
  induction ys generalizing zs xs with
  | nil => cases zs <;> simp_all [picks]
  | cons y ys ih =>
    cases zs with
    | nil => contradiction
    | cons z zs =>
      simp only [picks, bind, Option.bind, guard] at h
      split at h <;> try contradiction
      split at h <;> try contradiction
      rename_i eq
      injection h with e
      subst xs
      rw [List.map, ih eq, List.map, List.map]
      simp only [wordsAt, E.pick_eval]
      split <;> rfl

-- Do not cross a read. It can bind a sample used by the condition.
-- Writes leave the sample environment unchanged. Every corresponding
-- store must agree on its index, even when another store follows it.
def join (v : E) : Trip → Trip → Option Trip
  | .again i l ys d, .again j r zs e => do
    guard (i = j ∧ l = r ∧ d = e)
    return .again i l (← picks v ys zs) d
  | .write i y ys, .write j z zs => do
    guard (i = j)
    let x := E.pick v y z
    guard (small x)
    return .write i x (← join v ys zs)
  | _, _ => none

theorem joined {v : E} {y z t : Trip} (h : join v y z = some t)
    (a : Inputs) (len : Nat) (k : Next) (m : Cells) (s : Inputs) (n : Nat) :
    t.run (wordsAt a) len k m s n = (Trip.test v y z).run (wordsAt a) len k m s n := by
  induction y generalizing z t m with
  | again i l ys d =>
    cases z <;> try contradiction
    simp only [join, bind, Option.bind, guard] at h
    split at h <;> try contradiction
    rename_i eq
    split at eq <;> try contradiction
    rename_i both
    obtain ⟨rfl,rfl,rfl⟩ := both
    split at h <;> try contradiction
    rename_i p
    injection h with e
    subst t
    rw [Trip.run, picked p, Trip.run, Trip.run, Trip.run]
    unfold wordsAt
    split <;> rfl
  | write i x ys ih =>
    cases z <;> try contradiction
    simp only [join, bind, Option.bind, guard] at h
    split at h <;> try contradiction
    rename_i eq
    split at eq <;> try contradiction
    subst_vars
    split at h <;> try contradiction
    split at h <;> try contradiction
    rename_i p
    injection h with e
    subst t
    simp only [Trip.run, ih p, wordsAt, E.pick_eval]
    by_cases hv : v.eval a s = 0 <;> simp only [hv, ite_true, ite_false] <;> rfl
  | _ => cases z <;> contradiction

def compress : Trip → Trip
  | .test v y z =>
    let a := compress y
    let b := compress z
    (join v a b).getD (.test v a b)
  | .read i t => .read i (compress t)
  | .write i x t => .write i x (compress t)
  | t => t

theorem compress_run (t : Trip) (a : Inputs) (len : Nat) (k : Next)
    (m : Cells) (s : Inputs) (n : Nat) :
    (compress t).run (wordsAt a) len k m s n = t.run (wordsAt a) len k m s n := by
  induction t generalizing m s n with
  | test v y z hy hz =>
    rw [compress]
    cases h : join v (compress y) (compress z) with
    | some r => rw [Option.getD_some, joined h, Trip.run, Trip.run, hy, hz]
    | none => rw [Option.getD_none, Trip.run, Trip.run, hy, hz]
  | read _ _ ih | write _ _ _ ih => simp only [compress, Trip.run, ih]
  | _ => rfl

def compact (p : Counted) : Counted := { p with body := compress p.body }

theorem compact_foldWith (p : Counted) (finish : Finish) (len n i : Nat) (xs : List Word) (m : Cells) :
    (compact p).foldWith finish len n i xs m = p.foldWith finish len n i xs m := by
  induction n generalizing i xs m with
  | zero => rfl
  | succ n ih =>
    rw [Counted.foldWith, Counted.foldWith]
    have e : (compact p).foldWith finish len n (i+1) = p.foldWith finish len n (i+1) :=
      funext fun u => funext (ih _ u)
    rw [e]
    exact compress_run p.body _ _ _ _ _ _

theorem compact_fold (p : Counted) (len n i : Nat) (xs : List Word) (m : Cells) :
    (compact p).fold len n i xs m = p.fold len n i xs m :=
  compact_foldWith p p.answer len n i xs m

end Group

-- The Rust preflight allows the older split checker only if it fits.
-- Return the mode and its actual verdict together. Do not re-run a
-- successful value comparison to establish that the verdict belongs to it.
def selectReplay (allowSplit hasSelect : Bool) (test : Bool → Option Bool) :
    Bool × Option Bool :=
  if !allowSplit then (true, test true)
  else if hasSelect then
    match test true with
    | some true => (true, some true)
    | _ => (false, test false)
  else (false, test false)

theorem selectedReplay (allowSplit hasSelect : Bool) (test : Bool → Option Bool) :
    let r := selectReplay allowSplit hasSelect test
    r.2 = test r.1 := by
  simp only [selectReplay]
  split
  · rfl
  split
  · cases h : test true with
    | none => rfl
    | some b => cases b <;> simp [h]
  · rfl
