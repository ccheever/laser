import SClean.Split.Memory.Cleanup.Local
import SClean.PoolRead
import SClean.BorrowedReadRows
import SClean.Split.Vacuity

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Read equality has three distinct sources: actual common bytes,
interpreted borrowed words, and bounded relocated pool bytes. Permission alone
cannot select one of them. The finite example below checks that limitation.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — justify fresh load values with actual memory reads.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem read_common (a : EntryInput) (source target : FragmentV1Machine.State)
    (memory : MachineMemory.EqualOn (MachineMemory.Visible a) source target)
    (size : Arm64.Size) (rn : Fin 31) (offset : Addr)
    (address : source.machine.x rn = target.machine.x rn)
    (visible : ∀ byte, byte < size.bytes →
      MachineMemory.Visible a (source.machine.x rn+offset+BitVec.ofNat 64 byte)) :
    LoadInterpretation.value source.machine size rn offset = LoadInterpretation.value target.machine size rn offset := by
  unfold LoadInterpretation.value
  rw [←address]
  congr 1
  apply Lower.readLE_congr
  intro byte bound
  exact (memory _ (visible byte bound)).1

theorem read_pool (frame leftPool rightPool : Addr) (values : Symbolic.Pair)
    (environment : Environment) (source target : Arm64.State)
    (sourceLive targetLive : List Nat)
    (related : JointRows.Related sourceLive targetLive values environment frame source target)
    (bases : PoolValues.Bases environment leftPool rightPool)
    (rn : Fin 31) (sourceMember : rn.val ∈ sourceLive) (targetMember : rn.val ∈ targetLive)
    (shape : Symbolic.poolAddress (values.source rn.val) (values.target rn.val) = true)
    (inside : leftPool.toNat ≤ (source.x rn).toNat ∧ (source.x rn).toNat < leftPool.toNat+309)
    (bytes : ∀ i, i < 309 → source.mem (leftPool+BitVec.ofNat 64 i) = target.mem (rightPool+BitVec.ofNat 64 i)) :
    LoadInterpretation.value source .b rn 0 = LoadInterpretation.value target .b rn 0 := by
  have allowed : valid rn.val = true := by simp [valid,SPromote.WordView.valid,rn.isLt]
  have left := related.1 rn.val (Or.inl sourceMember) allowed
  have right := related.2 rn.val (Or.inl targetMember) allowed
  have leftValue : (values.source rn.val).eval environment = source.x rn := by
    simpa [Interpretation.view,SPromote.WordView.view,rn.isLt,
      show rn.val ≠ 33 by have := rn.isLt; omega] using left
  have rightValue : (values.target rn.val).eval environment = target.x rn := by
    simpa [Interpretation.view,SPromote.WordView.view,rn.isLt,
      show rn.val ≠ 33 by have := rn.isLt; omega] using right
  have equal := PoolRead.byte environment leftPool rightPool _ _ source.mem target.mem bases shape
    (by rw [leftValue]; exact inside) bytes
  rw [leftValue,rightValue] at equal
  simp only [LoadInterpretation.value,Arm64.Size.bytes]
  have single (memory : Mem) (address : Addr) : memory.readLE address 1 = memory address := by
    have one := Showcase.readLE_byte memory address 1 0 (by decide)
    change (memory.readLE address 1).extractLsb' 0 (8*1) = memory (address+0#64) at one
    simpa only [BitVec.extractLsb'_eq_self,BitVec.add_zero] using one
  rw [single,single]
  have zeroLeft : source.x rn+(0 : Addr) = source.x rn := by bv_omega
  have zeroRight : target.x rn+(0 : Addr) = target.x rn := by bv_omega
  rw [zeroLeft,zeroRight]
  exact congrArg (BitVec.setWidth 64) equal

/-- [observed] Equal numerical addresses do not imply equal actual reads at
the fresh source pool. This concerns a local premise, not a returning Run. -/
theorem equal_address_is_insufficient :
    let target := Split.Vacuity.target
    let source := ReferenceEntry.state Split.Vacuity.input 2097152 target
    source.machine.x 6 = target.machine.x 6 ∧
      source.machine.mem (sourcePool 2097152) ≠ target.machine.mem (sourcePool 2097152) := by
  decide +kernel

#print axioms read_common
#print axioms read_pool
#print axioms equal_address_is_insufficient
end SClean.Split.Memory.Cleanup
