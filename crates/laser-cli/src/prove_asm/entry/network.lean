-- @ref LLP 0049.017.013.007#one-rule-for-a-transition
namespace Batch
open Local Local.Final Group

structure Node where
  pc : Nat
  lo : Nat
  hi : Nat
  rank : Nat
  head : Boundary
  body : Flow

structure Network where
  miss : E
  start : Flow
  nodes : List Node

namespace Network
def period (g : Network) := g.nodes.length + 1
def find (g : Network) (pc : Nat) := g.nodes.find? fun v => v.pc == pc

def entry (g : Network) (p : Plan) : Predicate := fun lo hi e =>
  match e with
  | .send pc 0 _ args =>
    match g.find pc with
    | none => false
    | some v =>
      let f : Frame := ⟨.lit 0,.arg 1,args⟩
      decide (v.lo ≤ lo ∧ hi ≤ v.hi) &&
        establish v.head.fs f && allEqual (outputs v.head f) p.initial
  | _ => false

-- @ref LLP 0049.017.013.009#one-final-transition
def resultAt (head : Boundary) (val result : E) (last : Frame) :=
  equal (replace head.fs val) (plug last 0 result)

def edge (g : Network) (p : Plan) (row : List E) (u : Node) : Predicate := fun lo hi e =>
  match e with
  | .send pc k cells args =>
    match g.find pc with
    | none => false
    | some v =>
      decide (k ≤ lo ∧ (0 < k ∨ v.rank < u.rank) ∧ v.lo ≤ lo-k ∧ hi-k ≤ v.hi) &&
        (Phase.mk k u.head v.head cells.read args).test row
  | .finish k cells val =>
    decide (k ≤ lo ∧ hi ≤ k+1) && earlier 0 p.result &&
      covers u.head.fs row cells.read (resultAt u.head val p.result) k 0 (logical u.head)

def valid (g : Network) (p : Plan) (row : List E) (u : Node) :=
  decide (u.rank < g.period) && u.head.q.all (earlier 0) &&
    u.body.check (g.edge p row u) u.lo u.hi

def test (g : Network) (p : Plan) (row : List E) :=
  equal g.miss p.miss && g.start.check (g.entry p) 0 (2^32) &&
    g.nodes.all (g.valid p row)

abbrev Result := Option (Word × Memory)

-- Preserve the physical execution model. Fuel only bounds unfolding.
-- Neither the source projection nor retained facts feed execution.
def walk (g : Network) (l r : Word) : Nat → Nat → Nat → Nat → State → Result
  | 0, _, _, _, _ => none
  | fuel+1, pc, i, n, s => do
    let u ← g.find pc
    let a := atHeader s i n
    let m := inputs s.mem i
    match ← u.body.pick a m n with
    | .finish k cells x =>
      guard (SpanOK i k l.toNat ∧ SpanOK i k r.toNat)
      return (x.eval a m,applyWindow cells.read a m i k s.mem)
    | .send dst k cells args =>
      guard (SpanOK i k l.toNat ∧ SpanOK i k r.toNat)
      let t : State := ⟨applyWindow cells.read a m i k s.mem,evaluateAll args a m,[]⟩
      g.walk l r fuel dst (i+k) (down n k) t

def run (g : Network) (r : Wide) (m : Memory) : Result := do
  let a := low r
  let n := (a 1).toNat
  if (a 3).toNat < n then return (g.miss.eval a emptyInputs,m)
  let .send pc 0 _ args ← g.start.pick a emptyInputs n | none
  g.walk (a 1) (a 3) (n*g.period+g.period) pc 0 n ⟨m,evaluateAll args a emptyInputs,[]⟩

def answer (p : Plan) (u : State) (i : Nat) :=
  (p.result.eval (atHeader u i 0) emptyInputs,u.mem)

