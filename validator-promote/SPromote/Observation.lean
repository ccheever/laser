import SPromote.PublicDomain
import S4Shape.V2.RootMemory.Records

/-!
[inferred] Returned registers and framed output bytes transport the checked
scanner observation, including its initialized-byte requirement.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve the actual observed scanner result.
-/
namespace SPromote.Observation
open Validator Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

theorem checked (a : EntryInput) (source target : FragmentV1Machine.State)
    (tokens : ∀ i, i < 16*a.tokenCapacity →
      source.machine.mem (a.tokens+BitVec.ofNat 64 i) = target.machine.mem (a.tokens+BitVec.ofNat 64 i) ∧
      source.initialized (a.tokens+BitVec.ofNat 64 i) = target.initialized (a.tokens+BitVec.ofNat 64 i))
    (refusals : ∀ i, i < 240 →
      source.machine.mem (a.refusals+BitVec.ofNat 64 i) = target.machine.mem (a.refusals+BitVec.ofNat 64 i) ∧
      source.initialized (a.refusals+BitVec.ofNat 64 i) = target.initialized (a.refusals+BitVec.ofNat 64 i))
    (ntok nref consumed : Nat) (observation : Showcase.FragmentV1.Observation)
    (observed : observeChecked a source.machine.mem source.initialized ntok nref consumed = some observation) :
    observeChecked a target.machine.mem target.initialized ntok nref consumed = some observation := by
  unfold observeChecked at observed ⊢
  split at observed
  · rename_i valid
    have checked := valid
    simp only [Bool.and_eq_true,decide_eq_true_eq] at checked
    have tokenBound : ntok ≤ a.tokenCapacity := checked.1.1.1
    have refusalBound : nref ≤ 20 := checked.1.1.2
    have sourceInit := checked.2
    have targetInit : observedInitialized a target.initialized ntok nref = true := by
      unfold observedInitialized at sourceInit ⊢
      by_cases selected : nref = 0 <;> simp only [selected,↓reduceIte] at sourceInit ⊢
      · apply List.all_eq_true.mpr
        intro byte member
        have bound := List.mem_range.mp member
        rw [←(tokens byte (by omega)).2]
        exact List.all_eq_true.mp sourceInit byte member
      · apply List.all_eq_true.mpr
        intro byte member
        have bound := List.mem_range.mp member
        rw [←(refusals byte (by omega)).2]
        exact List.all_eq_true.mp sourceInit byte member
    have same : observe a source.machine.mem ntok nref consumed = observe a target.machine.mem ntok nref consumed := by
      apply observation_congr a source.machine.mem target.machine.mem ntok nref consumed
      · intro _ i bound
        apply S4Shape.V2.RootMemory.token_of_fields
        intro field fit
        apply Lower.readLE_congr
        intro byte byteBound
        simpa only [BitVec.ofNat_add,BitVec.add_assoc] using (tokens (16*i+field+byte) (by omega)).1
      · intro _ i bound
        apply S4Shape.V2.RootMemory.refusal_of_fields
        intro field fit
        apply Lower.readLE_congr
        intro byte byteBound
        simpa only [BitVec.ofNat_add,BitVec.add_assoc] using (refusals (12*i+field+byte) (by omega)).1
    have targetValid : (decide (ntok ≤ a.tokenCapacity) && decide (nref ≤ 20) && decide (consumed ≤ a.n) &&
        observedInitialized a target.initialized ntok nref) = true := by
      simp only [Bool.and_eq_true,decide_eq_true_eq]
      exact ⟨checked.1,targetInit⟩
    rw [if_pos targetValid,←same]
    exact observed
  · contradiction

theorem machine (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (extent : 4*8985 ≤ a.imageBytes) (source target : FragmentV1Machine.State) (host : Addr)
    (returned : Boundary.Returned a.frames a.imageBase host source target)
    (observation : Showcase.FragmentV1.Observation)
    (observed : SInline.inlineRecipeImage.machine.observation a source = some observation) :
    promotedImage.machine.observation a target = some observation := by
  have bytes := PublicDomain.output_bytes a memory contract extent source target a.frames a.imageBase host rfl rfl returned
  have registers (r : Fin 31) (member : r.val ∈ [0,1,2]) : source.machine.x r = target.machine.x r := returned.result r member
  change observeChecked a target.machine.mem target.initialized (target.machine.x 0).toNat (target.machine.x 1).toNat
    (target.machine.x 2).toNat = some observation
  rw [←registers 0 (by decide),←registers 1 (by decide),←registers 2 (by decide)]
  exact checked a source target bytes.1 bytes.2 _ _ _ observation observed

#print axioms checked
#print axioms machine
end SPromote.Observation
