import Validator.Showcase.LexerCore.RootSnapshot.CopyModel
import Validator.Lower.FragmentV1.Memory

/-! [inferred] A copied record is initialized and retains its live indent charge.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — saved snapshots own the same charged increasing stack.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Validator.Lower
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

variable {a : EntryInput} {c t : Config}

theorem level_address_base (a : EntryInput) (saved : Bool) (i off : Nat) :
    levelAddress a saved i off = levelBase a saved + BitVec.ofNat 64 (16*i+off) := by
  simp [levelAddress,BitVec.ofNat_add,BitVec.ofNat_toNat,Nat.mul_comm,BitVec.add_assoc]

theorem copy_reads_initialized (live : LevelPrefix c a.scratch count) (inside : i < count) :
    initializedRange c.state (levelAddress a false i 0) 8 = true ∧
    initializedRange (copyIndent a c.state i) (levelAddress a false i 8) 1 = true := by
  constructor
  · apply List.all_eq_true.mpr
    intro j hj
    have initialized := live i inside j (show j < 9 by have := List.mem_range.mp hj; omega)
    simpa only [level_address_base,levelBase,Bool.false_eq_true,↓reduceIte,Nat.add_zero,
      BitVec.ofNat_add,BitVec.add_assoc] using initialized
  · have initialized := live i inside 8 (by omega)
    have atAddress : c.state.initialized (levelAddress a false i 8) = true := by
      simpa only [level_address_base,levelBase,Bool.false_eq_true,↓reduceIte] using initialized
    simp [initializedRange,copyIndent,storedState,recordAccess,State.markInitialized,attrField,indentField,
      atAddress,Ty.bytes,Width.bits]

theorem copyModel_initialized (h : RootBuffers a c) (model : State) (i : Nat) (inside : i < 5793)
    (j : Nat) (hj : j < 9) :
    (copyModel a model i).initialized (savedBase a+BitVec.ofNat 64 (16*i+j)) = true := by
  have nowrap := level_nowrap h true
  have hn : (savedBase a).toNat+5793*16 ≤ 2^64 := nowrap
  have ha0 := level_address_nat nowrap inside (by omega : 0 < 16)
  have ha8 := level_address_nat nowrap inside (by omega : 8 < 16)
  have hx : (savedBase a+BitVec.ofNat 64 (16*i+j)).toNat = (savedBase a).toNat+16*i+j := by
    rw [add_toNat _ _ (by omega)]
    omega
  simp only [copyModel,copyIndent,storedState,recordAccess,State.markInitialized,indentField,attrField,
    Ty.bytes,Width.bits,ha0,ha8,levelBase,Bool.true_eq,↓reduceIte,hx,Bool.or_eq_true,Bool.and_eq_true,decide_eq_true_eq]
  omega

theorem copyModel_indent (h : RootBuffers a c) (model : State) (i : Nat) (inside : i < 5793) :
    ((copyModel a model i).mem.readLE (savedBase a+BitVec.ofNat 64 (16*i)) 8 : BitVec 64).toNat =
      (model.mem.readLE (a.scratch+BitVec.ofNat 64 (16*i)) 8 : BitVec 64).toNat := by
  have nowrap := level_nowrap h true
  have hn : (savedBase a).toNat+5793*16 ≤ 2^64 := nowrap
  have ha0 := level_address_nat nowrap inside (by omega : 0 < 16)
  have ha8 := level_address_nat nowrap inside (by omega : 8 < 16)
  have foreign : ∀ (m : Mem) (v : BitVec 8),
      (m.writeLE (levelAddress a true i 8) 1 v).readLE (levelAddress a true i 0) 8 =
        m.readLE (levelAddress a true i 0) 8 := by
    intro m v
    apply Validator.Lower.FragmentV1.readLE_writeLE_frame
    intro j hj k hk eq
    have he := congrArg BitVec.toNat eq
    rw [add_toNat _ _ (by rw [ha0]; change (savedBase a).toNat+i*16+0+j < 2^64; omega),
      add_toNat _ _ (by rw [ha8]; change (savedBase a).toNat+i*16+8+k < 2^64; omega),ha0,ha8] at he
    omega
  have base := level_address_base a true i 0
  have source := level_address_base a false i 0
  simp only [levelBase,Bool.true_eq,Bool.false_eq_true,↓reduceIte,Nat.add_zero] at base source
  rw [←base,←source]
  simp only [copyModel,copyIndent,storedState,recordAccess,State.markInitialized,indentField,attrField,
    Ty.read,Value.write,Width.bits,BitVec.setWidth_eq]
  rw [foreign,Validator.Lower.FragmentV1.readLE_writeLE]
  omega

theorem copyModel_prior_indent (h : RootBuffers a c) (model : State) (i j : Nat)
    (inside : i < 5793) (earlier : j < i) :
    (copyModel a model i).mem.readLE (savedBase a+BitVec.ofNat 64 (16*j)) 8 =
      model.mem.readLE (savedBase a+BitVec.ofNat 64 (16*j)) 8 := by
  have effect := copyModel_effect h model i inside
  have hn : (savedBase a).toNat+5793*16 ≤ 2^64 := level_nowrap h true
  apply readLE_congr
  intro k hk
  apply (effect.1 _ ?_).1
  intro wrote
  have ha := add_toNat (savedBase a) (16*j+k) (by omega)
  have he : savedBase a+BitVec.ofNat 64 (16*j)+BitVec.ofNat 64 k =
      savedBase a+BitVec.ofNat 64 (16*j+k) := by simp [BitVec.ofNat_add,BitVec.add_assoc]
  unfold CopyWrites ByteRange at wrote
  rw [he,ha] at wrote
  omega

theorem saved_stack_of_copied (live : IndentStack a c a.scratch count paid)
    (initialized : LevelPrefix c (savedBase a) count)
    (copies : ∀ i, i < count → levelIndent c (savedBase a) i = levelIndent c a.scratch i) :
    IndentStack a c (savedBase a) count paid := by
  rcases live with ⟨lower,cap,bound,_,zero,inc,sum,triangle⟩
  refine ⟨lower,cap,bound,initialized,by rw [copies 0 lower]; exact zero,?_,?_,triangle⟩
  · intro i j hij hj
    rw [copies i (by omega),copies j hj]
    exact inc i j hij hj
  · have same : (List.range count).map (levelIndent c (savedBase a)) =
        (List.range count).map (levelIndent c a.scratch) := by
      apply List.map_congr_left
      intro i hi
      exact copies i (List.mem_range.mp hi)
    rwa [same]

#print axioms copyModel_indent
#print axioms saved_stack_of_copied
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
