-- @ref LLP 0049.017.010.003#following-values-across-register-choices
import SameEffects
namespace ArmBlock.Values

-- The caller must permit the target frame. Do not inherit it from
-- the reference, even when both images compute exactly the same value.
theorem replace {l r e s pc budget w x} {allowed : Frame}
    (old : Edit.Agrees e s pc budget w x l) (cert : Certifies l r)
    (ok : allowed.check r = true) :
    ∃ q, Edit.Agrees e s q budget w x r allowed := by
  obtain ⟨slot,width,empty,out,src,value,u,run,finish,status,result,mem,_⟩ := old
  obtain ⟨q,v,steps,done,data⟩ := returned cert run finish (away (by decide) slot)
  refine ⟨q,slot,width,empty,out,src,value,v,steps,done,data.2.symm.trans status,
    data.1.symm.trans result,?_,Edit.preserved ok steps⟩
  simpa only [Edit.finalMemory,← data.1] using mem

end ArmBlock.Values
