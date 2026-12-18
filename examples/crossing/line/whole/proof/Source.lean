-- @ref LLP 0049.019.004#connect-the-portable-loop
-- @ref LLP 0049.019.004#name-facts-in-the-source
import Linked
import Names
open ArmBlock Laser.Portable Laser.Dispatch
namespace Line.Search
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000

theorem sourceName : primary.name = spelling "hit" := by rfl

def anchor := primary.atLoop (.guard "lo")
def loopAt := resume anchor
def pre := entrySteps primary anchor [false]
-- Allow different work on the two paths and charge the longer one.
def arm (right : Bool) := pathSteps (bodyOf anchor) [right] + 1
def stride := max (arm true) (arm false)
def budget := stride*21+2+pre

structure AtLoop (i : Input) (s : Locals) (lo hi : Nat) : Prop where
  line : s (primary.slot "line") = some (.view i.base i.cap)
  position : s (primary.slot "x") = some (.scalar i.x)
  lower : s (primary.slot "lo") = some (.scalar lo)
  upper : s (primary.slot "hi") = some (.scalar hi)

variable {i : Input} {env : Locals} {lo top : Nat}

theorem available (v : Ready i) (j : Nat) (b : j < i.n) :
    (restrict i).read (i.base+4*j) = some (i.e (j+1)) := by
  have := i.aligned.2.1
  simp only [restrict]
  rw [ite_eq_left (And.intro v.ok (by omega)), v.init j b]

theorem iteration (v : Ready i) (p : AtLoop i env lo top) (above : lo < top)
    (fits : top ≤ i.n) :
    let m := lo+(top-lo)/2
    ∃ f, f ≤ stride ∧ ∃ t, walk (restrict i).read f env loopAt = some ([],t,loopAt) ∧
      if i.e (m+1) ≤ i.x then AtLoop i t (m+1) top else AtLoop i t lo m := by
  let m := lo+(top-lo)/2
  have bound : m < i.n := by unfold m; omega
  have size := v.size
  have cap := v.ok.2
  have midOK : m < 4294967296 := by omega
  have incOK : m+1 < 4294967296 := by omega
  have found := available v m bound
  have data : word (i.e (m+1)) = i.e (m+1) := v.word bound
  have inv1 : lo ≤ top := by omega
  have inv2 : top ≤ i.cap := by omega
  have inside : m < i.cap := by omega
  have sumOK : lo+top < 4294967296 := by omega
  have midpoint : (lo+top)/2 = lo+(top-lo)/2 := by omega
  obtain ⟨line,pos,low,high⟩ := p
  resolve_slots [line pos low high]
  dsimp only
  conv in (occs := *) loopAt => cbv
  by_cases accept : i.e (m+1) ≤ i.x
  case' pos => refine ⟨arm true,Nat.le_max_left _ _,?_⟩
  case' neg => refine ⟨arm false,Nat.le_max_right _ _,?_⟩
  all_goals
    conv in arm _ => cbv
    dsimp [m] at midOK incOK found data inside accept
    simp [*, walk, tick, Test.eval, Expr.eval, Math.apply, Cmp.apply, checked,
      Laser.Portable.load]
  case pos => exact ⟨line,pos,rfl,high⟩
  case neg => exact ⟨line,pos,low,rfl⟩

theorem exit (p : AtLoop i env lo lo) (mem : Memory) :
    Laser.Portable.run mem 2 env loopAt = .value lo := by
  obtain ⟨_,_,low,high⟩ := p
  resolve_slots [low high]
  conv in loopAt => cbv
  simp [Laser.Portable.run,tick,Test.eval,Expr.eval,Cmp.apply,low,high]

-- k bounds the number of probes.
theorem search (v : Ready i) (k : Nat) (p : AtLoop i env lo top)
    (ok : lo ≤ top) (fits : top ≤ i.n) (size : top-lo < 2^k) :
    Laser.Portable.run (restrict i).read (stride*k+2) env loopAt =
      .value (lo + rank i.e i.x lo (top-lo)) := by
  induction k generalizing env lo top with
  | zero =>
    have e : top = lo := by omega
    subst top
    simp [exit p,rank]
  | succ k ih =>
    by_cases e : top = lo
    · subst top
      rw [Nat.add_comm,stable (by rw [exit p]; rfl),exit p]
      simp [rank]
    have above : lo < top := by omega
    obtain ⟨f,le,t,steps,post⟩ := iteration v p above fits
    rw [Nat.mul_succ,Nat.add_right_comm,
      show stride*k+2+stride = stride*k+2+(stride-f)+f by omega,
      transfer steps,prependWrites,applyWrites]
    let d := (top-lo)/2
    let m := lo+d
    have mid : lo ≤ m ∧ m < top := by unfold m d; omega
    have left : d < 2^k := by rw [Nat.pow_succ] at size; unfold d; omega
    have right : top-(m+1) < 2^k := by unfold m d at *; rw [Nat.pow_succ] at size; omega
    have part := narrow v.sorted i.x lo (d+1) (top-(m+1)) (by unfold m; omega)
    rw [show d+1+(top-(m+1))=top-lo by unfold m; omega, ← Nat.add_assoc lo d 1] at part
    rw [part]
    by_cases b : i.e (m+1) ≤ i.x
    · rw [ite_eq_left b] at post
      have go := ih post (by omega) fits right
      rw [ite_eq_left b,stable (by rw [go]; rfl),go]
      simp only [m,d,Nat.add_assoc]
    · rw [ite_eq_right b] at post
      have go := ih post mid.1 (by omega) (by omega)
      rw [ite_eq_right b,stable (by rw [go]; rfl),go,
        rank, ite_eq_right b, show lo+(top-lo)/2-lo=d by unfold d; omega]
      rfl

