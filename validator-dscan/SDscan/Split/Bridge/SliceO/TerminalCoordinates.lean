import SDscan.Split.Bridge.SliceO.Common

/-! [inferred] A last source instruction cannot be an ordinary in-image
control edge. The finite check covers every potential direct branch outcome.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — distinguish exhaustion from an interior origin node.
-/
namespace SDscan.Split.Bridge.SliceO
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def controlOffsets (index : Nat) (instruction : Instr) : List Addr :=
  match instruction with
  | .branch _ off => [BitVec.ofNat 64 (4*index)+off]
  | .branchCond _ off | .compareBranch _ _ _ off | .testBranch _ _ _ off =>
      [BitVec.ofNat 64 (4*index)+4,BitVec.ofNat 64 (4*index)+off]
  | .branchReg .. => []
  | _ => [BitVec.ofNat 64 (4*index)+4]

def controlOffsetCheck (index : Nat) : Bool :=
  (controlOffsets index (sourceInstruction index)).all fun offset =>
    decide (offset.toNat%4 = 0 ∧ offset.toNat/4 < 4359)

def controlOffsetChunk (chunk : Nat) : Bool :=
  (List.range (min 512 (4359-512*chunk))).all fun offset => controlOffsetCheck (512*chunk+offset)

theorem offsets_0 : controlOffsetChunk 0 = true := by decide +kernel
theorem offsets_1 : controlOffsetChunk 1 = true := by decide +kernel
theorem offsets_2 : controlOffsetChunk 2 = true := by decide +kernel
theorem offsets_3 : controlOffsetChunk 3 = true := by decide +kernel
theorem offsets_4 : controlOffsetChunk 4 = true := by decide +kernel
theorem offsets_5 : controlOffsetChunk 5 = true := by decide +kernel
theorem offsets_6 : controlOffsetChunk 6 = true := by decide +kernel
theorem offsets_7 : controlOffsetChunk 7 = true := by decide +kernel
theorem offsets_8 : controlOffsetChunk 8 = true := by decide +kernel

theorem control_offsets_checked (index : Nat) (bound : index < 4359) : controlOffsetCheck index = true := by
  have chunks : (List.range 9).all controlOffsetChunk = true := by
    simp only [List.range_succ,List.range_zero,List.all_append,List.all_cons,List.all_nil,
      offsets_0,offsets_1,offsets_2,offsets_3,offsets_4,offsets_5,offsets_6,offsets_7,offsets_8,Bool.true_and]
  have chunk := List.all_eq_true.mp chunks (index/512) (List.mem_range.mpr (by omega))
  have result := List.all_eq_true.mp chunk (index%512) (List.mem_range.mpr (by omega))
  simpa only [show 512*(index/512)+index%512 = index by omega] using result

theorem relative_offset_member (base : Addr) (index : Nat) (instruction : Instr) (state : Arm64.State)
    (nonreturn : ∀ r returned, instruction ≠ .branchReg r returned) :
    originRelativePC base index instruction state ∈ controlOffsets index instruction := by
  cases instruction with
  | branch link off => simp [originRelativePC,controlOffsets]
  | branchCond cond off | compareBranch width nonzero r off | testBranch nonzero r bit off =>
    simp only [originRelativePC,controlOffsets]
    split <;> simp
  | branchReg r returned => exact False.elim (nonreturn r returned rfl)
  | _ => simp [originRelativePC,controlOffsets]

