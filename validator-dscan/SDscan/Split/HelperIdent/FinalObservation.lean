import SDscan.Split.HelperIdent.Trace
import SPromote.Observation

/-! [inferred] Public output buffers are disjoint from the ignored private
callee frames. The paired final bytes and registers transport the checked
observation, including initialized-byte validation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve the complete public observation.
-/
namespace SDscan.Split.HelperIdent.Contextual
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

 theorem public_common (run : Run 0) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 run.a)
    (nonprivate : region.role ≠ .frames) (address : Addr) (inside : region.Contains address) : Common run.a address := by
  have entryMember : region ∈ entryRegions lexerS3 run.a := by
    rw [SPromote.ShiftedRegions.split]
    exact List.mem_append_left _ member
  have disjoint := privateFrameRegion_disjoint run.contract entryMember nonprivate
  have outside : ¬ (run.a.frames.toNat ≤ address.toNat ∧ address.toNat < run.a.frames.toNat+25904) := by
    change (privateFrameRegion lexerS3 run.a).Disjoint region at disjoint
    simp only [privateFrameRegion,Region.Disjoint,Region.Contains] at disjoint inside
    change run.a.frames.toNat+25904 ≤ region.base.toNat ∨ region.base.toNat+region.bytes ≤ run.a.frames.toNat at disjoint
    omega
  refine ⟨Or.inl ⟨region,member,inside⟩,?_⟩
  intro offset selected j jb equal
  have bound := ignored_bounds offset selected
  have number := SPromote.PrivateMemory.byte_toNat run.a.frames (offset+j) 25904 run.entry.frameNoWrap (by omega)
  rw [←equal] at number
  exact outside (by rw [number]; omega)

 theorem final_observation (run : Run 0) (source target : FragmentV1Machine.State) (exited : Exited run source target)
    (observed : SShape.shapedImage.machine.observation run.a source = some run.observation) :
    localImage.machine.observation run.a target = some run.observation := by
  have tokens (i : Nat) (bound : i < 16*run.a.tokenCapacity) :=
    public_common run (S4Shape.V2.RootMemory.tokenRegion run.a)
      (by change S4Shape.V2.RootMemory.tokenRegion run.a ∈ [_,S4Shape.V2.RootMemory.tokenRegion run.a,_,_,_,_]; simp)
      (by change BufferRole.tokens ≠ .frames; decide) _
      (Hoare.CoreRules.region_offset_contains _
        (run.contract.2.2.2.2.2.2.1 _ (S4Shape.V2.RootMemory.token_member run.a)).1 i (by change i < run.a.tokenCapacity*16; omega))
  have refusals (i : Nat) (bound : i < 240) :=
    public_common run (S4Shape.V2.RootMemory.refusalRegion run.a)
      (by change S4Shape.V2.RootMemory.refusalRegion run.a ∈ [_,_,S4Shape.V2.RootMemory.refusalRegion run.a,_,_,_]; simp)
      (by change BufferRole.refusals ≠ .frames; decide) _
      (Hoare.CoreRules.region_offset_contains _
        (run.contract.2.2.2.2.2.2.1 _ (S4Shape.V2.RootMemory.refusal_member run.a)).1 i bound)
  have registers (q : Fin 31) (member : q.val ∈ [0,1,2]) := exited.registers q (by
    have selected : ∀ q ∈ [0,1,2], q ∈ exitLive := by decide +kernel
    exact selected q.val member)
  change observeChecked run.a target.machine.mem target.initialized (target.machine.x 0).toNat
    (target.machine.x 1).toNat (target.machine.x 2).toNat = some run.observation
  rw [←registers 0 (by decide),←registers 1 (by decide),←registers 2 (by decide)]
  exact SPromote.Observation.checked run.a source target
    (fun i bound => exited.memory _ (tokens i bound)) (fun i bound => exited.memory _ (refusals i bound)) _ _ _ run.observation observed

#print axioms final_observation
end SDscan.Split.HelperIdent.Contextual
