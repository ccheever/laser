import Layout.Dscan.SlicePF.Static

/-! [inferred] Convert checked direct operands and admitted byte intervals to AccessAt.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — saved-link reloads additionally need actual initialized-byte safety.
-/
namespace Layout.Dscan.SlicePF
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem direct_access {c : Candidate} {e : Entry c} (p : Pairing e)
    (env : AddressUse.Env) (s : MState) (i : Instr)
    (placed : FramePlacement p.policy frameSpec p.a.frames)
    (frame : s.machine.x 6 = p.a.frames) (ordinary : tag env (6#5) = .data)
    (direct : directFrame i = true) (form : directCheck i = true)
    (safe : ∀ event ∈ Lower.accesses i s.machine, AccessAllowed s event) :
    AccessAt p env i s := by
  have base : s.machine.readX 6 = p.a.frames := frame
  have baseSP : s.machine.readX 6 true = p.a.frames := frame
  unfold directFrame at direct
  split at direct
  case h_1 load size rt off =>
    have sizeX : size = .x := by
      have bounds := Bool.and_eq_true_iff.mp form
      exact of_decide_eq_true bounds.1
    subst size
    have offsetEq : BitVec.ofNat 64 off.toNat = off := by simp
    by_cases link : rt = (30#5)
    · subst rt
      have slot : off.toNat ∈ frameSpec.slots := by
        simpa +decide [directCheck,frameSpec] using form
      have member := placed.slot_member p.policy frameSpec p.a.frames off.toNat slot
      rw [offsetEq,←base] at member
      cases load with
      | false => exact member
      | true =>
        refine ⟨member,?_⟩
        apply ready_of_allowed
        apply safe
        simp [Lower.accesses,Arm64.address,Arm64.State.readX,Size.bytes]
    · have accessible : frameSpec.access off.toNat 8 = true := by
        simpa +decide [directCheck,link] using form
      cases load with
      | false =>
        have outside := placed.store_guard p.policy frameSpec p.a.frames frameSpec_checked
          off.toNat 8 accessible
        rw [offsetEq,←baseSP] at outside
        simpa +decide [AccessAt,site,link,Size.bytes] using outside
      | true =>
        have inside := placed.load_guard p.policy frameSpec p.a.frames off.toNat 8 accessible
        rw [offsetEq,←baseSP] at inside
        simpa +decide [AccessAt,site,link,ordinary,Size.bytes] using inside
  case h_2 => contradiction

#print axioms direct_access
end Layout.Dscan.SlicePF
