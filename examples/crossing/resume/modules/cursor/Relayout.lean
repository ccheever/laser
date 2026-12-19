-- @ref LLP 0049.017.010.003#moving-machine-control-flow
import LinkedWalk
import MoveBytes
import ValueBytes
open ArmBlock
namespace PCs.Machine

variable {l r : Words}

-- @ref LLP 0049.017.010.003#following-values-across-register-choices
-- Both control-flow and value transfer retain the same edit trace.
def Replays (l r : Words) :=
  ∀ {allow e s w x u}, ByteAccess.Run l allow e 0 s w x u → ArmBlock.Edit.SlotFor 8 e w →
    ∃ y, ByteAccess.Run r allow e 0 s w x y

theorem moveAgreement (ok : Replays l r) (mask : frame.check r = true)
    {v e s x heap events} (h : Agreement l v e s x heap events) :
    Agreement r v e s x heap events := by
  obtain ⟨w,u,run,_,rest⟩ := h
  obtain ⟨y,run'⟩ := ok run rest.2.2.1
  exact ⟨w,y,run',run'.kept mask,rest⟩

theorem replay (proof : Certificate l) (ok : Replays l r)
    (mask : frame.check r = true) : Certificate r := by
  intro v e s h input safe initial
  obtain ⟨⟨x,heap,events,src,agrees⟩,provider⟩ := proof v e s h input safe initial
  refine ⟨⟨x,heap,events,src,moveAgreement ok mask agrees⟩,?_⟩
  intro size layout
  obtain ⟨row,p,o,f,a,linked⟩ := provider size layout
  exact ⟨row,p,o,f,a,moveAgreement ok mask linked⟩

theorem transfer (proof : Certificate l) (ok : Route.check l r = true)
    (mask : frame.check r = true) : Certificate r :=
  replay proof (fun run _ => (Route.published ok run).imp fun _ h => h.1) mask

theorem reassign (proof : Certificate l) (ok : Values.Certifies l r)
    (mask : frame.check r = true) : Certificate r :=
  replay proof (fun run slot => (Values.published ok run slot).imp fun _ h => h.1) mask

#print axioms transfer
#print axioms reassign
end PCs.Machine
