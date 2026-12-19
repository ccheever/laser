-- @ref LLP 0049.017.012.000#four-word-registers-at-the-cut
-- Facts mention slots in the actual state passed to Cycle.walk. They
-- are only substitutions in the comparison, never in machine execution.
namespace Group

structure Fact where
  slot : Nat
  base : Option Nat
  offset : Nat

def Fact.expr (f : Fact) : E :=
  match f.base with
  | none => .lit f.offset
  | some j => if j != 0 && f.offset == 0 then .arg j else .calc .plus (.arg j) (.lit f.offset)

theorem Fact.stable (f : Fact) (a s : Inputs) :
    f.expr.eval a s = f.expr.eval a emptyInputs := by
  unfold expr
  split <;> first | rfl | split <;> rfl

abbrev Facts := List Fact

def Holds (fs : Facts) (a : Inputs) :=
  ∀ f ∈ fs, a f.slot = f.expr.eval a emptyInputs

def establish (fs : Facts) (f : Frame) :=
  fs.all fun b => same (f.get b.slot) (plug f 0 b.expr)

theorem established {fs : Facts} {f : Frame} (ok : establish fs f) (a s : Inputs) :
    Holds fs (f.args a s) := by
  intro b mem
  have eq := same_eval (List.all_eq_true.mp ok b mem) a s
  rw [Frame.get_eval, plugged, Fact.stable] at eq
  exact eq

def replace (fs : Facts) : E → E
  | .arg j =>
    match fs.find? (fun b => b.slot == j) with
    | none => .arg j
    | some b => b.expr
  | .clip x => .clip (replace fs x)
  | .calc op x y => .calc op (replace fs x) (replace fs y)
  | .choose v y z => .choose (replace fs v) (replace fs y) (replace fs z)
  | x => x

theorem replace_eval {fs : Facts} {a : Inputs} (ok : Holds fs a) (s : Inputs) (x : E) :
    (replace fs x).eval a s = x.eval a s := by
  induction x with
  | arg j =>
    rw [replace]
    split
    · rfl
    · rename_i b h
      have yes := List.find?_some h
      have hj : b.slot = j := beq_iff_eq.mp yes
      rw [Fact.stable, ← ok b (List.mem_of_find?_eq_some h), hj, E.eval]
  | _ => simp_all only [replace, E.eval]

def rewriteTrip (fs : Facts) : Trip → Trip
  | .again i l vs d => .again (replace fs i) (replace fs l) (vs.map (replace fs)) d
  | .done st x more => .done (replace fs st) (replace fs x) (more.map (replace fs))
  | .test v y z => .test (replace fs v) (rewriteTrip fs y) (rewriteTrip fs z)
  | .less v k y z => .less (replace fs v) k (rewriteTrip fs y) (rewriteTrip fs z)
  | .span v k t => .span (replace fs v) k (rewriteTrip fs t)
  | .read i t => .read (replace fs i) (rewriteTrip fs t)
  | .write i x t => .write (replace fs i) (replace fs x) (rewriteTrip fs t)

def specialize (fs : Facts) (t : Trip) := if fs.isEmpty then t else rewriteTrip fs t

theorem specialize_run {fs : Facts} {a : Inputs} (ok : Holds fs a) (t : Trip)
    (len : Nat) (k : Next) (m : Cells) (s : Inputs) (n : Nat) :
    (specialize fs t).run (wordsAt a) len k m s n = t.run (wordsAt a) len k m s n := by
  unfold specialize
  split
  · rfl
  induction t generalizing m s n <;>
    simp_all only [rewriteTrip, Trip.run, List.map_map, Function.comp_def, wordsAt, replace_eval ok] <;> rfl

end Group
