import Layout.LiveRules
import Layout.PCRelation
import Layout.Progress

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] connect a certified deleted jump to actual ghost execution, type flow, relocated PC and strict rank progress.
namespace Layout.AddressUse
open Validator Arm64
open Showcase.FragmentV1.FragmentV1Machine (Placed)

theorem checked_deleted_step (old new : Array (BitVec 32)) (c : Certificate)
    (layout : Layout.check old new c = true) (uses : UseCertificate)
    (accepted : checkUsesFast old new c uses = true)
    (progress : Progress.Certificate) (progressAccepted : Progress.check old c progress = true)
    (index : Nat) (inside : index < c.blocks.size) (b : Block) (atBlock : c.blocks[index]? = some b)
    (edit : b.edit = .deleteJump) (row : Row)
    (atRow : uses.row? (b.oldStart+b.words-1) = some row)
    (s t : Paths.MState) (oldBase newBase : Addr)
    (placed : Placed old.toList oldBase s.machine.mem)
    (oldPC : s.machine.pc = oldBase+BitVec.ofNat 64 (4*(b.oldStart+b.words-1)))
    (newPC : t.machine.pc = newBase+BitVec.ofNat 64 (4*(b.newStart+b.words-1)))
    (policy : MemoryPolicy) (resume : Addr → Addr → Prop)
    (related : Related resume policy.oldPool policy.newPool
      (policy.LiveRel resume s.initialized) row.env s.machine t.machine) :
    ∃ off j nextBlock rank nextRank nextRow,
      progress.next[index]? = some j ∧ c.blocks[j]? = some nextBlock ∧
      progress.rank[index]? = some rank ∧ progress.rank[j]? = some nextRank ∧ nextRank < rank ∧
      uses.row? nextBlock.oldStart = some nextRow ∧
      Showcase.FragmentV1.FragmentV1Machine.run 1 s =
        some {s with machine := {s.machine with pc := s.machine.pc+off}} ∧
      Showcase.FragmentV1.FragmentV1Machine.run 0 t = some t ∧
      s.machine.pc+off = oldBase+BitVec.ofNat 64 (4*nextBlock.oldStart) ∧
      PCRel c oldBase newBase (s.machine.pc+off) t.machine.pc ∧
      Related resume policy.oldPool policy.newPool
        (policy.LiveRel resume s.initialized) nextRow.env
        {s.machine with pc := s.machine.pc+off} t.machine := by
  have member : b ∈ c.blocks.toList := Array.mem_toList_iff.mpr (Array.mem_iff_getElem?.mpr ⟨index,atBlock⟩)
  obtain ⟨positive,oldBound,_⟩ := checked_block_bounds old new c layout b member
  obtain ⟨off,j,nextBlock,rank,nextRank,decoded,next,atNext,atRank,atNextRank,target,decreases⟩ :=
    Progress.check_rank old c progress progressAccepted index inside b atBlock edit
  have fetched := fetch_checked old oldBase s.machine placed _ _ oldPC decoded
  have ran := Paths.deleted_jump s off fetched
  have blockChecked : Layout.block c old new b = true := by
    simp only [Layout.check, Bool.and_eq_true] at layout
    exact Array.all_eq_true_iff_forall_mem.mp layout.2 b (by simpa using member)
  have pcRelated := deleted_pc_checked c old new b off edit decoded blockChecked oldBase newBase
    s.machine t.machine oldPC newPC
  have acceptedParts := accepted
  simp only [checkUsesFast, Bool.and_eq_true] at acceptedParts
  have checkedBlock := Array.all_eq_true_iff_forall_mem.mp acceptedParts.1.1.2 b (by simpa using member)
  have checkedRow := List.all_eq_true.mp checkedBlock (b.words-1) (List.mem_range.mpr (by omega))
  have wordEq : b.oldStart+(b.words-1) = b.oldStart+b.words-1 := by omega
  have last : b.words-1+1 = b.words := by omega
  simp only [checkBlockRow, wordEq, atRow, decoded, edit, decide_true, last, beq_self_eq_true,
    Bool.and_true, ite_true, Bool.and_eq_true, beq_iff_eq] at checkedRow
  have jump : row.rule = .jump := checkedRow.2.1
  have edge : 4*nextBlock.oldStart ∈ successors (continuations old c.oldCodeWords)
      (4*(b.oldStart+b.words-1)) (.branch false off) := by simp [successors,target]
  have edges := List.all_eq_true.mp acceptedParts.1.2 (b.oldStart+b.words-1)
    (List.mem_range.mpr (by omega))
  obtain ⟨nextRow,atNextRow,flow⟩ := checkEdges_flow old c uses _ _ row _ _ atRow decoded edge edges
  have nextEnv : uses.row? nextBlock.oldStart = some nextRow := by simpa using atNextRow
  rw [jump] at flow
  have nextRelated := flows_sound _ _ flow resume policy.oldPool policy.newPool
    (policy.LiveRel resume s.initialized) _ _ (related.pc (s.machine.pc+off) t.machine.pc)
  refine ⟨off,j,nextBlock,rank,nextRank,nextRow,next,atNext,atRank,atNextRank,decreases,nextEnv,
    ran,rfl,?_,pcRelated,nextRelated⟩
  rw [oldPC,target_at_base,target]

end Layout.AddressUse
