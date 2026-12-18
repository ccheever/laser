-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import LinkedWalk
import MoveBytes
open ArmBlock
namespace PCs.Machine

variable {l r : Words} {fuel splits : Nat}

theorem moveAgreement (ok : Route.check l r fuel splits = true) (mask : frame.check r = true)
    {v e s x heap events} (h : Agreement l v e s x heap events) :
    Agreement r v e s x heap events := by
  obtain ⟨w,u,run,_,rest⟩ := h
  obtain ⟨y,run',_⟩ := Route.published ok run
  exact ⟨w,y,run',run'.kept mask,rest⟩

theorem transfer (proof : Certificate l) (ok : Route.check l r = true)
    (mask : frame.check r = true) : Certificate r := by
  intro v e s h input safe initial
  obtain ⟨⟨x,heap,events,src,agrees⟩,provider⟩ := proof v e s h input safe initial
  refine ⟨⟨x,heap,events,src,moveAgreement ok mask agrees⟩,?_⟩
  intro size layout
  obtain ⟨row,p,o,f,a,linked⟩ := provider size layout
  exact ⟨row,p,o,f,a,moveAgreement ok mask linked⟩

#print axioms transfer
end PCs.Machine
