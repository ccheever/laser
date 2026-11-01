import Layout.Dscan.SlicePR.PoolTags

/-! [inferred] Convert the retained byte and tag monitors to the exact frozen guard.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — scalar reads use kept bytes; pool reads use a bounded translated offset.
-/
namespace Layout.Dscan.SlicePR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 100000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem kept_of_domain {c : Candidate} {e : Entry c} (p : Pairing e) (address : Addr)
    (domain : KeptDomain p.a address) : p.policy.keep address := by
  rw [p.keep]
  refine ⟨domain.1,?_⟩
  intro offset member ⟨byte,small,equal⟩
  exact domain.2 offset member byte small (by
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using equal)

theorem access_no_pools {c : Candidate} {e : Entry c} (p : Pairing e)
    (env : Layout.AddressUse.Env) (state : MState) (size : Size) (rt rn : Reg) (mode : Address)
    (ordinary : rt.toNat ≠ 30) (no : NoPools env)
    (notPool : state.machine.pc ≠ p.a.imageBase+9352)
    (monitor : ReadGuard p.a (.memory true size rt rn mode) state) :
    AccessAt p env (.memory true size rt rn mode) state := by
  have inside (byte : Nat) (small : byte < size.bytes) :
      p.policy.keep ((Arm64.address state.machine rn mode).1+BitVec.ofNat 64 byte) := by
    have domain := monitor size rt rn mode rfl ordinary byte small
    apply kept_of_domain p
    exact ⟨domain.2.resolve_left notPool,domain.1.2⟩
  have tagFalse : (tag env rn == .pool) = false :=
    Bool.eq_false_iff.mpr (by intro yes; exact noPools_tag env no rn (beq_iff_eq.mp yes))
  have target : rt ≠ 30 := by intro same; exact ordinary (congrArg BitVec.toNat same)
  cases mode <;> cases size <;> by_cases frame : rn = 6 <;>
    simp_all [AccessAt,site,indexedGuards,Arm64.address]

theorem access_pool {c : Candidate} {e : Entry c} (p : Pairing e)
    (env : Layout.AddressUse.Env) (state : MState) (only : OnlyPool1 env)
    (pointer : state.machine.x 1 = p.a.imageBase+24108)
    (small : (state.machine.readX 9).toNat < 309) : AccessAt p env poolInstruction state := by
  have tag1 := onlyPool1_read env only
  simp only [AccessAt,site,poolInstruction,tag1,beq_self_eq_true,↓reduceIte]
  change ∃ offset : Nat, state.machine.readX 1+
    (Arm64.extend .uxtx (state.machine.readX 9) <<< 0) =
      p.policy.oldPool+BitVec.ofNat 64 offset ∧ offset+1 ≤ p.policy.poolBytes
  refine ⟨(state.machine.readX 9).toNat,?_,?_⟩
  · rw [p.oldPool]
    simp [Arm64.State.readX,Arm64.extend,pointer]
  · rw [p.poolBytes]
    omega

end Layout.Dscan.SlicePR
