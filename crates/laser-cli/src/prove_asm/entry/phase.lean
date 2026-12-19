-- @ref LLP 0049.017.013.006#the-reusable-check
namespace Batch
open Local Local.Final Group

structure Boundary where
  q : List E
  fs : Facts

def boundary (c : Cut) : Boundary := ⟨sums 2 c.carried,c.facts⟩

-- Expanded physical words need not equal the logical carries. They
-- have to reconstruct all of them and satisfy every retained fact.
def Related (b : Boundary) (i n : Nat) (s t : State) :=
  s.mem = t.mem ∧ Holds b.fs (atHeader s i n) ∧
    projected b.q (atHeader s i n) = t.carry

def logical (b : Boundary) : Frame := ⟨.arg 0,.arg 1,b.q⟩

def outputs (b : Boundary) (f : Frame) := b.q.map (plug f 0)

def restore (fs : Facts) (f : Frame) : Frame :=
  ⟨replace fs f.index, replace fs f.left, f.values.map (replace fs)⟩

theorem restores {fs : Facts} {a : Inputs} (h : Holds fs a) (f : Frame) (m : Inputs) :
    (restore fs f).args a m = f.args a m := by
  simp only [restore,Frame.args,List.map_map,Function.comp_def,replace_eval h]

theorem image {b : Boundary} (valid : b.q.all (earlier 0)) (f : Frame) (a m : Inputs) :
    evaluateAll (outputs b f) a m = projected b.q (f.args a m) := by
  simp only [outputs,projected,evaluateAll,List.map_map,Function.comp_def,plugged]
  exact List.map_congr_left fun x hx => no_samples x (List.all_eq_true.mp valid x hx) _ _

theorem tracks {b : Boundary} (valid : b.q.all (earlier 0))
    {i n : Nat} {s t : State} (h : Related b i n s t) (m : Inputs) :
    Tracks (logical b) (atHeader s i n) m t i n := by
  have vals : evaluateAll b.q (atHeader s i n) m = t.carry := by
    rw [← h.2.2]
    exact List.map_congr_left fun x hx => no_samples x (List.all_eq_true.mp valid x hx) _ _
  refine ⟨?_,vals⟩
  rw [header t,← vals]
  rfl

-- @ref LLP 0049.017.013.007#one-rule-for-a-transition
-- This step can land at a different projection, even at width zero.
structure Phase where
  width : Nat
  head : Boundary
  target : Boundary
  cells : Window
  next : List E

def back (p : Phase) : Frame :=
  ⟨.calc .plus (.arg 0) (.lit p.width), .calc .minus (.arg 1) (.lit p.width), p.next⟩

def Phase.test (p : Phase) (row : List E) :=
  p.head.q.all (earlier 0) && p.target.q.all (earlier 0) &&
  establish p.target.fs (restore p.head.fs (back p)) &&
  covers p.head.fs row p.cells (outputs p.target (back p)) p.width 0 (logical p.head)

def tick (p : Phase) (i n : Nat) (s : State) : State :=
  let a := atHeader s i n
  let m := inputs s.mem i
  ⟨applyWindow p.cells a m i p.width s.mem,evaluateAll p.next a m,[]⟩

def down (n k : Nat) := (BitVec.ofNat 32 n - BitVec.ofNat 32 k).toNat

theorem decrement {n k : Nat} (lo : k ≤ n) (hi : n < 2^32) : down n k = n-k := by
  simp only [down,BitVec.toNat_sub,BitVec.toNat_ofNat]
  omega

theorem backArgs (p : Phase) (i n : Nat) (s : State) (lo : p.width ≤ n) :
    (back p).args (atHeader s i n) (inputs s.mem i) =
      atHeader (tick p i n s) (i+p.width) (n-p.width) := by
  rw [header (tick ..)]
  simp only [back,Frame.args,E.eval,operate,header]
  have eq : BitVec.ofNat 32 n - BitVec.ofNat 32 p.width = BitVec.ofNat 32 (n-p.width) := by
    conv => lhs; lhs; rw [← Nat.sub_add_cancel lo]
    rw [BitVec.ofNat_add, BitVec.sub_eq_add_neg, BitVec.add_assoc]
    have neg (x : Word) : x + -x = 0 := by
      rw [← BitVec.sub_eq_add_neg]
      exact BitVec.sub_self x
    rw [neg]
    exact BitVec.add_zero _
  -- Restore the unexpanded environment in the expressions too.
  change slots (BitVec.ofNat 32 i + _) (BitVec.ofNat 32 n - _) _ = _
  rw [eq,BitVec.ofNat_add]
  simp only [tick,evaluateAll,header]

theorem advanceGroup {p : Phase} {t : Visit} {row : List E} {arity : Nat}
    (valid : ready arity 0 t) (src : transfer seed 0 t = some row)
    (ok : p.test row) (i n : Nat) (s u : State) (fit : Related p.head i n s u)
    (lo : p.width ≤ n) :
    ∃ v, execute t n i u = execute t (n-p.width) (i+p.width) v ∧
      Related p.target (i+p.width) (n-p.width) (tick p i n s) v := by
  simp only [Phase.test,Bool.and_eq_true] at ok
  let a := atHeader s i n
  let m := inputs s.mem i
  let target := (tick p i n s).mem
  have start := tracks ok.1.1.1 fit m
  have total : p.width+(n-p.width) = n := Nat.add_sub_of_le lo
  obtain ⟨v,h,mem,vals⟩ := splitRun valid src a m fit.2.1 target (n-p.width) p.width 0 i
    _ u ok.2 (by rw [total]; exact start)
    (by
      intro b j out
      unfold target tick
      unfold Root at out
      simp only [applyWindow,ite_eq_right out,← fit.1])
    (by
      intro b hb d hd
      simp only [m,inputs,Nat.zero_add,fit.1]
      rcases hb with rfl|rfl <;> congr 1 <;> omega)
    (by
      intro b hb d hd
      unfold target tick
      simp only [applyWindow, ite_eq_left (show (b = 0 ∨ b = 2) ∧ i ≤ i+d ∧ i+d < i+p.width
        from ⟨hb,by omega,by omega⟩),Nat.add_sub_cancel_left,Nat.zero_add]
      rfl)
  rw [total] at h
  have keep := established ok.1.2 a m
  rw [restores fit.2.1, backArgs p i n s lo] at keep
  rw [image ok.1.1.2,backArgs p i n s lo] at vals
  exact ⟨v,h,mem.symm,keep,vals.symm⟩

end Batch
