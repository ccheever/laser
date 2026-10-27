import Layout.LiveSlots
import Layout.FrameGuards
import Validator.Lower.FragmentV1.Safety
import Validator.Lower.FragmentV1.Simulation.Frames.PrivateStore

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] test whether existing source-region facts can discharge address-use obligations without a general alias analysis.
namespace Layout.AddressUse
open Validator Arm64
open Showcase.FragmentV1

theorem private_entry_uninitialized (p : Program) (a : EntryInput) (m : Mem)
    (contract : InputContract p a m) (addr : Addr)
    (inside : (privateFrameRegion p a).Contains addr) : entryInitialized p a addr = false := by
  cases hit : entryInitialized p a addr with
  | false => rfl
  | true =>
    obtain ⟨region, member, hitRegion⟩ := List.any_eq_true.mp hit
    simp only [Bool.and_eq_true, decide_eq_true_eq] at hitRegion
    have readOnly : region.writable = false := by
      cases hw : region.writable <;> simp_all
    have distinct : privateFrameRegion p a ≠ region := by
      intro same
      have eq := congrArg Region.writable same
      simp [privateFrameRegion, readOnly] at eq
    have compatible := contract.2.2.2.2.2.2.2.1 _ (privateFrameRegion_mem p a) region member distinct
    have separate := Lower.FragmentV1.Word.disjoint_writable_readonly _ _ compatible rfl readOnly
    dsimp only [Region.Disjoint] at separate
    dsimp only [Region.Contains] at inside
    omega

theorem saved_slots_uninitialized (policy : MemoryPolicy) (f : FrameSpec)
    (p : Program) (a : EntryInput) (m : Mem) (contract : InputContract p a m)
    (placed : FramePlacement policy f a.frames) (valid : f.check = true)
    (extent : f.bytes ≤ p.entry.frameBytes) :
    ∀ slot ∈ policy.slots, entryInitialized p a slot = false := by
  intro slot member
  rw [placed.slots] at member
  obtain ⟨off, offMember, rfl⟩ := List.mem_map.mp member
  have bounds : off+8 ≤ f.bytes := by
    simp only [FrameSpec.check, Bool.and_eq_true] at valid
    exact of_decide_eq_true (List.all_eq_true.mp valid.1 off offMember)
  apply private_entry_uninitialized p a m contract
  change a.frames.toNat ≤ (a.frames+BitVec.ofNat 64 off).toNat ∧
    (a.frames+BitVec.ofNat 64 off).toNat < a.frames.toNat+p.entry.frameBytes
  rw [coordinate_toNat a.frames off (by have := placed.noWrap; omega)]
  constructor <;> omega

/-- This closes initial saved-slot liveness under the actual entry ghost.
Public-byte pairing and translated pool bytes remain entry-transport premises. -/
theorem live_entry (policy : MemoryPolicy) (resume : Addr → Addr → Prop) (f : FrameSpec)
    (p : Program) (a : EntryInput) (m old new : Mem) (contract : InputContract p a m)
    (placed : FramePlacement policy f a.frames) (valid : f.check = true)
    (extent : f.bytes ≤ p.entry.frameBytes)
    (publicBytes : MemoryRelation.AgreeOn policy.keep old new)
    (poolBytes : ∀ k, k < policy.poolBytes →
      old (policy.oldPool+BitVec.ofNat 64 k) = new (policy.newPool+BitVec.ofNat 64 k)) :
    policy.LiveRel resume (entryInitialized p a) old new :=
  policy.live_initial resume _ _ _ publicBytes
    (saved_slots_uninitialized policy f p a m contract placed valid extent) poolBytes

/-- Existing source access evidence excludes every private link byte, even
when the machine base came from a descriptor load. The new finite checker
does not yet reconstruct this evidence at the 158 remaining V2 sites. -/
theorem source_access_avoids_slot (p : Program) (a : EntryInput) (m : Mem)
    (contract : InputContract p a m) (frameWrap : a.frames.toNat+p.entry.frameBytes ≤ 2^64)
    (state : Showcase.FragmentV1.State) (event : Showcase.FragmentV1.Access)
    (allowed : Showcase.FragmentV1.AccessAllowed p a state event) (nonprivate : event.role ≠ .frames)
    (offset : Nat) (bound : offset+8 ≤ p.entry.frameBytes) :
    ∀ k, k < 8 → ¬ Window event.addr event.bytes (a.frames+BitVec.ofNat 64 offset+BitVec.ofNat 64 k) := by
  obtain ⟨region, member, name, role, wrap, lower, upper, permission⟩ := allowed
  have regionRole : region.role ≠ .frames := by rw [role]; exact nonprivate
  intro k hk ⟨j, hj, eq⟩
  have inside : region.Contains (event.addr+BitVec.ofNat 64 j) := by
    change region.base.toNat ≤ (event.addr+BitVec.ofNat 64 j).toNat ∧
      (event.addr+BitVec.ofNat 64 j).toNat < region.base.toNat+region.bytes
    rw [coordinate_toNat event.addr j (by dsimp [Region.NoWrap] at wrap; omega)]
    constructor <;> omega
  exact Lower.FragmentV1.Simulation.Frames.public_private_ne p a m contract frameWrap
    offset bound region member regionRole _ inside k hk eq.symm

end Layout.AddressUse
