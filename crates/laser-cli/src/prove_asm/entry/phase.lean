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

structure Phase where
  width : Nat
  head : Boundary
  cells : Window
  next : List E

def back (p : Phase) : Frame :=
  ⟨.calc .plus (.arg 0) (.lit p.width), .calc .minus (.arg 1) (.lit p.width), p.next⟩

def Phase.test (p : Phase) (row : List E) :=
  (0 < p.width && p.width ≤ 16) && p.head.q.all (earlier 0) &&
  establish p.head.fs (restore p.head.fs (back p)) &&
  covers p.head.fs row p.cells (outputs p.head (back p)) p.width 0 (logical p.head)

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
      Related p.head (i+p.width) (n-p.width) (tick p i n s) v := by
  simp only [Phase.test,Bool.and_eq_true] at ok
  let a := atHeader s i n
  let m := inputs s.mem i
  let target := (tick p i n s).mem
  have start := tracks ok.1.1.2 fit m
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

-- The execution model retains the physical split and W count. Fuel
-- bounds proof unfolding only. Exhaustion with a full group refuses.
def loop (p : Phase) (l r : Word) : Nat → Nat → Nat → State → Option (Nat × Nat × State)
  | 0, i, n, s => if n < p.width then some (i,n,s) else none
  | fuel+1, i, n, s => do
    if n < p.width then return (i,n,s)
    guard (SpanOK i p.width l.toNat ∧ SpanOK i p.width r.toNat)
    loop p l r fuel (i+p.width) (down n p.width) (tick p i n s)

theorem traverse {p : Phase} {t : Visit} {row : List E} {arity : Nat}
    (valid : ready arity 0 t) (src : transfer seed 0 t = some row)
    (ok : p.test row) (l r : Word) (fuel i n : Nat) (s u : State)
    (fit : Related p.head i n s u) (length : Ready l r i n) (budget : n ≤ fuel) :
    ∃ j k a b, loop p l r fuel i n s = some (j,k,a) ∧ k < p.width ∧ Ready l r j k ∧
      execute t n i u = execute t k j b ∧ Related p.head j k a b := by
  have positive : 0 < p.width := by
    have check := ok
    simp only [Phase.test,Bool.and_eq_true,decide_eq_true_eq] at check
    exact check.1.1.1.1
  induction fuel generalizing i n s u with
  | zero =>
    have small : n < p.width := by omega
    exact ⟨i,n,s,u,by simp [loop,small],small,length,rfl,fit⟩
  | succ fuel ih =>
    by_cases small : n < p.width
    · exact ⟨i,n,s,u,by simp [loop,small],small,length,rfl,fit⟩
    obtain ⟨v,hv,rel⟩ := advanceGroup valid src ok i n s u fit (by omega)
    have high := l.isLt
    unfold Ready at length
    have spans : SpanOK i p.width l.toNat ∧ SpanOK i p.width r.toNat := by
      rw [span_iff,span_iff]; omega
    obtain ⟨j,k,a,b,run,rest,here,out,next⟩ :=
      ih _ _ _ _ rel (by unfold Ready; omega) (by omega)
    refine ⟨j,k,a,b,?_,rest,here,hv.trans out,next⟩
    simp [loop,small,guard,spans,decrement (n := n) (k := p.width) (by omega) (by omega),run]

structure Route where
  miss : E
  start : List E
  full : Phase
  bridge : List E
  tail : Phase
  result : E

def boot (p : Route) : Frame := ⟨.lit 0,.arg 1,p.start⟩
def handoff (p : Route) : Frame := ⟨.arg 0,.arg 1,p.bridge⟩

def Route.test (p : Route) (ref : Plan) (row : List E) :=
  p.full.test row && p.tail.test row && p.tail.width == 1 &&
  equal p.miss ref.miss &&
  establish p.full.head.fs (boot p) &&
  allEqual (outputs p.full.head (boot p)) ref.initial &&
  establish p.tail.head.fs (restore p.full.head.fs (handoff p)) &&
  allEqual ((outputs p.tail.head (handoff p)).map (replace p.full.head.fs)) p.full.head.q &&
  equal (replace p.tail.head.fs p.result) (plug (logical p.tail.head) 0 ref.result)

