import SDscan.Split.HelperIdent.ScalarTestHead

/-! [inferred] Composable actual scalar segments keep the scan's live cursor,
limit and frame register while allowing private scratch values to differ.
-- @ref LLP 0002.003#34-producers — compose semantic interfaces instead of reducing whole scalar traces.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

structure ScalarSegment (s : FragmentV1Machine.State) (code : List Arm64.Instr) (stop : Nat) : Prop where
  located : Word.Located SShape.shapedImage code s
  allowed : code.all scalarAllowed = true
  base : (Word.execute code s).machine.x 6 = s.machine.x 6
  limit : (Word.execute code s).machine.x 10 = s.machine.x 10
  cursor : (Word.execute code s).machine.x 11 = s.machine.x 11
  pc : (Word.execute code s).machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*stop)

theorem ScalarSegment.append (s : FragmentV1Machine.State) (left right : List Arm64.Instr) (middle stop : Nat)
    (first : ScalarSegment s left middle) (second : ScalarSegment (Word.execute left s) right stop) :
    ScalarSegment s (left++right) stop := by
  refine ⟨(Word.located_append _ _ _ _).mpr ⟨first.located,second.located⟩,?_,?_,?_,?_,?_⟩
  · simp only [List.all_append,first.allowed,second.allowed,Bool.and_self]
  · rw [Word.execute_append]; exact second.base.trans first.base
  · rw [Word.execute_append]; exact second.limit.trans first.limit
  · rw [Word.execute_append]; exact second.cursor.trans first.cursor
  · rw [Word.execute_append,second.pc,Word.execute_entry]

theorem ScalarSegment.input (run : Run 0) (s : FragmentV1Machine.State) (code : List Arm64.Instr) (stop : Nat)
    (segment : ScalarSegment s code stop) (base : s.machine.x 6 = run.a.frames) :
    ∀ k, k < run.a.n+64 → byteAt (Word.execute code s).machine.mem run.a.source k = byteAt s.machine.mem run.a.source k :=
  frameOnly_input run code s base (scalar_frame_only code segment.allowed) (source_reserved code s segment.located)

theorem ScalarSegment.slot (run : Run 0) (s : FragmentV1Machine.State) (code : List Arm64.Instr) (stop offset : Nat)
    (segment : ScalarSegment s code stop) (base : s.machine.x 6 = run.a.frames)
    (selected : offset ∈ [8424,8432,8960]) :
    (Word.execute code s).machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 offset) 8 =
      s.machine.mem.readLE (s.machine.x 6+BitVec.ofNat 64 offset) 8 := by
  have bounds : offset%8 = 0 ∧ offset+8 ≤ 25904 := by
    simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at selected
    rcases selected with rfl | rfl | rfl <;> decide
  apply slot_read (s.machine.x 6) offset bounds.1 bounds.2 code s rfl (by rw [base]; exact run.entry.frameNoWrap) ?_
    (source_reserved code s segment.located)
  apply List.all_eq_true.mpr
  intro i member
  have properties := scalar_allowed_frame i (List.all_eq_true.mp segment.allowed i member)
  simp only [List.mem_cons,List.mem_singleton,List.not_mem_nil,or_false] at selected
  rcases selected with rfl | rfl | rfl
  · exact properties.2.1
  · exact properties.2.2.1
  · exact properties.2.2.2

theorem scalar_head_segment (a : EntryInput) (s : FragmentV1Machine.State)
    (descriptor : s.machine.mem.readLE (s.machine.x 6+(8424#64)) 8 = a.source)
    (pc : s.machine.pc = s.entry.input.imageBase+(7340#64)) :
    ScalarSegment s scalarReadClassify (if Spec.continues (byteAt s.machine.mem a.source (s.machine.x 11).toNat) 0 then 1886 else 1851) := by
  have fields := scalar_read_classify_fields a s.machine descriptor
  refine ⟨scalar_read_classify_located s pc,?_,?_,?_,?_,?_⟩
  · simp only [scalarReadClassify,List.all_append,scalar_main_allowed.2.1,scalar_main_allowed.2.2.1,Bool.and_self]
  · rw [Word.execute_machine]; exact fields.1
  · rw [Word.execute_machine]; exact fields.2.1
  · rw [Word.execute_machine]; exact fields.2.2.1
  · rw [Word.execute_machine,fields.2.2.2.2.2,pc]
    split <;> simp only [↓reduceIte,BitVec.add_assoc] <;> rfl

theorem scalar_hyphen_segment (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7404#64)) :
    ScalarSegment s scalarHyphen (if s.machine.x 12 = (45#64) then 1854 else 1884) := by
  refine ⟨scalar_hyphen_located s pc,scalar_main_allowed.2.2.2.1,?_,?_,?_,?_⟩
  · exact SClean.RegisterPath.execute scalarHyphen 6 s (by decide +kernel)
  · exact SClean.RegisterPath.execute scalarHyphen 10 s (by decide +kernel)
  · exact SClean.RegisterPath.execute scalarHyphen 11 s (by decide +kernel)
  · rw [Word.execute_machine,scalar_hyphen_fields,pc]
    split <;> simp only [↓reduceIte,BitVec.add_assoc] <;> rfl

def scalarStopBranch : List Arm64.Instr := [one_target_instruction% 1884]

theorem scalar_stop_segment (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7536#64)) : ScalarSegment s scalarStopBranch 1889 := by
  refine ⟨?_,scalar_main_allowed.2.2.2.2.2,?_,?_,?_,?_⟩
  · refine ⟨⟨1884,by rw [SShape.DecodeFacts.instruction_count]; decide,?_,pc⟩,trivial⟩
    rw [SShape.Lookup.target 1884 (by decide)]
    exact congrArg some (by decide +kernel : SShape.Certificate.target 1884 = one_target_instruction% 1884)
  · exact SClean.RegisterPath.execute scalarStopBranch 6 s (by decide +kernel)
  · exact SClean.RegisterPath.execute scalarStopBranch 10 s (by decide +kernel)
  · exact SClean.RegisterPath.execute scalarStopBranch 11 s (by decide +kernel)
  · change s.machine.pc+(20#64) = _
    rw [pc]; bv_omega

#print axioms scalar_head_segment
end SDscan.Split.HelperIdent
