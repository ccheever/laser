import SPromote.FrameRuntime
import SPromote.MemoryResources
import SPromote.ActualTransfers

/-!
[inferred] Retained loads transfer source initialization byte by byte; inserted
reloads use the actual preceding call-spill initialization invariant.
-- @ref LLP 0002.003#118-s4-the-route — derive safe target private reads without eager home initialization.
-/
namespace SPromote.FrameSafe
open Validator Showcase.FragmentV1 Lower.FragmentV1 CopyMachine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem retained_load (frame code host : Addr) (context index : Nat) (source target : FragmentV1Machine.State)
    (rt : Fin 31) (slot : Fin 3238) (related : Boundary.Related frame code host context index source target)
    (runtime : FrameRuntime.Valid frame target)
    (fixed : Static.plan (ScalarMachine.slotName slot) = ScalarMachine.slotName slot)
    (sourceSafe : ∀ event ∈ Lower.accesses (.memory true .x (Recipe.reg rt) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) source.machine,
      FragmentV1Machine.AccessAllowed source event) :
    ∀ event ∈ Lower.accesses (.memory true .x (Recipe.reg rt) 6 (.offset (BitVec.ofNat 64 (8*slot.val)))) target.machine,
      FragmentV1Machine.AccessAllowed target event := by
  apply FrameRuntime.copy frame target (.load rt slot) runtime related.targetBase
  have allowed := sourceSafe ⟨true,source.machine.x 6+BitVec.ofNat 64 (8*slot.val),8⟩ (by
    rw [show (6 : Arm64.Reg) = Recipe.reg 6 from rfl,MemoryResources.accesses]
    exact List.mem_cons_self)
  obtain ⟨_,_,_,_,_,_,initialized⟩ := allowed
  change ∀ byte, byte < 8 → target.initialized (frame+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true
  intro byte bound
  apply related.retainedInit slot fixed byte bound
  change ∀ byte, byte < 8 → source.initialized (source.machine.x 6+BitVec.ofNat 64 (8*slot.val)+BitVec.ofNat 64 byte) = true at initialized
  rw [related.sourceBase] at initialized
  exact initialized byte bound

theorem reload_needs (call : Nat) (frame : Addr) (target : FragmentV1Machine.State)
    (initialized : ∀ location ∈ Target.callAt call, SlotInitialized target (frame+BitVec.ofNat 64 (location-100000))) :
    ∀ operation ∈ Transfers.reloads call, CopySafety.Needs frame target operation := by
  intro operation member
  have symbolic : operation.pair ∈ Context.reloads call := by
    rw [←(ActualTransfers.valid call).reloadPairs]
    exact List.mem_map.mpr ⟨operation,member,rfl⟩
  obtain ⟨location,_,rfl⟩ := List.mem_map.mp member
  obtain ⟨other,otherMember,pairEq⟩ := List.mem_map.mp symbolic
  have slotEq := congrArg Prod.snd pairEq
  change other = ScalarMachine.slotName (Transfers.slot location) at slotEq
  have offset : 8*(Transfers.slot location).val = other-100000 := by simp only [ScalarMachine.slotName] at slotEq; omega
  change SlotInitialized target (frame+BitVec.ofNat 64 (8*(Transfers.slot location).val))
  rw [offset]
  exact initialized other otherMember

#print axioms retained_load
#print axioms reload_needs
end SPromote.FrameSafe