theorem nonreturn_interior (old : SShape.Run) (index : Nat) (bound : index < 4359)
    (instruction : Instr) (actual : sourceInstruction index = instruction)
    (state : FragmentV1Machine.State) (pc : state.machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*index))
    (nonreturn : ∀ r returned, instruction ≠ .branchReg r returned) :
    ∃ next, next < 4359 ∧ (Word.exec instruction state).machine.pc = old.a.imageBase+BitVec.ofNat 64 (4*next) := by
  let offset := originRelativePC old.a.imageBase index instruction state.machine
  have checked := control_offsets_checked index bound
  rw [controlOffsetCheck,actual] at checked
  have within := of_decide_eq_true (List.all_eq_true.mp checked offset
    (relative_offset_member old.a.imageBase index instruction state.machine nonreturn))
  refine ⟨offset.toNat/4,within.2,?_⟩
  change (Arm64.exec instruction state.machine).pc = _
  rw [origin_relative_pc old.a.imageBase index instruction state.machine pc]
  have numeric : offset.toNat = 4*(offset.toNat/4) := by omega
  have encoded := congrArg (BitVec.ofNat 64) numeric
  simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq] at encoded
  exact congrArg (old.a.imageBase+·) encoded

theorem last_is_return (old : SShape.Run) (head : List Instr) (instruction : Instr)
    (split : old.shaped = head++[instruction]) (number : Nat)
    (boundary : OriginReplayBoundary old number (Word.execute head old.target)) :
    instruction = .branchReg 30 true ∧ (replayRow number).context = [] := by
  have current := origin_replay_current old head [] instruction split number boundary
  have returned := (SShape.Split.Control.proof old).2
  change (Word.execute old.shaped old.target).machine.pc = old.target.entry.machine.x 30 at returned
  have host : old.target.entry.machine.x 30 = old.target.machine.x 30 := by rw [old.entry.canonical]; rfl
  have finalPC : (Word.exec instruction (Word.execute head old.target)).machine.pc = old.target.machine.x 30 := by
    simpa only [split,Word.execute_append,Word.execute,host] using returned
  by_cases isReturn : ∃ r flag, instruction = .branchReg r flag
  · obtain ⟨r,flag,rfl⟩ := isReturn
    obtain ⟨origin,facts,bound,atNode,holds,mapped,position,contextBound⟩ := boundary
    have node := origin_node_facts origin bound facts atNode
    have correspondence := origin_replay_facts origin number bound mapped
    have actual : SShape.Certificate.target (originRow origin).index = .branchReg r flag := by
      rw [←correspondence.index]
      exact current.2.2.1.symm
    obtain ⟨rEq,flagEq,value⟩ := origin_return_value old.a (old.target.machine.x 30) origin facts node
      (Word.execute head old.target) holds r flag actual
    refine ⟨by rw [rEq,flagEq],?_⟩
    rw [correspondence.context]
    cases reversed : (originRow origin).context.reverse with
    | nil => exact List.reverse_eq_nil_iff.mp reversed
    | cons call rest =>
      have member : call ∈ (originRow origin).context := List.mem_reverse.mp (by rw [reversed]; simp)
      have callBound := contextBound call member
      have link : (Word.execute head old.target).machine.readX r = old.a.imageBase+BitVec.ofNat 64 (4*(call+1)) := by
        simpa only [originExpectedReturn,reversed,OriginAtom.value] using value
      have same : old.a.imageBase+BitVec.ofNat 64 (4*(call+1)) = old.target.machine.x 30 := link.symm.trans finalPC
      have inside : InsideImage SShape.shapedImage.words old.a.imageBase (old.a.imageBase+BitVec.ofNat 64 (4*(call+1))) := by
        have nowrap := old.entry.noWrap
        rw [old.entry.extent] at nowrap
        have words : SShape.shapedImage.words.length = 6105 := SShape.DecodeFacts.word_count
        unfold InsideImage
        rw [words] at nowrap ⊢
        have address := Lower.add_toNat old.a.imageBase (4*(call+1)) (by omega)
        simp only [address]
        omega
      rw [same] at inside
      exact False.elim (old.entry.returnOutside inside)
  · have nonreturn : ∀ r flag, instruction ≠ .branchReg r flag := by
      intro r flag same
      exact isReturn ⟨r,flag,same⟩
    obtain ⟨next,nextBound,nextPC⟩ := nonreturn_interior old _ current.2.1 instruction current.2.2.1.symm
      _ current.2.2.2 nonreturn
    exact False.elim (origin_shaped_outside old next nextBound (nextPC.symm.trans finalPC))

end SDscan.Split.Bridge.SliceO
