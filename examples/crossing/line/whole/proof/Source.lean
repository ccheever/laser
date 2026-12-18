-- @ref LLP 0049.019.004#connect-the-portable-loop
import Linked
open ArmBlock Laser.Portable Laser.Dispatch
namespace Line.Search
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000

-- PC in the generated portable program immediately before the loop.
-- The loop, guard, invariants, probe and updates come from checked K.
def loopAt := resume (program.drop 3)

structure AtLoop (i : Input) (s : Locals) (lo hi : Nat) : Prop where
  line : s 0 = some (.view i.base i.cap)
  position : s 2 = some (.scalar i.x)
  lower : s 3 = some (.scalar lo)
  upper : s 4 = some (.scalar hi)

variable {i : Input} {env : Locals} {lo top : Nat}

@[simp] theorem putAt (s : Locals) (id : Nat) (v : Value) (j : Nat) :
    put s id v j = if j = id then some v else s j := rfl

theorem available (v : Ready i) (j : Nat) (b : j < i.n) :
    (restrict i).read (i.base+4*j) = some (i.e (j+1)) := by
  have := i.aligned.2.1
  simp only [restrict]
  rw [ite_eq_left (And.intro v.ok (by omega)), v.init j b]

-- A single iteration consumes five statement steps. The body is
-- interpreted symbolically up to the next loop test.
theorem iteration (v : Ready i) (p : AtLoop i env lo top) (above : lo < top)
    (fits : top ≤ i.n) (k : Nat) :
    let m := lo+(top-lo)/2
    let t := put (put env 5 (.scalar m)) 6 (.scalar (i.e (m+1)))
    Laser.Portable.run (restrict i).read (k+5) env loopAt =
      if i.e (m+1) ≤ i.x then Laser.Portable.run (restrict i).read k (put t 3 (.scalar (m+1))) loopAt
      else Laser.Portable.run (restrict i).read k (put t 4 (.scalar m)) loopAt := by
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
  by_cases accept : i.e (m+1) ≤ i.x <;>
    dsimp [m] at midOK incOK found data inside accept <;>
    simp [*, loopAt, resume, program, primary, Laser.Portable.run, tick, Test.eval, Expr.eval, Math.apply,
    Cmp.apply, checked, Laser.Portable.load, p.line, p.position, p.lower, p.upper]

-- k bounds the number of remaining probes. The exit guard and return
-- consume two ticks even for an empty input.
theorem search (v : Ready i) (k : Nat) (p : AtLoop i env lo top)
    (ok : lo ≤ top) (fits : top ≤ i.n) (size : top-lo < 2^k) :
    Laser.Portable.run (restrict i).read (5*k+2) env loopAt =
      .value (lo + rank i.e i.x lo (top-lo)) := by
  induction k generalizing env lo top with
  | zero =>
    have e : top = lo := by omega
    subst top
    simp [loopAt,resume,program,primary,Laser.Portable.run,tick,Test.eval,Expr.eval,Cmp.apply,p.lower,p.upper,rank]
  | succ k ih =>
    by_cases e : top = lo
    · subst top
      simp [loopAt,resume,program,primary,Laser.Portable.run,tick,Test.eval,Expr.eval,Cmp.apply,p.lower,p.upper,rank]
    have above : lo < top := by omega
    rw [show 5*(k+1)+2 = 5*k+2+5 by omega, iteration v p above fits]
    let d := (top-lo)/2
    let m := lo+d
    let t := put (put env 5 (.scalar m)) 6 (.scalar (i.e (m+1)))
    have mid : lo ≤ m ∧ m < top := by unfold m d; omega
    have left : d < 2^k := by rw [Nat.pow_succ] at size; unfold d; omega
    have right : top-(m+1) < 2^k := by unfold m d at *; omega
    have part := narrow v.sorted i.x lo (d+1) (top-(m+1)) (by unfold m; omega)
    rw [show d+1+(top-(m+1))=top-lo by unfold m at *; omega, ← Nat.add_assoc lo d 1] at part
    rw [part]
    by_cases b : i.e (m+1) ≤ i.x
    · have p' : AtLoop i (put t 3 (.scalar (m+1))) (m+1) top :=
        ⟨p.line,p.position,rfl,p.upper⟩
      rw [ite_eq_left b,ite_eq_left b,ih p' (by omega) fits right]
      simp only [m,Nat.add_assoc]
    · have p' : AtLoop i (put t 4 (.scalar m)) lo m :=
        ⟨p.line,p.position,p.lower,rfl⟩
      rw [ite_eq_right b,ite_eq_right b,ih p' mid.1 (by omega) (by unfold m; omega),
        rank, ite_eq_right b, show m-lo=d by unfold m; omega]
      rfl

-- A total derivation, including rejected inputs.
theorem source {s : State} (a : Args i s) (ready : i.ok → Ready i) :
    runSource (restrict i) s 110 = .value i.spec := by
  let start := initial s.r params 0
  have line : start 0 = some (.view i.base i.cap) := by
    simp [start,initial,params,primary,a.line,show word (s.r 1) = i.cap from a.cap]
  have count : start 1 = some (.scalar i.n) := by
    simp [start,initial,params,primary,show word (s.r 2) = i.n from a.used]
  have pos : start 2 = some (.scalar i.x) := by
    simp [start,initial,params,primary,show word (s.r 3) = i.x from a.pos]
  change Laser.Portable.run _ _ start _ = _
  by_cases ok : i.ok
  · have v := ready ok
    have cap : ¬i.cap > 1048576 := Nat.not_lt.mpr ok.1
    have n : ¬i.n > i.cap := Nat.not_lt.mpr ok.2
    let t := put (put start 3 (.scalar 0)) 4 (.scalar i.n)
    have p : AtLoop i t 0 i.n := ⟨line,pos,rfl,rfl⟩
    have h := search v 21 p (Nat.zero_le _) (Nat.le_refl _) (by have := v.size; omega)
    rw [v.spec]
    have first : Laser.Portable.run (restrict i).read 110 start program =
        Laser.Portable.run (restrict i).read 107 t loopAt := by
      rw [Laser.Portable.run]
      simp [tick,program,primary,Test.eval,Expr.eval,Cmp.apply,checked,line,count,cap,n]
      rw [Laser.Portable.run]
      simp [tick,Expr.eval,checked]
      rw [Laser.Portable.run]
      simp [tick,Expr.eval,count]
      rw [Laser.Portable.run, Laser.Portable.run]
      rfl
    rw [first]
    simpa [Input.totalRank] using h
  · rw [Input.spec,ite_eq_right ok,Laser.Portable.run]
    by_cases cap : i.cap > 1048576
    · simp [program,primary,tick,Expr.eval,Test.eval,Cmp.apply,checked,line,cap,Laser.Portable.run]
    · have n : i.n > i.cap := by unfold Input.ok at ok; omega
      simp [program,primary,tick,Expr.eval,Test.eval,Cmp.apply,checked,line,count,cap,n,Laser.Portable.run]

-- Total result agreement for every admissible input, including rejection.
-- No premise that either implementation succeeds or even terminates.
theorem agreement {s : State} (a : Args i s) (ready : i.ok → Ready i) :
    Agrees (restrict i) s 96 110 i.spec := by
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
    Agrees (restrict i) s 96 110 i.spec := by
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
