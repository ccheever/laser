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
      refine ⟨_,_,.plain target ?_ .same,after.1⟩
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

-- @ref LLP 0050.001.008#one-contract-across-store-schedules
-- Lift the slot fact from the whole write trace. Subtraces do not
-- infer a slot width. The caller retains the full SlotFor proof.
def Away (e : Env) (w : Writes) := ∀ p x, (p,x) ∈ w → p ≠ e.output

theorem away {bytes : Nat} (width : 0 < bytes) (slot : Edit.SlotFor bytes e w) : Away e w := by
  intro p x member
  have := slot.2.2 p x member
  omega

theorem Away.tail {v : Writes} (ok : Away e (v ++ w)) : Away (Edit.replay e v) w :=
  fun p x h => ok p x (List.mem_append_right v h)

theorem Away.rest {p x} (ok : Away e ((p,x)::w)) : Away (Edit.replay e [(p,x)]) w :=
  fun a v h => ok a v (List.mem_cons_of_mem _ h)

-- Use the finite source execution as the induction measure. The
-- target can take any finite prefix before the matching observation.
theorem edits (ok : Valid l r cut) (run : Edit.Runs l e i s w k u)
    (h : Related l r cut i s j t) (apart : Away e w) (origin : Nat := e.origin) :
    ∃ q y, Edit.Runs r {e with origin} j t w q y ∧ Related l r cut k u q y := by
  induction run generalizing j t with
  | same => exact ⟨_,_,.same,h⟩
  | plain f go _ ih =>
    obtain ⟨_,_,lead,pair⟩ := expose ok h
    obtain ⟨_,_,before,post⟩ := plain origin pair f go
    obtain ⟨_,_,rest,last⟩ := ih post apart
    exact ⟨_,_,lead.before (before.thenRun rest),last⟩
  | @store e i s d b a off p w last u code nil addr align fits _ ih =>
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    obtain ⟨empty,whereAt,first,second,post⟩ := pair
    obtain ⟨_,_,rest,final⟩ := ih post apart.tail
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
  | @storeAt e i s d a off p w last u code nil addr ne align fits _ ih =>
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    rename_i wide g b delta
    obtain ⟨rfl,empty,whereAt,value,_,post⟩ := pair
    obtain ⟨_,_,rest,final⟩ := ih post apart.rest
    change s.low d = y.low g at value
    refine ⟨_,_,lead.before ?_,final⟩
    rw [value]
    refine .storeAt (identified op rfl) (empty.symm.trans nil) (whereAt.symm.trans addr)
      ne align fits ?_
    rwa [← value]
  | @storePost e i s d a off w last u code nil align fits _ ih =>
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    case write =>
      obtain ⟨empty,addr,value,post⟩ := pair
      obtain ⟨_,_,rest,final⟩ := ih post apart.rest
      refine ⟨_,_,lead.before ?_,final⟩
      rw [value,addr]
      refine .storePost (identified op rfl) (empty.symm.trans nil) (by rwa [← addr])
        (by rwa [← addr]) ?_
      simpa only [addr,value,Edit.replay] using rest
    case output =>
      obtain ⟨rfl,empty,addr,value,post⟩ := pair
      obtain ⟨_,_,rest,final⟩ := ih post apart.rest
      have live : X (s.r a) = s.r a := Nat.mod_eq_of_lt (by omega)
      refine ⟨_,_,lead.before ?_,final⟩
      rw [value]
      refine .storeAt (identified op rfl) (empty.symm.trans nil) (addr.symm.trans live)
        (apart _ (s.low d) (by simp)) align fits ?_
      rwa [← value]

def Result (s t : State) := s.result = t.result ∧ s.r 0 = t.r 0

theorem ret (ok : Valid l r cut) (run : Edit.Runs l e i s w k u)
    (h : Related l r cut i s j t) (finish : fetch l k = some .ret)
    (apart : Away e w) (origin : Nat := e.origin) :
    ∃ q y, Edit.Runs r {e with origin} j t w q y ∧ fetch r q = some .ret ∧ Result u y := by
  obtain ⟨_,_,before,last⟩ := edits ok run h apart origin
  obtain ⟨q,y,lead,pair⟩ := expose ok last
  unfold Agree at pair
  rw [finish,observe] at pair
  cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
  exact ⟨_,_,by simpa using before.thenRun lead.runs,identified op rfl,pair⟩

theorem returned (cert : Certifies l r) (run : Edit.Runs l e 0 s w k u)
    (finish : fetch l k = some .ret) (apart : Away e w) :
    ∃ q y, Edit.Runs r e 0 s w q y ∧ fetch r q = some .ret ∧ Result u y := by
  obtain ⟨_,ok,enter⟩ := cert
  exact ret ok run (enter s) finish apart

#print axioms returned
end ArmBlock.Values
