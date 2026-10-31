import SDscan.Split.InlineIdent.Origins.Computations

/-! [inferred] Narrow unsigned masks preserve an upper cursor bound.
-- @ref LLP 0002.003#34-producers — masking cannot increase an unsigned word.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_mask_holds (a : EntryInput) (host value mask : Addr) (fact : OriginFact)
    (holds : fact.Holds a host value) :
    OriginFact.Holds a host {upper := some mask.toNat,nUpper := fact.nUpper} (value &&& mask) := by
  have below : (value &&& mask).toNat ≤ value.toNat := by
    rw [BitVec.toNat_and]
    exact Nat.and_le_left
  have masked : (value &&& mask).toNat ≤ mask.toNat := by
    rw [BitVec.toNat_and]
    exact Nat.and_le_right
  refine ⟨?_,Nat.zero_le _,?_,?_⟩
  · intros; contradiction
  · intro upper same
    have equal : mask.toNat = upper := Option.some.inj same
    exact equal ▸ masked
  · intro upper same
    have bound := holds.2.2.2 upper same
    omega

theorem origin_masks7 : Arm64.decodeBitMasks .x64 true 7 0 false = some (255#64,255#64) := by decide +kernel
theorem origin_masks31 : Arm64.decodeBitMasks .x64 true 31 0 false = some (4294967295#64,4294967295#64) := by decide +kernel

theorem origin_narrow_value (s : Arm64.State) (d source : Reg) (bound : d.toNat < 31)
    (top : Nat) (bits : top = 7 ∨ top = 31) :
    (Arm64.exec (.bitfield .x64 false d source 0 top) s).x ⟨d.toNat,bound⟩ =
      s.readX source &&& BitVec.ofNat 64 (2^(top+1)-1) := by
  rcases bits with rfl|rfl
  all_goals
    simp [Arm64.execBitfield,Arm64.State.read,Arm64.State.write,Arm64.Width.bits,
      Arm64.State.writeX,bound,Recipe.rotate_zero,BitVec.and_assoc,origin_masks7,origin_masks31]

theorem origin_narrow_core (a : EntryInput) (host : Addr) (facts : OriginState) (s : Arm64.State)
    (holds : OriginCoreHolds a host facts s) (index : Nat) (d source : Reg) (top : Nat)
    (bits : top = 7 ∨ top = 31) :
    OriginCoreHolds a host (originTransfer index (.bitfield .x64 false d source 0 top) facts)
      (Arm64.exec (.bitfield .x64 false d source 0 top) s) := by
  let instruction := Instr.bitfield .x64 false d source 0 top
  have form : originHardwareForm instruction = true := by
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects,SShape.Split.Control.noWriteback,instruction]
  have current := origin_default_actual_core a host facts s instruction holds form
  apply origin_write_computed a host _ _ current d _
  intro bound
  rw [origin_narrow_value s d source bound top bits]
  have result := origin_mask_holds a host (s.readX source) (BitVec.ofNat 64 (2^(top+1)-1)) (originGP facts source)
    (origin_gp_holds a host facts s holds.1 source)
  rcases bits with rfl|rfl <;> exact result

#print axioms origin_narrow_core
end SDscan.Split.InlineIdent
