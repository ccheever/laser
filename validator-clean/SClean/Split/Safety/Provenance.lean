import SClean.Split.Projection
import SClean.PrivateLoadSafety
import SClean.StoreSafety
import SClean.SafetyShape

/-!
[inferred] Permission transport must retain a caller-region witness. Equality
of numerical addresses alone does not exclude the larger reference image.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep named-region permission separate from scalar value equality.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def FixedRange (a : EntryInput) (event : Lower.Access) : Prop :=
  ∃ region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a,
    region.NoWrap ∧ region.base.toNat ≤ event.addr.toNat ∧
      event.addr.toNat+event.bytes ≤ region.base.toNat+region.bytes

theorem fixed_read (a : EntryInput) (source target : FragmentV1Machine.State)
    (event : Lower.Access) (load : event.load = true)
    (regions : target.entry.regions = entryRegions lexerS3 a)
    (range : FixedRange a event)
    (sourceSafe : FragmentV1Machine.AccessAllowed source event)
    (initialized : ∀ byte, byte < event.bytes →
      source.initialized (event.addr+BitVec.ofNat 64 byte) =
        target.initialized (event.addr+BitVec.ofNat 64 byte)) :
    FragmentV1Machine.AccessAllowed target event := by
  obtain ⟨nowrap,_,_,_,_,_,permission⟩ := sourceSafe
  obtain ⟨region,member,regionNoWrap,lower,upper⟩ := range
  refine ⟨nowrap,region,?_,regionNoWrap,lower,upper,?_⟩
  · rw [regions]
    exact ReferenceContract.fixed_member a region member
  · rw [load] at permission ⊢
    intro byte bound
    rw [←initialized byte bound]
    exact permission byte bound

theorem fixed_bytes (a : EntryInput) (event : Lower.Access)
    (range : FixedRange a event) (byte : Nat) (bound : byte < event.bytes) :
    MachineMemory.Ordinary a (event.addr+BitVec.ofNat 64 byte) := by
  obtain ⟨region,member,nowrap,lower,upper⟩ := range
  refine ⟨region,member,?_⟩
  change region.base.toNat ≤ (event.addr+BitVec.ofNat 64 byte).toNat ∧
    (event.addr+BitVec.ofNat 64 byte).toNat < region.base.toNat+region.bytes
  have endBound : event.addr.toNat+byte < 2^64 := by
    change region.base.toNat+region.bytes ≤ 2^64 at nowrap
    omega
  rw [Lower.add_toNat event.addr byte endBound]
  omega

theorem fixed_read_of_ghosts (a : EntryInput) (source target : FragmentV1Machine.State)
    (event : Lower.Access) (load : event.load = true)
    (regions : target.entry.regions = entryRegions lexerS3 a)
    (range : FixedRange a event)
    (sourceSafe : FragmentV1Machine.AccessAllowed source event)
    (ghosts : ∀ address, MachineMemory.Ordinary a address →
      source.initialized address = target.initialized address) :
    FragmentV1Machine.AccessAllowed target event :=
  fixed_read a source target event load regions range sourceSafe
    (fun byte bound => ghosts _ (fixed_bytes a event range byte bound))

theorem ghosts_step (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (left right : Arm64.Instr)
    (ghosts : ∀ address, domain address → source.initialized address = target.initialized address)
    (stores : Arm64.Conformance.stores left source.machine =
      Arm64.Conformance.stores right target.machine) :
    ∀ address, domain address →
      (Word.exec left source).initialized address = (Word.exec right target).initialized address :=
  SafetyShape.initialized domain source target left right ghosts stores

theorem ghosts_deleted (domain : Addr → Prop) (source target : FragmentV1Machine.State)
    (instruction : Arm64.Instr)
    (ghosts : ∀ address, domain address → source.initialized address = target.initialized address)
    (stores : Arm64.Conformance.stores instruction source.machine = []) :
    ∀ address, domain address →
      (Word.exec instruction source).initialized address = target.initialized address := by
  intro address member
  change (source.initialized address || written instruction source.machine address) = target.initialized address
  simp only [written,stores,List.any_nil,Bool.or_false,ghosts address member]

theorem initial_ghosts (run : Run) :
    ∀ address, MachineMemory.Ordinary run.a address →
      (ReferenceEntry.state run.a run.base run.target).initialized address = run.target.initialized address := by
  intro address member
  exact (MachineMemory.ordinary_entry run.a run.base run.memory run.target
    run.contract run.machine run.entry run.space address member).2

theorem fixed_range_of_not_image (run : Run) (source : FragmentV1Machine.State)
    (event : Lower.Access)
    (regions : source.entry.regions = entryRegions lexerS3 (ReferenceEntry.input run.a run.base))
    (positive : 0 < event.bytes)
    (outside : ¬((BitVec.ofNat 64 run.base).toNat ≤ event.addr.toNat ∧
      event.addr.toNat < (BitVec.ofNat 64 run.base).toNat+36252))
    (allowed : FragmentV1Machine.AccessAllowed source event) : FixedRange run.a event := by
  obtain ⟨_,region,member,nowrap,lower,upper,_⟩ := allowed
  rw [regions,ReferenceContract.split] at member
  rcases List.mem_append.mp member with fixed | special
  · exact ⟨region,fixed,nowrap,lower,upper⟩
  · simp only [List.mem_cons,List.not_mem_nil,or_false] at special
    rcases special with rfl | rfl
    · exact False.elim (outside ⟨lower,by
        change event.addr.toNat+event.bytes ≤ (BitVec.ofNat 64 run.base).toNat+36252 at upper
        omega⟩)
    · have poolBase := ReferenceContract.pool_base run.space
      have baseValue := ReferenceEntry.base_value run.space
      change (ReferenceContract.pool run.base).base.toNat ≤ event.addr.toNat at lower
      change event.addr.toNat+event.bytes ≤ (ReferenceContract.pool run.base).base.toNat+309 at upper
      rw [poolBase] at lower upper
      exact False.elim (outside (by rw [baseValue]; constructor <;> omega))

end SClean.Split.Safety
