import SPromote.SafetyTransfer
import SPromote.MemoryPlacement
import SPromote.MemoryResources

/-!
[inferred] Equal demanded address registers make the source and target access
lists equal; region coverage and initialized-byte transport then prove safety.
-- @ref LLP 0002.003#118-s4-the-route — discharge unchanged memory access permissions on the real target.
-/
namespace SPromote.MemoryAccess
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem safe (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (related : Boundary.Related frame code host context index source target) (regions : SafetyTransfer.Regions source target)
    (address : source.machine.x rn = target.machine.x rn)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source.machine,
      FragmentV1Machine.AccessAllowed source event)
    (classified : AccessClass.Classified frame code Context.proposal.taken ⟨load,source.machine.x rn+offset,size.bytes⟩) :
    ∀ event ∈ Lower.accesses (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) target.machine,
      FragmentV1Machine.AccessAllowed target event := by
  intro event member
  rw [MemoryResources.accesses,←address] at member
  have same : event = ⟨load,source.machine.x rn+offset,size.bytes⟩ := List.mem_singleton.mp member
  subst event
  apply SafetyTransfer.access frame code host context index source target related regions _
    (sourceSafe _ (by rw [MemoryResources.accesses]; exact List.mem_cons_self)) classified

#print axioms safe
end SPromote.MemoryAccess
