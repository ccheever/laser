import SClean.Split.Memory.ReplayPath

/-!
[inferred] Ordinary source reads lie in caller regions: a second safe source
copy executes the same prefix at a disjoint image, with equal data addresses.
This is an actual-prefix result, independent of every split-row proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the common-read provenance premise for the memory induction.
-/
namespace SClean.Split.Memory
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem ordinary_read_range (run : Run) (head : List Arm64.Instr) (instruction : Arm64.Instr)
    (tail : List Arm64.Instr) (split : run.instructions = head++instruction::tail)
    (size : Arm64.Size) (input base : Fin 31) (offset : Addr)
    (actual : instruction = .memory true size (Recipe.reg input) (Recipe.reg base) (.offset offset))
    (ordinary : sourceIndex (Replay.stateAt run head) ≠ 4996) :
    Replay.CallerRange run.a ((Replay.stateAt run head).machine.x base+offset) size.bytes := by
  obtain ⟨twin⟩ := source_twin run
  obtain ⟨targetTail,index,bound,instructionEq,copySplit,related⟩ := Replay.prefix_related run twin head instruction tail split
  have indexEq := Replay.prefix_index run head index bound related.sourcePC
  have notPool : index ≠ 4996 := by rw [←indexEq]; exact ordinary
  have canonical : Position.source index = .memory true size (Recipe.reg input) (Recipe.reg base) (.offset offset) :=
    instructionEq.symm.trans actual
  exact Replay.common_read_range run twin head tail targetTail index bound related size input base offset canonical notPool
    (Replay.memory_base_not_link index bound true size input base offset canonical)
    (by rw [←instructionEq]; exact split) (by rw [←instructionEq]; exact copySplit)

theorem fixed_frames (a : EntryInput) (region : Region)
    (member : region ∈ SPromote.ShiftedRegions.fixedRegions lexerS3 a) (role : region.role = .frames) :
    region = privateFrameRegion lexerS3 a := by
  simp only [SPromote.ShiftedRegions.fixedRegions,List.mem_cons,List.not_mem_nil,or_false] at member
  rcases member with rfl | rfl | rfl | rfl | rfl | rfl <;> first | rfl | cases role

theorem range_visible (a : EntryInput) (address : Addr) (bytes : Nat)
    (range : Replay.CallerRange a address bytes)
    (outside : ∀ byte, byte < bytes → ¬(privateFrameRegion lexerS3 a).Contains (address+BitVec.ofNat 64 byte)) :
    ∀ byte, byte < bytes → MachineMemory.Visible a (address+BitVec.ofNat 64 byte) := by
  obtain ⟨region,member,nowrap,lower,upper⟩ := range
  intro byte bound
  have inside := RegionMemory.region_range region address bytes nowrap lower upper byte bound
  refine ⟨region,member,?_,inside⟩
  intro role
  have equal := fixed_frames a region member role
  rw [equal] at inside
  exact outside byte bound inside

#print axioms ordinary_read_range
#print axioms range_visible
end SClean.Split.Memory
