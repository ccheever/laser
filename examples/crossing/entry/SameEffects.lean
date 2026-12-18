-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import Values
namespace ArmBlock.Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

open Laser.Portable
variable {l r : Words} {i j k : Nat} {s t u : State} {e : Env} {post : Rel}

theorem identified {pc s code head} (h : observe pc s code = head)
    (ok : head.instruction.isSome = true) : code = head.instruction := by
  cases ins : head.instruction with
  | none => rw [ins] at ok; contradiction
  | some op => exact exactOp (pc := pc) (s := s) (by rw [h,ins])

-- @ref LLP 0049.017.010.004#replacing-a-called-procedure
-- A new text origin is permitted only because the paired steps rule
-- out PC-relative data. The output address and data map stay fixed.
theorem plain {op} (origin : Nat) (pair : Agree l r post i s j t)
    (f : fetch l i = some op) (go : next e i s op = some (k,u)) :
    ∃ p y, Edit.Runs r {e with origin} j t [] p y ∧ post k u p y := by
  unfold Agree at pair
  cases a : observe i s (fetch l i) <;> rw [a] at pair
  case pure =>
    obtain ⟨_,found,step⟩ := pureStep a
    rw [f] at found
    cases found
    rw [step] at go
    cases go
    exact ⟨_,_,.same,pair⟩
  case fork b y n =>
    obtain ⟨_,found,step⟩ := forkStep a
    rw [f] at found
    cases found
    rw [step] at go
    cases go
    cases c : observe j t (fetch r j) <;> rw [c] at pair <;> try contradiction
    obtain ⟨_,target,branch⟩ := forkStep c
    obtain ⟨eq,yes,no⟩ := pair
    refine ⟨_,_,.plain target (branch _) .same,?_⟩
    rw [← eq]
    cases test : b
    · exact no test
    exact yes test
  case output wide d z off =>
    cases wide
    case true =>
      have on := identified a rfl
      rw [f] at on
      cases on
      contradiction
    have on := identified a rfl
    rw [f] at on
    cases on
    cases c : observe j t (fetch r j) <;> rw [c] at pair <;> try contradiction
    rename_i wide' g b delta
    obtain ⟨eq,res,addr,val,after⟩ := pair
    subst wide'
    have target := identified c rfl
    simp only [next,exec,guard,Option.bind_eq_bind] at go
    split at go
    · cases go
      refine ⟨_,_,.plain target ?_ .same,after⟩
      change s.low d = t.low g at val
      simp only [next,exec,guard,← res,← addr,← val,Option.bind_eq_bind]
      split <;> first | rfl | contradiction
    contradiction
  case stop => contradiction
  all_goals
    have on := identified a rfl
    rw [f] at on
    cases on
    contradiction


variable {cut : Cuts} {w : Writes}

-- Use the finite source execution as the induction measure. The
-- target can take any finite prefix before the matching observation.
theorem edits (ok : Valid l r cut) (run : Edit.Runs l e i s w k u)
    (h : Related l r cut i s j t) (origin : Nat := e.origin) :
    ∃ q y, Edit.Runs r {e with origin} j t w q y ∧ Related l r cut k u q y := by
  induction run generalizing j t with
  | same => exact ⟨_,_,.same,h⟩
  | plain f go _ ih =>
    obtain ⟨_,_,lead,pair⟩ := expose ok h
    obtain ⟨_,_,before,post⟩ := plain origin pair f go
    obtain ⟨_,_,rest,last⟩ := ih post
    exact ⟨_,_,lead.before (before.thenRun rest),last⟩
  | @store e i s d b a off p w last u code nil addr align fits _ ih =>
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    obtain ⟨empty,whereAt,first,second,post⟩ := pair
    obtain ⟨_,_,rest,final⟩ := ih post
    refine ⟨_,_,lead.before ?_,final⟩
    rw [first,second]
    refine .store (identified op rfl) (empty.symm.trans nil) (whereAt.symm.trans addr)
      align fits ?_
    rw [← first,← second]
    exact rest
  | storeW code _ _ _ _ _ _ =>
    obtain ⟨_,_,_,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code] at pair
    contradiction
  | @storePost e i s d a off w last u code nil align fits _ ih =>
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    obtain ⟨empty,addr,value,post⟩ := pair
    obtain ⟨_,_,rest,final⟩ := ih post
    refine ⟨_,_,lead.before ?_,final⟩
    rw [value,addr]
    refine .storePost (identified op rfl) (empty.symm.trans nil) (by rwa [← addr])
      (by rwa [← addr]) ?_
    simpa only [addr,value,Edit.replay] using rest

def Result (s t : State) := s.result = t.result ∧ s.r 0 = t.r 0

theorem ret (ok : Valid l r cut) (run : Edit.Runs l e i s w k u)
    (h : Related l r cut i s j t) (finish : fetch l k = some .ret)
    (origin : Nat := e.origin) :
    ∃ q y, Edit.Runs r {e with origin} j t w q y ∧ fetch r q = some .ret ∧ Result u y := by
  obtain ⟨_,_,before,last⟩ := edits ok run h origin
  obtain ⟨q,y,lead,pair⟩ := expose ok last
  unfold Agree at pair
  rw [finish,observe] at pair
  cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
  exact ⟨_,_,by simpa using before.thenRun lead.runs,identified op rfl,pair⟩

theorem returned (cert : Certifies l r) (run : Edit.Runs l e 0 s w k u)
    (finish : fetch l k = some .ret) :
    ∃ q y, Edit.Runs r e 0 s w q y ∧ fetch r q = some .ret ∧ Result u y := by
  obtain ⟨_,ok,enter⟩ := cert
  exact ret ok run (enter s) finish

#print axioms returned
end ArmBlock.Values
