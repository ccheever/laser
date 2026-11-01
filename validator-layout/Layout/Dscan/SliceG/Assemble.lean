import Layout.Dscan.SliceG.Map

/-! [inferred] Symbolic assembly avoids elaborator reduction of the actual
large check while composing already checked component proofs.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — prove precisely the frozen Boolean predicate.
-/
namespace Layout.Dscan.SliceG
set_option autoImplicit false
set_option Elab.async false

theorem structural_of_parts (old new : Array (BitVec 32)) (c : Certificate)
    (oldPositive : 0 < c.oldCodeWords) (newPositive : 0 < c.newCodeWords)
    (oldBound : c.oldCodeWords ≤ old.size) (newBound : c.newCodeWords ≤ new.size)
    (oldSmall : 4*old.size < 2^32) (newSmall : 4*new.size < 2^32)
    (partition : partitions c = true) (leader : c.isLeader (4*c.oldEntry) = true)
    (entry : c.relocate (4*c.oldEntry) = some (4*c.newEntry))
    (suffix : old.toList.drop c.oldCodeWords = new.toList.drop c.newCodeWords)
    (blocks : c.blocks.all (fun b => block c old new b || opaqueBlock old new b) = true) :
    structural old new c = true := by
  simp only [structural,Bool.and_eq_true,decide_eq_true_eq,beq_iff_eq]
  exact ⟨⟨⟨⟨⟨⟨⟨⟨⟨⟨oldPositive,newPositive⟩,oldBound⟩,newBound⟩,oldSmall⟩,
    newSmall⟩,partition⟩,leader⟩,entry⟩,suffix⟩,blocks⟩

theorem check_of_parts (c : Candidate)
    (oldCode : c.map.oldCodeWords = 4423) (oldEntry : c.map.oldEntry = 0)
    (structureChecked : structural oldWords c.words c.map = true)
    (alignment : (c.artifact.poolOffsets.zip Validator.Showcase.FragmentV1.lexerS3.constants).all
      (fun pair => 0 < pair.2.alignment && pair.1.offset % pair.2.alignment == 0) = true) :
    check c = true := by
  simp only [check,Bool.and_eq_true,beq_iff_eq]
  exact ⟨⟨⟨oldCode,oldEntry⟩,structureChecked⟩,alignment⟩

theorem permutation_of_parts (c : Certificate)
    (orderSize : (c.order.size == c.blocks.size) = true)
    (positionSize : (c.positions.size == c.blocks.size) = true)
    (left : (List.range c.blocks.size).all (fun i =>
      (c.positions[i]?.bind fun p => c.order[p]?) == some i) = true)
    (right : (List.range c.blocks.size).all (fun i =>
      (c.order[i]?.bind fun p => c.positions[p]?) == some i) = true) :
    permutation c = true :=
  Bool.and_eq_true_iff.mpr ⟨Bool.and_eq_true_iff.mpr ⟨Bool.and_eq_true_iff.mpr
    ⟨orderSize,positionSize⟩,left⟩,right⟩

theorem partitions_of_parts (c : Certificate)
    (old : chain Block.oldStart Block.words 0 c.blocks.toList c.oldCodeWords = true)
    (positive : c.blocks.all (fun b => b.words != 0) = true)
    (nonempty : (!c.blocks.isEmpty) = true)
    (permuted : permutation c = true)
    (new : chain Block.newStart Block.newWords 0 c.physical c.newCodeWords = true) :
    partitions c = true :=
  Bool.and_eq_true_iff.mpr ⟨Bool.and_eq_true_iff.mpr ⟨Bool.and_eq_true_iff.mpr
    ⟨Bool.and_eq_true_iff.mpr ⟨old,positive⟩,nonempty⟩,permuted⟩,new⟩

end Layout.Dscan.SliceG