theorem source {s : State} (a : Args i s) (ready : i.ok → Ready i) :
    runSource (restrict i) s budget = .value i.spec := by
  let start := initial s.r params 0
  have inputs : start (primary.slot "line") = some (.view i.base i.cap) ∧
      start (primary.slot "used") = some (.scalar i.n) ∧
      start (primary.slot "x") = some (.scalar i.x) := by
    refine ⟨?_,?_,?_⟩
    all_goals
      conv => lhs; arg 1; cbv
      simp [start,initial,params,primary,show word = W from rfl,a.line,a.cap,a.used,a.pos]
  obtain ⟨line,count,pos⟩ := inputs
  change Laser.Portable.run _ _ start _ = _
  resolve_slots [line count pos]
  by_cases ok : i.ok
  · have v := ready ok
    have cap : ¬i.cap > 1048576 := Nat.not_lt.mpr ok.1
    have n : ¬i.n > i.cap := Nat.not_lt.mpr ok.2
    have startLoop : ∃ t, walk (restrict i).read pre start program = some ([],t,anchor) ∧
        AtLoop i t 0 i.n := by
      conv in pre => cbv
      conv in anchor => cbv
      simp [walk,tick,program,primary,Test.eval,Expr.eval,Cmp.apply,checked,line,count,cap,n]
      exact ⟨line,pos,rfl,rfl⟩
    obtain ⟨t,steps,p⟩ := startLoop
    have h := search v 21 p (Nat.zero_le _) (Nat.le_refl _) (by have := v.size; omega)
    rw [budget,transfer steps,v.spec,prependWrites,applyWrites,← resume_run]
    simpa [Input.totalRank,loopAt] using h
  · conv in budget => cbv
    rw [Input.spec,ite_eq_right ok,Laser.Portable.run]
    by_cases cap : i.cap > 1048576
    · simp [program,primary,tick,Expr.eval,Test.eval,Cmp.apply,checked,line,cap,Laser.Portable.run]
    · have n : i.n > i.cap := by unfold Input.ok at ok; omega
      simp [program,primary,tick,Expr.eval,Test.eval,Cmp.apply,checked,line,count,cap,n,Laser.Portable.run]
-- Total result agreement for every admissible input, including rejection.
-- No premise that either implementation succeeds or even terminates.
theorem agreement {s : State} (a : Args i s) (ready : i.ok → Ready i) :
    Agrees (restrict i) s 96 budget i.spec := by
  refine connect a.free a.out (source a ready) ?_
  obtain ⟨t,r,ret,status,result,_⟩ := boundedHit a ready
  exact ⟨t,r,ret,status,result⟩

#print axioms agreement

-- Any producer may supply sorted initialized u32 words. The logical
-- zero at index 0 is a sentinel and has no corresponding load.
theorem sortedHit {i : Input} {s : State} (a : Args i s)
    (premise : i.ok → i.e 0 = 0 ∧ (∀ k, k < i.n → i.e k ≤ i.e (k+1)) ∧
      i.e i.n < 4294967296 ∧
      ∀ j, j < i.n → i.env.read (i.ptr j) = some (i.e (j+1))) :
    Agrees (restrict i) s 96 budget i.spec := by
  let j : Input := {i with a := fun k => i.e (k+1) - i.e k}
  have ready : j.ok → Ready j := by
    intro valid
    obtain ⟨zero, ordered, fits, init⟩ := premise valid
    refine ⟨valid, ?_, fits, init⟩
    intro k bound
    change k ≤ i.n at bound
    change i.e k = Line.total (fun m => i.e (m+1) - i.e m) k
    induction k with
    | zero => exact zero
    | succ k ih =>
      rw [Line.total, ← ih (by omega), Nat.add_sub_of_le (ordered k bound)]
  have args : Args j s := ⟨a.line,a.cap,a.used,a.pos,a.out,a.free⟩
  exact agreement (i:=j) args ready
#print axioms sortedHit
end Line.Search
