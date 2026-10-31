import SDscan.Split.HelperIdent.ScalarLookahead

/-! [inferred] Located scalar segments, including their final control word.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — preserve actual fetch locations while splitting the scalar scan.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem source_final_located (offset count : Nat) (inside : offset+count < 66)
    (last : Instr) (pin : SShape.Certificate.target (1828+offset+count) = last)
    (s : FragmentV1Machine.State) (linear : Recipe.linear (sourceSlice offset count) = true)
    (size : (sourceSlice offset count).length = count)
    (pc : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*(1828+offset))) :
    Word.Located SShape.shapedImage (sourceSlice offset count++[last]) s := by
  rw [Word.located_append]
  refine ⟨source_slice_located offset count (by omega) s linear pc,?_,trivial⟩
  refine ⟨1828+offset+count,by rw [SShape.DecodeFacts.instruction_count]; omega,?_,?_⟩
  · rw [SShape.Lookup.target (1828+offset+count) (by omega),pin]
  · rw [Word.execute_machine,Recipe.linear_pc _ s.machine linear,pc,size]
    simp only [Word.execute_entry,Nat.mul_add,BitVec.ofNat_add,BitVec.add_assoc]

theorem scalar_guard_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7328#64)) : Word.Located SShape.shapedImage scalarGuard s := by
  have split : scalarGuard = sourceSlice 4 2++[one_target_instruction% 1834] := by decide +kernel
  rw [split]
  exact source_final_located 4 2 (by decide) _ (by decide +kernel) s (by decide +kernel) (by decide +kernel) pc

theorem scalar_load_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7340#64)) : Word.Located SShape.shapedImage scalarLoad s := by
  have split : scalarLoad = sourceSlice 7 2 := by decide +kernel
  rw [split]
  exact source_slice_located 7 2 (by decide) s (by decide +kernel) pc

theorem scalar_classify_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7348#64)) : Word.Located SShape.shapedImage scalarClassify s := by
  have split : scalarClassify = sourceSlice 9 13++[one_target_instruction% 1850] := by decide +kernel
  rw [split]
  exact source_final_located 9 13 (by decide) _ (by decide +kernel) s (by decide +kernel) (by decide +kernel) pc

theorem scalar_hyphen_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7404#64)) : Word.Located SShape.shapedImage scalarHyphen s := by
  have split : scalarHyphen = sourceSlice 23 2++[one_target_instruction% 1853] := by decide +kernel
  rw [split]
  exact source_final_located 23 2 (by decide) _ (by decide +kernel) s (by decide +kernel) (by decide +kernel) pc

theorem scalar_increment_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7544#64)) : Word.Located SShape.shapedImage scalarIncrement s := by
  have split : scalarIncrement = sourceSlice 58 2++[one_target_instruction% 1888] := by decide +kernel
  rw [split]
  exact source_final_located 58 2 (by decide) _ (by decide +kernel) s (by decide +kernel) (by decide +kernel) pc

theorem scalar_look_located (s : FragmentV1Machine.State)
    (nowrap : (s.machine.x 6).toNat+25904 ≤ 2^64)
    (separate : (atIndex (scalarAtEntry s.machine)).toNat < (atCapacity (scalarAtEntry s.machine)).toNat →
      ∀ j, j < 8 → atSource (scalarAtEntry s.machine)+atIndex (scalarAtEntry s.machine) ≠
        (scalarAtEntry s.machine).x 6+(2808#64)+BitVec.ofNat 64 j)
    (pc : s.machine.pc = s.entry.input.imageBase+(7416#64)) :
    Word.Located SShape.shapedImage (scalarLookCode s.machine) s := by
  let prepared := Word.execute scalarSetup s
  let called := Word.exec scalarCall prepared
  have prepare : Word.Located SShape.shapedImage scalarSetup s :=
    source_slice_located 26 11 (by decide) s (by decide +kernel) pc
  have preparePC : prepared.machine.pc = s.entry.input.imageBase+(7460#64) := by
    rw [Word.execute_machine,Recipe.linear_pc scalarSetup s.machine (by decide +kernel),pc]
    change s.entry.input.imageBase+(7416#64)+(44#64) = _
    bv_omega
  have call : Word.Located SShape.shapedImage [scalarCall] prepared := by
    refine ⟨⟨1865,by rw [SShape.DecodeFacts.instruction_count]; decide,?_,preparePC⟩,trivial⟩
    rw [SShape.Lookup.target 1865 (by decide)]
    exact congrArg some (by decide +kernel : SShape.Certificate.target 1865 = scalarCall)
  have calledRaw : called.machine = scalarAtEntry s.machine := by
    change Arm64.exec scalarCall (Word.execute scalarSetup s).machine = _
    rw [Word.execute_machine]
    rfl
  have calledWrap : (called.machine.x 6).toNat+25904 ≤ 2^64 := by
    rw [calledRaw,(scalar_at_arguments s.machine nowrap).1]
    exact nowrap
  have callPC : called.machine.pc = called.entry.input.imageBase+(5068#64) := by
    change (Arm64.exec scalarCall prepared.machine).pc = _
    rw [(scalar_call_fields prepared.machine).2.2.2,preparePC]
    change s.entry.input.imageBase+(7460#64)-(2392#64) = s.entry.input.imageBase+(5068#64)
    bv_omega
  have callee := at_located SShape.shapedImage at_in_source SShape.DecodeFacts.instruction_count called calledWrap callPC
  have returnPC : (Word.execute (atPath (atInside called.machine)) called).machine.pc =
      s.entry.input.imageBase+(7464#64) := by
    rw [Word.execute_machine,(at_summary called.machine calledWrap (by rw [calledRaw]; exact separate)).2.2]
    change (Arm64.exec scalarCall prepared.machine).x 30 = _
    rw [(scalar_call_fields prepared.machine).2.2.1,preparePC]
    bv_omega
  have calledEntry : called.entry = s.entry := by
    change (Word.exec scalarCall (Word.execute scalarSetup s)).entry = s.entry
    rw [Word.exec_entry,Word.execute_entry]
  have reload := source_slice_located 38 4 (by decide)
    (Word.execute (atPath (atInside called.machine)) called) (by decide +kernel) (by
      rw [Word.execute_entry,calledEntry]; exact returnPC)
  unfold scalarLookCode
  rw [Word.located_append,Word.located_append,Word.located_append]
  refine ⟨⟨⟨prepare,call⟩,?_⟩,?_⟩
  · change Word.Located SShape.shapedImage (atPath (atInside (scalarAtEntry s.machine))) called
    rw [←calledRaw]
    exact callee
  · change Word.Located SShape.shapedImage (sourceSlice 38 4)
      (Word.execute (atPath (atInside (scalarAtEntry s.machine))) called)
    rw [←calledRaw]
    exact reload

#print axioms scalar_classify_located
end SDscan.Split.HelperIdent
