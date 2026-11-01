import Layout.Dscan.SliceD.Memory
import Layout.Dscan.SliceD.Frames
import Layout.Dscan.SliceD.Next
import Layout.Dscan.SliceD.Reserved

/-! [inferred] Slice D replays a data word and, when B requires it, its
inserted fallthrough jump. The same concrete list carries every safety fact.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — prove exactly the frozen data slice against the shared relation.
-/
namespace Layout.Dscan.SliceD
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 4096
set_option maxHeartbeats 2000000

theorem proof : StepSlice .data := by
  intro adapters c checked e p run typing policy k s t s' i before rel decoded stepped kind
  have executed : s' = Word.exec i s := Option.some.inj (stepped.symm.trans (Word.step_eq s i decoded))
  subst s'
  have typed := typing.step k before s i rel.reached decoded
  have access := policy k before s i rel.reached decoded
  have oldSafe := run.dataSafe.2 k before s rel.reached i decoded
  obtain ⟨b,member,j,inside,oldPC,newPC,oldDecoded,facts⟩ :=
    adapters c checked p.a.imageBase e.a.imageBase s.machine t.machine.pc i
      (rel.pc before) rel.oldPlaced decoded
  obtain ⟨newDecoded,newBound,next⟩ := data_block c b facts j inside i kind oldDecoded
  have newFetch := fetch_checked c.words e.a.imageBase t.machine rel.newPlaced
    (b.newStart+j) i newPC newDecoded
  have currentCode : CodePC c.artifact.words c.artifact.codeBitmap t.entry.input.imageBase t.machine.pc := by
    have input : t.entry.input = e.a := by rw [rel.newEntry,e.artifact.canonical]; rfl
    rw [input,newPC]
    exact new_codePC checked e (b.newStart+j) newBound
  have oldBound : b.oldStart+j < c.map.oldCodeWords := by have := facts.oldBound; omega
  have oldCode : c.map.oldCodeWords = 4423 := by
    simp only [check,Bool.and_eq_true,beq_iff_eq] at checked
    exact checked.1.1.1
  have reserved := old_reserved (b.oldStart+j) (by omega) i oldDecoded
  have reached := data_reached rel i decoded
  obtain ⟨nextBefore,nextBound⟩ := data_next_bounds checked rel before i kind decoded
    (b.oldStart+j) oldBound oldPC
  have oldNext : (Word.exec i s).machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*(b.oldStart+j+1)) := by
    change (Arm64.exec i s.machine).pc = _
    rw [data_pc i kind s.machine,oldPC,next_address]
  have newNext : (Word.exec i t).machine.pc = e.a.imageBase+BitVec.ofNat 64 (4*(b.newStart+j+1)) := by
    change (Arm64.exec i t.machine).pc = _
    rw [data_pc i kind t.machine,newPC,next_address]
  obtain ⟨newSafe,stores⟩ := data_safe_stores checked rel i kind typed.1 access oldSafe
  have state := data_state p (typing.env k) i s t kind typed.1 access rel.state
  rw [←typed.2] at state
  obtain ⟨ghosts,poolGhosts⟩ := data_ghosts checked rel i stores oldSafe newSafe
  have oldPlaced := placed_exec oldImage.toArtifact p.a p.memory p.initial s p.contract p.artifact
    rel.oldEntry rel.oldPlaced i oldSafe
  have newPlaced := placed_exec c.artifact e.a e.memory e.initial t e.contract e.artifact
    rel.newEntry rel.newPlaced i newSafe
  rcases next with mapped | ⟨last,edit,dst,mapped,jump⟩
  · refine ⟨[i],by simp,?_,?_⟩
    · exact ⟨⟨newFetch,trivial⟩,⟨newSafe,trivial⟩,⟨currentCode,trivial⟩,
        by intro instruction member
           have equal := List.mem_singleton.mp member
           subst instruction
           exact reserved⟩
    · exact {
        bound := by omega
        reached := reached
        oldEntry := rel.oldEntry
        newEntry := rel.newEntry
        state := state
        ghosts := ghosts
        poolGhosts := poolGhosts
        oldPlaced := oldPlaced
        newPlaced := newPlaced
        pc := fun _ => ⟨_,_,by omega,mapped,oldNext,newNext⟩
        returned := fun equal => False.elim (by omega) }
  · obtain ⟨off,jumpDecoded,jumpTarget⟩ := jumpTo_decoded c.words (b.newStart+j+1) dst jump
    have jumpFetch := fetch_checked c.words e.a.imageBase (Word.exec i t).machine newPlaced
      (b.newStart+j+1) (.branch false off) newNext jumpDecoded
    have jumpBound : b.newStart+j+1 < c.map.newCodeWords := by
      have bound := facts.newBound
      simp only [Block.newWords,edit] at bound
      omega
    have jumpCode : CodePC c.artifact.words c.artifact.codeBitmap
        (Word.exec i t).entry.input.imageBase (Word.exec i t).machine.pc := by
      have input : (Word.exec i t).entry.input = e.a := by rw [Word.exec_entry,rel.newEntry,e.artifact.canonical]; rfl
      rw [input,newNext]
      exact new_codePC checked e (b.newStart+j+1) jumpBound
    have finalPC : (Word.exec (.branch false off) (Word.exec i t)).machine.pc =
        e.a.imageBase+BitVec.ofNat 64 dst := by
      rw [branch_exec]
      change (Word.exec i t).machine.pc+off = _
      rw [newNext,AddressUse.target_at_base,jumpTarget]
    refine ⟨[i,.branch false off],by simp,?_,?_⟩
    · refine ⟨⟨newFetch,jumpFetch,trivial⟩,⟨newSafe,?_,trivial⟩,
        ⟨currentCode,jumpCode,trivial⟩,?_⟩
      · simp [Lower.accesses]
      · intro instruction member
        rcases List.mem_cons.mp member with rfl | later
        · exact reserved
        · have equal := List.mem_singleton.mp later
          subst instruction
          exact branch_reserved off
    · refine {
        bound := by omega
        reached := reached
        oldEntry := rel.oldEntry
        newEntry := by simpa only [Word.execute,branch_exec,Word.exec_entry] using rel.newEntry
        state := ?_
        ghosts := ?_
        poolGhosts := ?_
        oldPlaced := oldPlaced
        newPlaced := by simpa only [Word.execute,branch_exec] using newPlaced
        pc := fun _ => ⟨_,_,by omega,mapped,oldNext,finalPC⟩
        returned := fun equal => False.elim (by omega) }
      · simp only [Word.execute,branch_exec]
        exact ⟨state.regs,state.sp,state.flags,state.vectors,state.mem⟩
      · simpa only [Word.execute,branch_exec] using ghosts
      · simpa only [Word.execute,branch_exec] using poolGhosts

#print axioms proof
end Layout.Dscan.SliceD
