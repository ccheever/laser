import SDscan.Split.InlineIdent.Scalar.Slots

/-! [inferred] Aligned private words admit ordinary read-after-write equations.
-- @ref LLP 0002.003#34-producers — keep byte-level alias reasoning out of scalar trace normalization.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem private_read_write (memory : Mem) (base writeOffset readOffset value : Addr)
    (nowrap : base.toNat+25904 ≤ 2^64)
    (writeAligned : writeOffset.toNat%8 = 0) (readAligned : readOffset.toNat%8 = 0)
    (writeBound : writeOffset.toNat+8 ≤ 25904) (readBound : readOffset.toNat+8 ≤ 25904) :
    (memory.writeLE (base+writeOffset) 8 value).readLE (base+readOffset) 8 =
      if writeOffset = readOffset then value else memory.readLE (base+readOffset) 8 := by
  by_cases same : writeOffset = readOffset
  · subst readOffset
    simp only [↓reduceIte]
    exact readLE_writeLE memory _ 8 value (by decide)
  · rw [if_neg same]
    apply readLE_writeLE_frame
    have different : readOffset.toNat ≠ writeOffset.toNat := by
      intro equal
      exact same (BitVec.eq_of_toNat_eq equal.symm)
    simpa only [BitVec.ofNat_toNat,BitVec.setWidth_eq] using
      relative_word_disjoint base readOffset.toNat writeOffset.toNat nowrap readAligned writeAligned
        readBound writeBound different

#print axioms private_read_write
end SDscan.Split.InlineIdent
