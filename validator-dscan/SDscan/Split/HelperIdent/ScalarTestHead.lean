import SDscan.Split.HelperIdent.ScalarLookValue

/-! [inferred] The scalar loop reads the current source byte and tests the
non-hyphen word classes before taking the separate lookahead arm.
-- @ref LLP 0002.003#34-producers — expose the scalar decision at the same source position as the vector mask.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

def scalarReadClassify : List Arm64.Instr := scalarLoad++scalarClassify

theorem current_source_byte (a : EntryInput) (s : Arm64.State)
    (descriptor : s.mem.readLE (s.x 6+(8424#64)) 8 = a.source) :
    (Lower.execList scalarLoad s).x 12 =
      (byteAt s.mem a.source (s.x 11).toNat).setWidth 64 := by
  rw [(scalar_load_fields s).1]
  simp only [Nat.reduceMul,BitVec.ofNat_eq_ofNat] at descriptor ⊢
  rw [descriptor,IdentStep.load_byte]
  simp only [byteAt,BitVec.ofNat_toNat,BitVec.setWidth_eq]

theorem scalar_read_classify_aux (a : EntryInput) (s loaded : Arm64.State)
    (loadEq : Lower.execList scalarLoad s = loaded)
    (descriptor : s.mem.readLE (s.x 6+(8424#64)) 8 = a.source) :
    (Lower.execList scalarReadClassify s).x 6 = s.x 6 ∧
    (Lower.execList scalarReadClassify s).x 10 = s.x 10 ∧
    (Lower.execList scalarReadClassify s).x 11 = s.x 11 ∧
    (Lower.execList scalarReadClassify s).x 12 = (byteAt s.mem a.source (s.x 11).toNat).setWidth 64 ∧
    (Lower.execList scalarReadClassify s).mem = s.mem ∧
    (Lower.execList scalarReadClassify s).pc =
      if Spec.continues (byteAt s.mem a.source (s.x 11).toNat) 0 then s.pc+(204#64) else s.pc+(64#64) := by
  have fields := scalar_load_fields s
  rw [loadEq] at fields
  have byte := current_source_byte a s descriptor
  rw [loadEq] at byte
  unfold scalarReadClassify
  rw [Lower.execList_append,loadEq]
  have classified := scalar_classify_fields loaded
  refine ⟨?_,classified.1.trans fields.2.2.1,classified.2.1.trans fields.2.2.2.1,
    classified.2.2.1.trans byte,classified.2.2.2.1.trans fields.2.2.2.2.1,?_⟩
  · exact (SClean.RegisterPath.lower scalarClassify 6 loaded (by decide +kernel)).trans fields.2.1
  · rw [classified.2.2.2.2,byte,scalar_word_byte,fields.2.2.2.2.2]
    split <;> simp only [BitVec.add_assoc] <;> rfl

theorem scalar_read_classify_fields (a : EntryInput) (s : Arm64.State)
    (descriptor : s.mem.readLE (s.x 6+(8424#64)) 8 = a.source) :
    (Lower.execList scalarReadClassify s).x 6 = s.x 6 ∧
    (Lower.execList scalarReadClassify s).x 10 = s.x 10 ∧
    (Lower.execList scalarReadClassify s).x 11 = s.x 11 ∧
    (Lower.execList scalarReadClassify s).x 12 = (byteAt s.mem a.source (s.x 11).toNat).setWidth 64 ∧
    (Lower.execList scalarReadClassify s).mem = s.mem ∧
    (Lower.execList scalarReadClassify s).pc =
      if Spec.continues (byteAt s.mem a.source (s.x 11).toNat) 0 then s.pc+(204#64) else s.pc+(64#64) :=
  scalar_read_classify_aux a s (Lower.execList scalarLoad s) rfl descriptor

theorem scalar_read_classify_located (s : FragmentV1Machine.State)
    (pc : s.machine.pc = s.entry.input.imageBase+(7340#64)) :
    Word.Located SShape.shapedImage scalarReadClassify s := by
  unfold scalarReadClassify
  rw [Word.located_append]
  refine ⟨scalar_load_located s pc,scalar_classify_located _ ?_⟩
  rw [Word.execute_machine,(scalar_load_fields s.machine).2.2.2.2.2,pc,Word.execute_entry]
  bv_omega

theorem continues_split (c next : Byte) : Spec.continues c next =
    (Spec.continues c 0 || (c == 45 && Spec.letter next)) := by
  simp only [Spec.continues,show Spec.letter 0 = false from rfl,Bool.and_false,Bool.or_false]

theorem byte_hyphen : ∀ c : Byte, (c.setWidth 64 = (45#64)) ↔ c = (45#8) := by decide +kernel

#print axioms scalar_read_classify_fields
end SDscan.Split.HelperIdent
