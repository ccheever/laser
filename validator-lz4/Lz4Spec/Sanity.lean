import Lz4Spec.Spec

/-! [observed] Kernel-checked examples on both sides of the strict profile's
boundaries. Functional equality specifies every accepted output byte. -/
namespace Lz4Spec
set_option maxRecDepth 100000
set_option maxHeartbeats 20000000

def bytes (xs : List UInt8) : ByteArray := ⟨xs.toArray⟩

theorem offsetZero :
    decode (bytes [0x14, 120, 0, 0, 0x50, 97, 98, 99, 100, 101]) 14 = none := by decide +kernel

theorem offsetPastHistory :
    decode (bytes [0x14, 120, 2, 0, 0x50, 97, 98, 99, 100, 101]) 14 = none := by decide +kernel

theorem offsetAtHistory :
    decode (bytes [0x34, 97, 98, 99, 3, 0, 0x50, 118, 119, 120, 121, 122]) 16 =
      some "abcabcabcabvwxyz".toUTF8 := by decide +kernel

theorem offsetOneLengthEight :
    matchBytes "x".toUTF8 1 8 = "xxxxxxxx".toUTF8 := by decide +kernel

theorem offsetOneBlock :
    decode (bytes [0x14, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 14 =
      some "xxxxxxxxxabcde".toUTF8 := by decide +kernel

theorem offsetThreeOverlap :
    matchBytes "abc".toUTF8 3 8 = "abcabcab".toUTF8 := by decide +kernel

theorem fourFinalLiterals :
    decode (bytes [0x14, 120, 1, 0, 0x40, 97, 98, 99, 100]) 13 = none := by decide +kernel

theorem fiveFinalLiterals :
    decode (bytes [0x14, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 14 =
      some "xxxxxxxxxabcde".toUTF8 := by decide +kernel

-- [observed] The nineteen-byte match satisfies the twelve-byte rule even with
-- four final literals. Spare capacity cannot waive the five-literal rule.
theorem fourFinalLiteralsCapacity24 :
    decode (bytes [0x1f, 120, 1, 0, 0, 0x40, 97, 98, 99, 100]) 24 = none := by decide +kernel

theorem fourFinalLiteralsCapacity25 :
    decode (bytes [0x1f, 120, 1, 0, 0, 0x40, 97, 98, 99, 100]) 25 = none := by decide +kernel

theorem fourFinalLiteralsCapacity100 :
    decode (bytes [0x1f, 120, 1, 0, 0, 0x40, 97, 98, 99, 100]) 100 = none := by decide +kernel

theorem fiveFinalLiteralsCapacity25 :
    decode (bytes [0x1f, 120, 1, 0, 0, 0x50, 97, 98, 99, 100, 101]) 25 =
      some (bytes (List.replicate 20 120 ++ [97, 98, 99, 100, 101])) := by decide +kernel

theorem fiveFinalLiteralsCapacity100 :
    decode (bytes [0x1f, 120, 1, 0, 0, 0x50, 97, 98, 99, 100, 101]) 100 =
      some (bytes (List.replicate 20 120 ++ [97, 98, 99, 100, 101])) := by decide +kernel

theorem lastMatchDistanceEleven :
    decode (bytes [0x12, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 100 = none := by decide +kernel

theorem lastMatchDistanceTwelve :
    decode (bytes [0x13, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 13 =
      some "xxxxxxxxabcde".toUTF8 := by decide +kernel

theorem minimumMatchLength :
    decode (bytes [0x10, 120, 1, 0, 0x80, 97, 98, 99, 100, 101, 102, 103, 104]) 13 =
      some "xxxxxabcdefgh".toUTF8 := by decide +kernel

theorem truncatedLiteralExtension : decode (bytes [0xf0]) 100 = none := by decide +kernel
theorem unterminatedContinuation : decode (bytes [0xf0, 255]) 1000 = none := by decide +kernel
theorem truncatedMatchExtension : decode (bytes [0x1f, 120, 1, 0]) 100 = none := by decide +kernel

theorem literalExtensionZero :
    decode (bytes ([0xf0, 0] ++ List.replicate 15 120)) 15 =
      some (bytes (List.replicate 15 120)) := by decide +kernel

theorem literalContinuation :
    decode (bytes ([0xf0, 255, 10] ++ List.replicate 280 120)) 280 =
      some (bytes (List.replicate 280 120)) := by decide +kernel

theorem matchExtensionZero :
    decode (bytes [0x1f, 120, 1, 0, 0, 0x50, 97, 98, 99, 100, 101]) 25 =
      some (bytes (List.replicate 20 120 ++ [97, 98, 99, 100, 101])) := by decide +kernel

theorem endingInMatch : decode (bytes [0x14, 120, 1, 0]) 14 = none := by decide +kernel
theorem incompleteOffset : decode (bytes [0x10, 120, 1]) 14 = none := by decide +kernel
theorem literalPastInput : decode (bytes [0x20, 120]) 14 = none := by decide +kernel

theorem exactCapacity : decode (bytes [0x50, 104, 101, 108, 108, 111]) 5 =
    some "hello".toUTF8 := by decide +kernel

theorem capacityOneShort : decode (bytes [0x50, 104, 101, 108, 108, 111]) 4 = none := by decide +kernel
theorem matchCapacityOneShort :
    decode (bytes [0x14, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 13 = none := by decide +kernel

theorem emptyCompressed : decode ByteArray.empty 100 = none := by decide +kernel
theorem emptyCompressedZeroCap : decode ByteArray.empty 0 = none := by decide +kernel
theorem canonicalEmpty : decode (bytes [0]) 1 = some ByteArray.empty := by decide +kernel
theorem zeroCapacity : decode (bytes [0]) 0 = some ByteArray.empty := by decide +kernel
theorem nonemptyZeroCapacity : decode (bytes [0x10, 120]) 0 = none := by decide +kernel
theorem finalLowNibbleIgnored : decode (bytes [15]) 1 = some ByteArray.empty := by decide +kernel
theorem noncanonicalZeroCapacity : decode (bytes [15]) 0 = none := by decide +kernel

theorem rawReferenceZeroWitness :
    decode (bytes [0x14, 0, 0, 0, 0x50, 97, 98, 99, 100, 101]) 14 = none := by decide +kernel

theorem rawReferenceEndWitness :
    decode (bytes [0x10, 0, 1, 0, 0x50, 97, 98, 99, 100, 101]) 74 = none := by decide +kernel

theorem capacityAtLimit : decode (bytes [0]) maxBytes = some ByteArray.empty := by decide +kernel
theorem capacityAboveLimit : decode (bytes [0]) (maxBytes + 1) = none := by decide +kernel

theorem inputAboveLimit (b : ByteArray) (h : maxBytes < b.size) (cap : Nat) :
    decode b cap = none := by simp [decode, h]

theorem capAboveLimit (b : ByteArray) (cap : Nat) (h : maxBytes < cap) :
    decode b cap = none := by simp [decode, h]

theorem deterministic (b : ByteArray) (cap : Nat) (x y : ByteArray)
    (hx : decode b cap = some x) (hy : decode b cap = some y) : x = y := by
  rw [hx] at hy
  exact Option.some.inj hy

theorem capacityBound (b : ByteArray) (cap : Nat) (out : ByteArray)
    (h : decode b cap = some out) : out.size ≤ cap := by
  unfold decode at h
  split at h
  · contradiction
  · split at h
    · split at h
      · simp only [Option.some.injEq] at h
        subst out
        simp
      · contradiction
    · cases hs : sequences b cap 0 ByteArray.empty none with
      | none => simp [hs] at h
      | some result =>
        rw [hs] at h
        change (if result.size ≤ cap then some result else none) = some out at h
        split at h
        · simp only [Option.some.injEq] at h
          subst out
          assumption
        · contradiction

theorem successfulInputBound (b : ByteArray) (cap : Nat) (out : ByteArray)
    (h : decode b cap = some out) : b.size ≤ maxBytes := by
  by_cases within : b.size ≤ maxBytes
  · exact within
  · have refused := inputAboveLimit b (by omega) cap
    rw [refused] at h
    contradiction

theorem successfulCapBound (b : ByteArray) (cap : Nat) (out : ByteArray)
    (h : decode b cap = some out) : cap ≤ maxBytes := by
  by_cases within : cap ≤ maxBytes
  · exact within
  · have refused := capAboveLimit b cap (by omega)
    rw [refused] at h
    contradiction

theorem capacityJustInsideLimit :
    decode (bytes [0]) (maxBytes - 1) = some ByteArray.empty := by decide +kernel

theorem shortAllLiteral : decode (bytes [0x10, 120]) 1 = some "x".toUTF8 := by decide +kernel
theorem fourAllLiteral : decode (bytes [0x40, 97, 98, 99, 100]) 4 = some "abcd".toUTF8 := by decide +kernel

theorem literalNibbleFourteen :
    decode (bytes (0xe0 :: List.replicate 14 120)) 14 =
      some (bytes (List.replicate 14 120)) := by decide +kernel

theorem literalMissingExtensionZero :
    decode (bytes (0xf0 :: List.replicate 15 120)) 15 = none := by decide +kernel

theorem matchNibbleFourteen :
    decode (bytes [0x1e, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 24 =
      some (bytes (List.replicate 19 120 ++ [97, 98, 99, 100, 101])) := by decide +kernel

theorem matchMissingExtensionZero :
    decode (bytes [0x1f, 120, 1, 0, 0x50, 97, 98, 99, 100, 101]) 25 = none := by decide +kernel

theorem offsetHighByteMatters :
    decode (bytes [0x34, 97, 98, 99, 0, 1, 0x50, 118, 119, 120, 121, 122]) 16 = none := by decide +kernel

theorem trailingInput : decode (bytes [0x50, 104, 101, 108, 108, 111, 0]) 5 = none := by decide +kernel

end Lz4Spec