theorem path {arity : Nat} {p : Plan} {row : List E} {g : Network}
    (ready : ready arity 0 p.body) (src : transfer seed 0 p.body = some row)
    (checked : g.nodes.all (g.valid p row)) (l r : Word)
    (fuel pc : Nat) (u : Node) (i n : Nat) (s t : State)
    (found : g.find pc = some u) (len : Ready l r i n)
    (lo : u.lo ≤ n) (hi : n < u.hi) (rel : Related u.head i n s t)
    (cost : n*g.period+u.rank < fuel) :
    g.walk l r fuel pc i n s = some (answer p (execute p.body n i t) l.toNat) := by
  induction fuel generalizing pc u i n s t with
  | zero => omega
  | succ fuel ih =>
    have ok := List.all_eq_true.mp checked u (List.mem_of_find?_eq_some found)
    simp only [valid,Bool.and_eq_true] at ok
    have bound := l.isLt
    unfold Ready at len
    have fits : n < 2^32 := by omega
    have count : atHeader s i n 1 = BitVec.ofNat 32 n := by rw [header]; rfl
    obtain ⟨e,a,b,h,lower,upper,edgeOK⟩ :=
      selects _ _ (inputs s.mem i) _ count fits _ _ lo hi ok.2
    rw [walk]
    simp only [found,Option.bind_eq_bind,Option.bind_some,h]
    cases e with
    | finish k cells x =>
      simp only [edge,Bool.and_eq_true,decide_eq_true_eq] at edgeOK
      have exactWidth : n = k := by omega
      subst n
      have ix : i+k = l.toNat := len.1
      have spans : SpanOK i k l.toNat ∧ SpanOK i k r.toNat := by
        rw [span_iff,span_iff]; omega
      obtain ⟨v,last,steps,mem,tracked,final⟩ :=
        advanceWindow ready src ok.1.2 edgeOK.2 i k s t rel (Nat.le_refl k)
      have val := equal_ok final (atHeader s i k) (inputs s.mem i)
      rw [replace_eval rel.2.1,plugged,tracked.1,no_samples _ edgeOK.1.2] at val
      rw [Nat.sub_self,ix] at val steps
      simp [guard,spans,steps,execute,answer,val,mem]
    | send dst k cells args =>
      unfold edge at edgeOK
      cases dest : g.find dst with
      | none => simp [dest] at edgeOK
      | some v =>
        simp only [dest,Bool.and_eq_true,decide_eq_true_eq] at edgeOK
        obtain ⟨⟨room,decreases,lowOK,highOK⟩,stepOK⟩ := edgeOK
        have bounded := List.all_eq_true.mp checked v (List.mem_of_find?_eq_some dest)
        simp only [valid,Bool.and_eq_true,decide_eq_true_eq] at bounded
        have small := bounded.1.1
        have less : (n-k)*g.period+v.rank < fuel := by
          rcases decreases with took|forward
          · have lt := Nat.mul_le_mul_right g.period (show n-k+1 ≤ n by omega)
            rw [Nat.succ_mul] at lt
            omega
          · have lt := Nat.mul_le_mul_right g.period (Nat.sub_le n k)
            omega
        have haveRoom : k ≤ n := by omega
        obtain ⟨w,eq,next⟩ := advanceGroup ready src stepOK i n s t rel haveRoom
        have spans : SpanOK i k l.toNat ∧ SpanOK i k r.toNat := by
          rw [span_iff,span_iff]; omega
        simp only [guard,spans,
          decrement haveRoom fits,eq]
        exact ih dst v _ _ _ w dest (by unfold Ready; omega) (by omega) (by omega) next less

end Network

theorem complete {g : Network} {ref : Plan} {row : List E} {arity : Nat}
    (valid : ready arity 0 ref.body) (src : transfer seed 0 ref.body = some row)
    (ok : g.test ref row) (r : Wide) (m : Memory) :
    g.run r m = some (visible (ref.run r m)) := by
  simp only [Network.test,Bool.and_eq_true] at ok
  let a := low r
  let n := (a 1).toNat
  unfold Network.run Plan.run
  simp only
  split
  · rw [equal_ok ok.1.1]
    rfl
  next h =>
    have here : Ready (a 1) (a 3) 0 n := ⟨Nat.zero_add _,Nat.le_of_not_gt h⟩
    obtain ⟨e,l,b,hp,lo,hi,init⟩ := selects _ a emptyInputs n
      (by simp [n,BitVec.ofNat_toNat]) (a 1).isLt _ _ (Nat.zero_le _) (a 1).isLt ok.1.2
    cases e with
    | finish => contradiction
    | send pc k cells args =>
      cases k with
      | succ => contradiction
      | zero =>
        cases found : g.find pc with
        | none => simp [Network.entry,found] at init
        | some u =>
          simp only [Network.entry,found,Bool.and_eq_true,decide_eq_true_eq] at init
          have good := List.all_eq_true.mp ok.2 u (List.mem_of_find?_eq_some found)
          simp only [Network.valid,Bool.and_eq_true,decide_eq_true_eq] at good
          let s : State := ⟨m,evaluateAll args a emptyInputs,[]⟩
          let t : State := ⟨m,evaluateAll ref.initial a emptyInputs,[]⟩
          let frame : Frame := ⟨.lit 0,.arg 1,args⟩
          have hb : frame.args a emptyInputs = atHeader s 0 n := by
            rw [header]
            simp only [frame,Frame.args,E.eval,n,BitVec.ofNat_toNat,BitVec.setWidth_eq]
            rfl
          have rel : Related u.head 0 n s t := by
            refine ⟨rfl,?_,?_⟩
            · rw [← hb]; exact established init.1.2 _ _
            · rw [← hb,← image good.1.2]
              exact all_ok init.2 _ _
          dsimp only [a,n] at hp
          simp only [hp,Option.bind_eq_bind,Option.bind_some]
          exact Network.path valid src ok.2 _ _ _ _ u 0 n s t found here
            (by omega) (by omega) rel (Nat.add_lt_add_left good.1.1 _)

end Batch
