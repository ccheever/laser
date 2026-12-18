-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Move
import ByteAccess
namespace ArmBlock.Route
set_option maxRecDepth 4096
set_option maxHeartbeats 1200000

open Laser.Portable ByteAccess
variable {l r : Words} {R : Relation} {i j x : Nat}
variable {s t u : State} {e : Env} {w : Writes} {allow : Permission}

theorem shift (closed : Closed l r R) (run : Run l allow e i s w x u)
    (h : Meet l r R i s j t) :
    ∃ v, Run r allow e j t w x v ∧ Bank u v := by
  induction run generalizing j t with
  | block before _ ih =>
    obtain ⟨_,_,steps,last⟩ := edits closed before h
    obtain ⟨v,tail,final⟩ := ih last
    exact ⟨v,.block steps tail,final⟩
  | read code empty addr fits permitted read _ ih =>
    obtain ⟨_,_,_,lead,state,fetch',more⟩ := h.special code (by simp) (fun _ => rfl)
    obtain ⟨v,tail,final⟩ := ih (closed _ (more (by simp)) _ _ (state.set _ _))
    exact ⟨v,.block lead.runs (.read fetch' (state.result.trans empty)
      (by rwa [state.r]) fits permitted read tail),final⟩
  | @finish e pc s x u last =>
    obtain ⟨empty,_,_,_,_,_,code,addr,value,run,finish,status,result,rfl⟩ := last
    obtain ⟨_,_,_,lead,state,fetch',more⟩ := h.special code (by simp) (fun _ => rfl)
    obtain ⟨_,v,tail,done,final⟩ :=
      ret closed run (closed _ (more (by simp)) _ _ (state.publish x)) finish
    exact ⟨v,.block lead.runs (.finish ⟨state.result.trans empty,_,_,_,_,_,fetch',
      (state.address _ _).trans addr,by rwa [state.r],tail,done,by rwa [final.r],
      final.result.trans result,rfl⟩),final⟩

theorem published {fuel splits} (ok : check l r fuel splits = true)
    (run : Run l allow e 0 s w x u) :
    ∃ v, Run r allow e 0 s w x v ∧ Bank u v := by
  obtain ⟨R,start,closed⟩ := checked ok
  exact shift closed run (closed entry start s s (same s))

#print axioms published
end ArmBlock.Route
