import SDscan.Split.HelperIdent.ScalarLookAlpha

/-! [inferred] Total scalar identifier decision, including the separately
called hyphen lookahead, as the same byte predicate used by the NEON mask.
-- @ref LLP 0002.003#34-producers — preserve all scalar branch cases and their actual locations.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem scalar_decision (run : Run 0) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames)
    (descriptor : s.machine.mem.readLE (s.machine.x 6+(8424#64)) 8 = run.a.source)
    (capacity : s.machine.mem.readLE (s.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (bound : (s.machine.x 11).toNat ≤ run.a.n)
    (pc : s.machine.pc = s.entry.input.imageBase+(7340#64)) :
    ∃ code, ScalarSegment s code
      (if identKeep s.machine.mem run.a.source (s.machine.x 11).toNat then 1886 else 1889) := by
  let c := byteAt s.machine.mem run.a.source (s.machine.x 11).toNat
  have head := scalar_head_segment run.a s descriptor pc
  change ScalarSegment s scalarReadClassify (if Spec.continues c 0 then 1886 else 1851) at head
  by_cases word : Spec.continues c 0 = true
  · have keep : identKeep s.machine.mem run.a.source (s.machine.x 11).toNat = true := by
      unfold identKeep
      rw [continues_split,word]
      rfl
    exact ⟨scalarReadClassify,by simpa only [word,keep,↓reduceIte] using head⟩
  · have notWord : Spec.continues c 0 = false := Bool.eq_false_iff.mpr word
    let tested := Word.execute scalarReadClassify s
    have headPC : tested.machine.pc = tested.entry.input.imageBase+(7404#64) := by
      rw [Word.execute_entry]
      simpa only [notWord,Bool.false_eq_true,↓reduceIte] using head.pc
    have hyp := scalar_hyphen_segment tested headPC
    let examined := Word.execute scalarHyphen tested
    have headMemory : tested.machine.mem = s.machine.mem := by
      rw [Word.execute_machine]
      exact (scalar_read_classify_fields run.a s.machine descriptor).2.2.2.2.1
    have hypMemory : examined.machine.mem = tested.machine.mem := by
      rw [Word.execute_machine]
      exact raw_readonly scalarHyphen tested.machine (by decide +kernel)
    have headByte : tested.machine.x 12 = c.setWidth 64 := by
      rw [Word.execute_machine]
      exact (scalar_read_classify_fields run.a s.machine descriptor).2.2.2.1
    by_cases hyphen : tested.machine.x 12 = (45#64)
    · have char : c = (45#8) := (byte_hyphen c).mp (headByte.symm.trans hyphen)
      have hypPC : examined.machine.pc = examined.entry.input.imageBase+(7416#64) := by
        rw [Word.execute_entry,Word.execute_entry]
        simpa only [hyphen,↓reduceIte,tested,Word.execute_entry,Nat.reduceMul] using hyp.pc
      have examinedBase : examined.machine.x 6 = s.machine.x 6 := hyp.base.trans head.base
      have examinedCursor : examined.machine.x 11 = s.machine.x 11 := hyp.cursor.trans head.cursor
      have examinedDescriptor : examined.machine.mem.readLE (examined.machine.x 6+(8424#64)) 8 = run.a.source := by
        rw [examinedBase,hypMemory,headMemory]
        exact descriptor
      have examinedCapacity : examined.machine.mem.readLE (examined.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64) := by
        rw [examinedBase,hypMemory,headMemory]
        exact capacity
      obtain ⟨tail,tailResult⟩ := scalar_look_alpha_segment run examined (examinedBase.trans base)
        examinedDescriptor examinedCapacity (by rw [examinedCursor]; exact bound) hypPC
      have keep : identKeep s.machine.mem run.a.source (s.machine.x 11).toNat =
          Spec.letter (byteAt s.machine.mem run.a.source ((s.machine.x 11).toNat+1)) := by
        unfold identKeep
        rw [continues_split,notWord]
        change (false || (c == (45#8) && _)) = _
        rw [char]
        rfl
      have joinedHead : ScalarSegment s (scalarReadClassify++scalarHyphen) 1854 := by
        apply ScalarSegment.append s scalarReadClassify scalarHyphen _ 1854 head
        simpa only [hyphen,↓reduceIte] using hyp
      have joined := ScalarSegment.append s (scalarReadClassify++scalarHyphen) tail 1854 _ joinedHead
        (by rw [Word.execute_append]; exact tailResult)
      refine ⟨(scalarReadClassify++scalarHyphen)++tail,?_⟩
      simpa only [hypMemory,headMemory,examinedCursor,keep] using joined
    · have char : c ≠ (45#8) := by
        intro same
        exact hyphen (headByte.trans ((byte_hyphen c).mpr same))
      have hypPC : examined.machine.pc = examined.entry.input.imageBase+(7536#64) := by
        rw [Word.execute_entry,Word.execute_entry]
        simpa only [hyphen,↓reduceIte,tested,Word.execute_entry,Nat.reduceMul] using hyp.pc
      have stop := scalar_stop_segment examined hypPC
      have keep : identKeep s.machine.mem run.a.source (s.machine.x 11).toNat = false := by
        unfold identKeep
        rw [continues_split,notWord]
        change (false || (c == (45#8) && _)) = false
        have bitfalse : (c == (45#8)) = false := by
          apply Bool.eq_false_iff.mpr
          intro equal
          exact char (eq_of_beq equal)
        rw [bitfalse]
        rfl
      have joinedHead : ScalarSegment s (scalarReadClassify++scalarHyphen) 1884 := by
        apply ScalarSegment.append s scalarReadClassify scalarHyphen _ 1884 head
        simpa only [hyphen,↓reduceIte] using hyp
      have joined := ScalarSegment.append s (scalarReadClassify++scalarHyphen) scalarStopBranch 1884 1889 joinedHead
        (by rw [Word.execute_append]; exact stop)
      exact ⟨(scalarReadClassify++scalarHyphen)++scalarStopBranch,by simpa only [keep,Bool.false_eq_true,↓reduceIte] using joined⟩

#print axioms scalar_decision
end SDscan.Split.HelperIdent
