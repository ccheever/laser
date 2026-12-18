-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import Move
namespace ArmBlock.Route
open Laser.Portable

-- Keep the checked portable source, result slot and entire edit log.
-- Relating flags at return is unnecessary. Recheck what the declared
-- frame actually preserves, even when the route itself succeeds.
theorem moveEdit {l r e s pc budget w x}
    (old : Edit.Agrees e s pc budget w x l) (ok : check l r = true)
    (mask : Frame.check ⟨gpr.contains,simd.contains,nzcv⟩ r = true) :
    ∃ q, Edit.Agrees e s q budget w x r := by
  obtain ⟨slot,width,empty,out,src,value,u,run,finish,status,result,mem,_⟩ := old
  obtain ⟨q,v,steps,done,data⟩ := returned ok run finish
  refine ⟨q,slot,width,empty,out,src,value,v,steps,done,?_,data.result.trans result,
    ?_,Edit.preserved mask steps⟩
  · rwa [data.r]
  · simpa only [Edit.finalMemory,data.result] using mem

end ArmBlock.Route
