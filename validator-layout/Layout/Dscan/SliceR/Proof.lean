import Layout.Dscan.SliceR.Control
import Layout.Dscan.SliceR.Form
import Layout.Dscan.SliceR.StepFacts

/-! [observed] Slice R replays every address step admitted by the frozen
statement. The exact old image has one ADR and no literals or ADRP.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — use the proved words, checked relocation and frozen shared relation.
-/
namespace Layout.Dscan.SliceR
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem proof : StepSlice .address := by
  intro adapters c checked e p run typing _policy k s t s' i before rel decoded stepped kind
  obtain ⟨b,_member,j,inside,oldPC,newPC,oldDecoded,facts⟩ :=
    adapters c checked p.a.imageBase e.a.imageBase s.machine t.machine.pc i
      (rel.pc before) rel.oldPlaced decoded
  have sizes := checked_sizes checked
  have oldBound : b.oldStart+j < 4423 := by have := facts.oldBound; omega
  obtain ⟨index,rfl⟩ := address_form (b.oldStart+j) oldBound i oldDecoded kind
  have actualOldPC : s.machine.pc = p.a.imageBase+BitVec.ofNat 64 (4*2337) := by
    simpa only [index] using oldPC
  have nextBefore := adr_before run typing k s t before rel decoded actualOldPC
  have oldStep : s' = adrNext s 14760 := by
    have step := (Word.step_eq s (.adr false 1 14760) decoded)
    rw [word_adr] at step
    exact Option.some.inj (stepped.symm.trans step)
  subst s'
  have instruction := address_instruction facts j inside 1 14760 oldDecoded
  obtain ⟨off',newDecoded,targets⟩ := instruction_adr c.map oldWords c.words
    (b.oldStart+j) (b.newStart+j) 1 14760 oldDecoded instruction
  have fetched := fetch_checked c.words e.a.imageBase t.machine rel.newPlaced
    (b.newStart+j) (.adr false 1 off') newPC newDecoded
  have guard := shifted_pool p checked s.machine t.machine (b.oldStart+j) (b.newStart+j)
    14760 off' targets oldPC newPC
  have targetInput : t.entry.input = e.a := by
    rw [rel.newEntry,e.artifact.canonical]
    rfl
  have newBound := address_bound facts j inside 1 14760 oldDecoded
  have inCode : CodePC c.artifact.words c.artifact.codeBitmap t.entry.input.imageBase t.machine.pc := by
    rw [targetInput,newPC]
    exact code_pc checked e _ newBound
  have continuation := address_continuation facts j inside 1 14760 oldDecoded
  rcases continuation with direct | ⟨edit,last,dst,mapped,jump⟩
  · have pc : CodeRel c.map p.a.imageBase e.a.imageBase (s.machine.pc+4) (t.machine.pc+4) := by
      refine ⟨4*(b.oldStart+j+1),4*(b.newStart+j+1),by omega,direct,?_,?_⟩
      · rw [oldPC,next_address]
      · rw [newPC,next_address]
    have next := related_adr run typing k s t before nextBefore rel decoded off' (t.machine.pc+4) guard pc
    refine ⟨[.adr false 1 off'],by simp,?_,?_⟩
    · refine ⟨⟨fetched,trivial⟩,?_,⟨inCode,trivial⟩,?_⟩
      · simp [Word.Safe,Lower.accesses]
      · intro instruction member
        have same := List.mem_singleton.mp member
        subst instruction
        exact adr_reserved off'
    · simpa only [Word.execute,word_adr,adrNext] using next
  · obtain ⟨offB,branchDecoded,branchTarget⟩ := jumpTo_decoded c.words (b.newStart+j+1) dst jump
    let middle := adrNext t off'
    have middlePC : middle.machine.pc = e.a.imageBase+BitVec.ofNat 64 (4*(b.newStart+j+1)) := by
      change t.machine.pc+4 = _
      rw [newPC,next_address]
    have middlePlaced : Placed c.words.toList e.a.imageBase middle.machine.mem := by
      simpa only [middle,adr_mem,Candidate.artifact,Layout.artifact] using rel.newPlaced
    have branchFetch := fetch_checked c.words e.a.imageBase middle.machine middlePlaced
      (b.newStart+j+1) (.branch false offB) middlePC branchDecoded
    have branchBound : b.newStart+j+1 < c.map.newCodeWords := by
      have bound := facts.newBound
      simp only [Block.newWords,edit] at bound
      omega
    have branchInCode : CodePC c.artifact.words c.artifact.codeBitmap
        middle.entry.input.imageBase middle.machine.pc := by
      change CodePC _ _ t.entry.input.imageBase middle.machine.pc
      rw [targetInput,middlePC]
      exact code_pc checked e _ branchBound
    have finalPC : middle.machine.pc+offB = e.a.imageBase+BitVec.ofNat 64 dst := by
      rw [middlePC,target_at_base,branchTarget]
    have pc : CodeRel c.map p.a.imageBase e.a.imageBase (s.machine.pc+4)
        (e.a.imageBase+BitVec.ofNat 64 dst) := by
      refine ⟨4*(b.oldStart+j+1),dst,by omega,mapped,?_,rfl⟩
      rw [oldPC,next_address]
    have next := related_adr run typing k s t before nextBefore rel decoded off'
      (e.a.imageBase+BitVec.ofNat 64 dst) guard pc
    refine ⟨[.adr false 1 off',.branch false offB],by simp,?_,?_⟩
    · refine ⟨⟨fetched,?_,trivial⟩,?_,⟨inCode,?_,trivial⟩,?_⟩
      · simpa only [word_adr] using branchFetch
      · simp [Word.Safe,Lower.accesses]
      · simpa only [word_adr] using branchInCode
      · intro instruction member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl
        · exact adr_reserved off'
        · exact jump_reserved offB
    · change Related run typing (k+1) (adrNext s 14760)
        (Word.exec (.branch false offB) (Word.exec (.adr false 1 off') t))
      rw [word_adr,word_jump]
      change Related run typing (k+1) (adrNext s 14760)
        {middle with machine := {middle.machine with pc := middle.machine.pc+offB}}
      rw [finalPC]
      exact next

#print axioms proof
end Layout.Dscan.SliceR
