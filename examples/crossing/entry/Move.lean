-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Routes
import ArmEdit
namespace ArmBlock.Route
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

open Laser.Portable
variable {l r : Words} {R : Relation} {i j k q : Nat}
variable {s t u y : State} {e : Env} {w : Writes} {op : Op}

theorem Lead.before (h : Lead r j t q y) (run : Edit.Runs r e q y w k u) :
    Edit.Runs r e j t w k u := by
  induction h with
  | same => exact run
  | step code step _ ih => exact .plain code (step e) (ih run)

theorem Lead.runs (h : Lead r j t q y) : Edit.Runs r e j t [] q y := h.before .same

theorem Meet.special (h : Meet l r R i s j t) (code : fetch l i = some op)
    (no : ∀ a, op ≠ .act a) (halt : ∀ e, next e i s op = none) :
    ∃ q y m, Lead r j t q y ∧ At s y m ∧ fetch r q = some op ∧
      (op ≠ .ret → R ⟨i+1,q+1,forget m⟩) := by
  obtain ⟨p,q,x,y,a,b,m,z,left,right,state,c,d,link,follows⟩ := h
  cases left with
  | same =>
    rw [code] at c
    cases c
    obtain ⟨rfl,rfl⟩ := other link no
    exact ⟨_,_,_,right,state,d,follows⟩
  | step f g _ =>
    rw [code] at f
    cases f
    have go := g ⟨0,fun _ => none,0⟩
    rw [halt] at go
    contradiction

theorem Meet.plain (closed : Closed l r R) (h : Meet l r R i s j t)
    (code : fetch l i = some op) (step : next e i s op = some (k,u)) :
    ∃ p v, Edit.Runs r e j t [] p v ∧ Meet l r R k u p v := by
  obtain ⟨p,q,x,y,a,b,m,z,left,right,state,c,d,link,follows⟩ := h
  cases left with
  | same =>
    rw [code] at c
    cases c
    obtain ⟨rfl,ne,v,go,post⟩ := ordinary state link step q
    exact ⟨_,_,right.before (.plain d go .same),closed _ (follows ne) _ _ post⟩
  | step f g rest =>
    rw [code] at f
    cases f
    rw [g] at step
    cases step
    exact ⟨_,_,.same,_,_,_,_,_,_,_,_,rest,right,state,c,d,link,follows⟩

theorem Bank.address (h : Bank s t) (a : Nat) (off : Addr) :
    off.get t (t.r a) = off.get s (s.r a) := by
  cases off <;> simp [Addr.get,h.r]


-- An ordinary store also stops the control-only prefix. A matched
-- instruction must use the same operation under this transfer.
theorem Meet.storeAt {d a off} (h : Meet l r R i s j t)
    (code : fetch l i = some (.act (.store d a off))) :
    ∃ q y m, Lead r j t q y ∧ At s y m ∧ fetch r q = some (.act (.store d a off)) ∧
      R ⟨i+1,q+1,forget m⟩ := by
  obtain ⟨p,q,x,y,a',b,m,z,left,right,state,c,d',link,follows⟩ := h
  cases left with
  | same =>
    rw [code] at c
    cases c
    unfold pair at link
    split at link
    · rename_i ok
      cases link
      exact ⟨_,_,_,right,state,by rw [← ok.1] at d'; exact d',follows (by simp)⟩
    · contradiction
  | step f g _ =>
    rw [code] at f
    cases f
    have go := g ⟨0,fun _ => none,off.get s (s.r a)+1⟩
    simp [next,exec,guard] at go
    contradiction

-- Induct on the original execution. A source control step need not
-- consume a target step. Each target prefix already has a finite Lead.
theorem edits (closed : Closed l r R) (run : Edit.Runs l e i s w k u)
    (h : Meet l r R i s j t) :
    ∃ q y, Edit.Runs r e j t w q y ∧ Meet l r R k u q y := by
  induction run generalizing j t with
  | same => exact ⟨_,_,.same,h⟩
  | plain code step _ ih =>
    obtain ⟨_,_,before,post⟩ := h.plain closed code step
    obtain ⟨_,_,rest,last⟩ := ih post
    exact ⟨_,_,before.thenRun rest,last⟩
  | store code empty addr align fits _ ih =>
    obtain ⟨q,y,m,lead,state,fetch',more⟩ :=
      h.special code (by simp) (fun _ => rfl)
    obtain ⟨_,_,rest,last⟩ := ih (closed _ (more (by simp)) _ _ (bank state))
    refine ⟨_,_,lead.before ?_,last⟩
    rw [← state.v]
    refine .store fetch' (state.result.trans empty) ((state.address _ _).trans addr) align fits ?_
    rw [state.v]
    exact rest
  | storeW code empty addr align fits _ ih =>
    obtain ⟨q,y,m,lead,state,fetch',more⟩ :=
      h.special code (by simp) (fun _ => rfl)
    obtain ⟨_,_,rest,last⟩ := ih (closed _ (more (by simp)) _ _ (bank state))
    refine ⟨_,_,lead.before ?_,last⟩
    rw [← state.r]
    refine .storeW fetch' (state.result.trans empty) ((state.address _ _).trans addr) align fits ?_
    rw [state.r]
    exact rest
  | @storeAt e pc s d a off p w last u code empty addr ne align fits _ ih =>
    obtain ⟨q,y,m,lead,state,fetch',more⟩ := h.storeAt code
    obtain ⟨_,_,rest,post⟩ := ih (closed _ more _ _ (bank state))
    have low : y.low d = s.low d := by simp [State.low,state.r]
    refine ⟨_,_,lead.before ?_,post⟩
    rw [← low]
    refine .storeAt fetch' (state.result.trans empty) ((state.address _ _).trans addr)
      ne align fits ?_
    rwa [low]
  | @storePost e pc s d a off w last u code empty align fits _ ih =>
    obtain ⟨q,y,m,lead,state,fetch',more⟩ :=
      h.special code (by simp) (fun _ => rfl)
    obtain ⟨_,_,rest,post⟩ := ih (closed _ (more (by simp)) _ _
      (state.set a (off.get s (s.r a))))
    have low : y.low d = s.low d := by simp [State.low,state.r]
    refine ⟨_,_,lead.before ?_,post⟩
    rw [← state.r,← low]
    refine .storePost fetch' (state.result.trans empty) ?_ ?_ ?_
    · rwa [state.r]
    · rwa [state.r]
    · rw [state.address,state.r,low]
      exact rest


theorem ret (closed : Closed l r R) (run : Edit.Runs l e i s w k u)
    (h : Meet l r R i s j t) (finish : fetch l k = some .ret) :
    ∃ q y, Edit.Runs r e j t w q y ∧ fetch r q = some .ret ∧ Bank u y := by
  obtain ⟨_,_,before,last⟩ := edits closed run h
  obtain ⟨_,_,_,lead,state,code,_⟩ := last.special finish (by simp) (fun _ => rfl)
  exact ⟨_,_,by simpa using before.thenRun lead.runs,code,state.toBank⟩

-- Return flags are intentionally not part of the calling contract.
theorem returned {fuel splits} (ok : check l r fuel splits = true)
    (run : Edit.Runs l e 0 s w k u) (finish : fetch l k = some .ret) :
    ∃ q y, Edit.Runs r e 0 s w q y ∧ fetch r q = some .ret ∧ Bank u y := by
  obtain ⟨R,start,closed⟩ := checked ok
  exact ret closed run (closed entry start s s (same s)) finish

#print axioms returned
end ArmBlock.Route
