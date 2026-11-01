import Layout.Dscan.SliceC.Complement

/-! [inferred] Slice C replays checked flow terminators, including zero-step
deletion and the complete two-instruction inserted fallthrough path.
-- @ref LLP 0002.003.001#714-the-direct-scan-image-proved — prove the frozen flow slice against the shared dscan relation.
-/
namespace Layout.Dscan.SliceC
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open Layout.AddressUse
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem proof : StepSlice .flow := by
  intro adapters c checked e p run typing _policy k s t s' i before related decoded stepped flow
  obtain ⟨b,_member,offset,inside,oldPC,newPC,word,facts⟩ :=
    adapters c checked p.a.imageBase e.a.imageBase s.machine t.machine.pc i
      (related.pc before) related.oldPlaced decoded
  have last := flow_last facts offset inside i word flow
  have oldIndex : b.oldStart+offset = b.oldStart+b.words-1 := by omega
  have newIndex : b.newStart+offset = b.newStart+b.words-1 := by omega
  rw [oldIndex] at oldPC word
  rw [newIndex] at newPC
  let o := b.oldStart+b.words-1
  let n := b.newStart+b.words-1
  have oldNext : o+1 = b.oldStart+b.words := by dsimp [o]; have := facts.positive; omega
  have newNext : n+1 = b.newStart+b.words := by dsimp [n]; have := facts.positive; omega
  have typed := (typing.step k before s i related.reached decoded).1
  cases edit : b.edit with
  | deleteJump =>
    obtain ⟨off,oldJump,leader,mapped⟩ := facts.deleted edit
    have same : i = .branch false off := Option.some.inj (word.symm.trans oldJump)
    subst i
    have pc : CodeRel c.map p.a.imageBase e.a.imageBase
        (Arm64.exec (.branch false off) s.machine).pc t.machine.pc := by
      exact edge checked _ _ _ _ _ _ leader mapped
        (by change s.machine.pc+off = _; rw [oldPC,target_at_base]) newPC
    exact advance_path checked run typing k s t s' _ before related decoded stepped flow
      [] (by simp) (nil_segment c t) t.machine.pc rfl pc
  | complement =>
    obtain ⟨j,newWord,newFlow,pc⟩ := complement_execution checked p.a.imageBase e.a.imageBase
      o n i word (facts.complemented edit) (typing.env k) typed s.machine t.machine
      related.state oldPC newPC
    have retained : n < c.map.newCodeWords := by
      have bound := facts.newBound
      simp only [Block.newWords,edit] at bound
      dsimp [n]
      have := facts.positive
      omega
    have path := single_segment j newFlow t
      (fetch_checked c.words e.a.imageBase t.machine related.newPlaced n j newPC newWord)
      (code_at checked e t related.newEntry n retained newPC)
    exact advance_path checked run typing k s t s' i before related decoded stepped flow
      [j] (by simp) path (Arm64.exec j t.machine).pc
      (by simpa only [Word.execute] using flow_ghost j newFlow t) pc
  | unchanged =>
    obtain ⟨instruction,falls⟩ := facts.unchanged edit
    obtain ⟨j,newWord,matched⟩ := instruction_matching c.map oldWords c.words o n i flow word instruction
    obtain ⟨off,off',take,newFlow,oldChoice,newChoice,target,conditioned⟩ :=
      matching_execution o n i j matched (typing.env k) typed s.machine t.machine related.state
    have retained : n < c.map.newCodeWords := by
      have bound := facts.newBound
      simp only [Block.newWords,edit] at bound
      dsimp [n]
      have := facts.positive
      omega
    have path := single_segment j newFlow t
      (fetch_checked c.words e.a.imageBase t.machine related.newPlaced n j newPC newWord)
      (code_at checked e t related.newEntry n retained newPC)
    have pc : CodeRel c.map p.a.imageBase e.a.imageBase
        (Arm64.exec i s.machine).pc (Arm64.exec j t.machine).pc := by
      cases take with
      | true =>
        rw [oldChoice,newChoice]
        exact target_edge checked _ _ o n off off' target s.machine t.machine oldPC newPC
      | false =>
        have conditional := conditioned rfl
        have fall : fallthrough c.map (o+1) (n+1) = true := by
          rw [oldNext,newNext]
          have h := falls i word
          cases i <;> simp only [Layout.conditional] at conditional <;> try contradiction
          all_goals exact h
        rw [oldChoice,newChoice]
        exact fall_edge checked _ _ o n fall s.machine t.machine oldPC newPC
    exact advance_path checked run typing k s t s' i before related decoded stepped flow
      [j] (by simp) path (Arm64.exec j t.machine).pc
      (by simpa only [Word.execute] using flow_ghost j newFlow t) pc
  | insertJump =>
    obtain ⟨instruction,leader,dst,mapped,jump⟩ := facts.inserted edit
    obtain ⟨j,newWord,matched⟩ := instruction_matching c.map oldWords c.words o n i flow word instruction
    obtain ⟨off,off',take,newFlow,oldChoice,newChoice,target,_conditioned⟩ :=
      matching_execution o n i j matched (typing.env k) typed s.machine t.machine related.state
    have extra : n+1 < c.map.newCodeWords := by
      have bound := facts.newBound
      simp only [Block.newWords,edit] at bound
      dsimp [n]
      have := facts.positive
      omega
    have path := single_segment j newFlow t
      (fetch_checked c.words e.a.imageBase t.machine related.newPlaced n j newPC newWord)
      (code_at checked e t related.newEntry n (by omega) newPC)
    cases take with
    | true =>
      have pc : CodeRel c.map p.a.imageBase e.a.imageBase
          (Arm64.exec i s.machine).pc (Arm64.exec j t.machine).pc := by
        rw [oldChoice,newChoice]
        exact target_edge checked _ _ o n off off' target s.machine t.machine oldPC newPC
      exact advance_path checked run typing k s t s' i before related decoded stepped flow
        [j] (by simp) path (Arm64.exec j t.machine).pc
        (by simpa only [Word.execute] using flow_ghost j newFlow t) pc
    | false =>
      let middle := Word.exec j t
      have middlePC : middle.machine.pc = e.a.imageBase+BitVec.ofNat 64 (4*(n+1)) := by
        change (Arm64.exec j t.machine).pc = _
        rw [newChoice]
        exact (congrArg (·+4) newPC).trans (next_address _ n)
      obtain ⟨jumpOff,jumpWord,jumpTarget⟩ := jumpTo_decoded c.words (n+1) dst
        (by simpa only [newNext] using jump)
      have middlePlaced : Placed c.words.toList e.a.imageBase middle.machine.mem := by
        dsimp [middle]
        rw [flow_ghost j newFlow t]
        exact related.newPlaced
      have second := single_segment (.branch false jumpOff) rfl middle
        (fetch_checked c.words e.a.imageBase middle.machine middlePlaced (n+1) _ middlePC jumpWord)
        (code_at checked e middle related.newEntry (n+1) extra middlePC)
      have allPath : Segment c [j,.branch false jumpOff] t := append_segment path second
      have finalPC : (Arm64.exec (.branch false jumpOff) middle.machine).pc =
          e.a.imageBase+BitVec.ofNat 64 dst := by
        change middle.machine.pc+jumpOff = _
        rw [middlePC,target_at_base,jumpTarget]
      have executed : Word.execute [j,.branch false jumpOff] t =
          {t with machine := {t.machine with pc := e.a.imageBase+BitVec.ofNat 64 dst}} := by
        change Word.exec (.branch false jumpOff) middle = _
        rw [flow_ghost (.branch false jumpOff) rfl middle,finalPC]
        dsimp [middle]
        rw [flow_ghost j newFlow t]
      have pc : CodeRel c.map p.a.imageBase e.a.imageBase
          (Arm64.exec i s.machine).pc (e.a.imageBase+BitVec.ofNat 64 dst) := by
        rw [oldChoice]
        exact edge checked _ _ _ _ _ _ leader mapped
          (by change s.machine.pc+4 = _; rw [oldPC,next_address,oldNext]) rfl
      exact advance_path checked run typing k s t s' i before related decoded stepped flow
        [j,.branch false jumpOff] (by simp) allPath _ executed pc

#print axioms proof
end Layout.Dscan.SliceC
