-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import SameEffects
import ByteAccess
namespace ArmBlock.Values
set_option maxHeartbeats 2000000
set_option maxRecDepth 8192

open Laser.Portable ByteAccess
variable {l r : Words} {cut : Cuts} {i j x : Nat}
variable {s t u : State} {e : Env} {w : Writes} {allow : Permission}

theorem shift (ok : Valid l r cut) (run : Run l allow e i s w x u)
    (h : Related l r cut i s j t) (apart : Away e w) :
    ∃ v, Run r allow e j t w x v ∧ Result u v := by
  induction run generalizing j t with
  | block before _ ih =>
    obtain ⟨_,_,steps,last⟩ := edits ok before h (fun p x m => apart _ _ (List.mem_append_left _ m))
    obtain ⟨v,tail,final⟩ := ih last apart.tail
    exact ⟨v,.block steps tail,final⟩
  | @read e pc s a b d p value w x u code nil addr fits permitted read _ ih =>
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    obtain ⟨rfl,res,whereAt,after⟩ := pair
    have byte : value < 256 := by
      obtain ⟨_,_,rfl⟩ := Option.map_eq_some_iff.mp read
      exact Nat.mod_lt _ (by decide)
    obtain ⟨v,tail,final⟩ := ih (after value byte) apart
    exact ⟨v,.block lead.runs (.read (identified op rfl) (res.symm.trans nil)
      (whereAt.symm.trans addr) fits permitted read tail),final⟩
  | @finish e pc s x u last =>
    obtain ⟨nil,_,_,_,_,_,code,addr,value,run,finish,status,result,rfl⟩ := last
    obtain ⟨q,y,lead,pair⟩ := expose ok h
    unfold Agree at pair
    rw [code,observe] at pair
    cases op : observe q y (fetch r q) <;> rw [op] at pair <;> try contradiction
    obtain ⟨rfl,res,whereAt,val,after⟩ := pair
    subst x
    obtain ⟨_,v,tail,done,final⟩ := ret ok run after finish (by simp [Away])
    exact ⟨v,.block lead.runs (.finish ⟨res.symm.trans nil,_,_,_,_,_,identified op rfl,
      whereAt.symm.trans addr,val.symm,tail,done,final.2.symm.trans status,
      final.1.symm.trans result,rfl⟩),final⟩

theorem published (cert : Certifies l r) (run : Run l allow e 0 s w x u)
    (slot : Edit.SlotFor 8 e w) :
    ∃ v, Run r allow e 0 s w x v ∧ Result u v := by
  obtain ⟨_,ok,enter⟩ := cert
  exact shift ok run (enter s) (away (by decide) slot)

#print axioms published
end ArmBlock.Values