def Route.run (p : Route) (r : Wide) (m : Memory) : Option (Word × Memory) := do
  let a := low r
  let l := a 1
  let n := l.toNat
  if (a 3).toNat < n then return (p.miss.eval a emptyInputs,m)
  let s : State := ⟨m,evaluateAll p.start a emptyInputs,[]⟩
  let (j,k,u) ← loop p.full l (a 3) n 0 n s
  let vals := evaluateAll p.bridge (atHeader u j k) emptyInputs
  let (i,b,v) ← loop p.tail l (a 3) k j k ⟨u.mem,vals,[]⟩
  return (p.result.eval (atHeader v i b) emptyInputs,v.mem)

theorem complete {p : Route} {ref : Plan} {row : List E} {arity : Nat}
    (valid : ready arity 0 ref.body) (src : transfer seed 0 ref.body = some row)
    (ok : p.test ref row) (r : Wide) (m : Memory) :
    p.run r m = some (visible (ref.run r m)) := by
  simp only [Route.test,Bool.and_eq_true,beq_iff_eq] at ok
  obtain ⟨⟨⟨⟨⟨⟨⟨⟨full,tail⟩,one⟩,miss⟩,first⟩,init⟩,second⟩,leave⟩,exit⟩ := ok
  have good (x : Phase) (check : x.test row) : x.head.q.all (earlier 0) := by
    simp only [Phase.test,Bool.and_eq_true] at check
    exact check.1.1.2
  let a := low r
  let n := (a 1).toNat
  let s : State := ⟨m,evaluateAll p.start a emptyInputs,[]⟩
  let t : State := ⟨m,evaluateAll ref.initial a emptyInputs,[]⟩
  have hb : (boot p).args a emptyInputs = atHeader s 0 n := by
    rw [header]
    simp only [boot,Frame.args,E.eval,n,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rfl
  have initial : Related p.full.head 0 n s t := by
    refine ⟨rfl,?_,?_⟩
    · rw [← hb]; exact established first _ _
    · rw [← hb,← image (good _ full)]
      exact all_ok init _ _
  unfold Route.run Plan.run
  simp only
  split
  · rw [equal_ok miss]
    rfl
  next h =>
    have here : Ready (a 1) (a 3) 0 n := ⟨Nat.zero_add _,Nat.le_of_not_gt h⟩
    obtain ⟨j,k,u,v,left,_,more,out,rel⟩ :=
      traverse valid src full _ _ n _ _ _ _ initial here (Nat.le_refl _)
    let b := atHeader u j k
    let w : State := ⟨u.mem,evaluateAll p.bridge b emptyInputs,[]⟩
    have hc : (handoff p).args b emptyInputs = atHeader w j k := by rw [header w]; rfl
    have move : Related p.tail.head j k w v := by
      have keep := established second b emptyInputs
      rw [restores rel.2.1,hc] at keep
      refine ⟨rel.1,keep,?_⟩
      have eq := all_ok leave b emptyInputs
      have invariants : Holds p.full.head.fs b := rel.2.1
      simp only [evaluateAll,List.map_map,Function.comp_def,replace_eval invariants] at eq
      rw [← hc,← image (good _ tail)]
      exact eq.trans rel.2.2
    obtain ⟨i,d,y,z,right,done,last,endRun,same⟩ :=
      traverse valid src tail _ _ k _ _ _ _ move more (Nat.le_refl _)
    have iz : i = n := by unfold Ready at last; omega
    have dz : d = 0 := by omega
    subst i d
    have val := equal_ok exit (atHeader y n 0) emptyInputs
    rw [replace_eval same.2.1, plugged, (tracks (good _ tail) same emptyInputs).1] at val
    change (do
      let (x,q,g) ← loop p.full (a 1) (a 3) n 0 n s
      let (y,d,v) ← loop p.tail (a 1) (a 3) q x q
        ⟨g.mem,evaluateAll p.bridge (atHeader g x q) emptyInputs,[]⟩
      return (p.result.eval (atHeader v y d) emptyInputs,v.mem)) =
        some (ref.result.eval (atHeader (execute ref.body n 0 t) n 0) emptyInputs,
          (execute ref.body n 0 t).mem)
    rw [left,out,endRun,execute]
    simp only [Option.bind_eq_bind,Option.bind_some]
    change (do
      let (y,d,v) ← loop p.tail (a 1) (a 3) k j k w
      return (p.result.eval (atHeader v y d) emptyInputs,v.mem)) = _
    rw [right]
    exact congrArg some (Prod.ext val same.1)

end Batch
