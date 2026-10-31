import JsonSpec.Spec

/-! [observed] Kernel-checked profile examples; no native decision axiom.
-- @ref LLP 0002.003.002#3-decisions — J4: sanity checks before program proofs.
-/
namespace JsonSpec

set_option maxRecDepth 100000
set_option maxHeartbeats 20000000

theorem trailingComma : parse "[1,]".toUTF8 = none := by decide +kernel
theorem unknownEscape : parse "\"\\q\"".toUTF8 = none := by decide +kernel
theorem leadingZero : parse "01".toUTF8 = none := by decide +kernel
theorem twoDocuments : parse "{}{}".toUTF8 = none := by decide +kernel
theorem nonJsonWhitespace : parse "[1,\u000b2]".toUTF8 = none := by decide +kernel

theorem surrogatePairScalar : surrogateScalar 0xd83d 0xde03 = 0x1f603 := by decide +kernel

theorem surrogatePair :
    parse "\"\\ud83d\\ude03\"".toUTF8 = some [.string [0xf0, 0x9f, 0x98, 0x83]] := by decide +kernel

theorem unmatchedHigh : parse "\"\\ud800\"".toUTF8 = none := by decide +kernel
theorem unmatchedLow : parse "\"\\udfff\"".toUTF8 = none := by decide +kernel
theorem escapedNull : parse "\"\\u0000\"".toUTF8 = some [.string [0]] := by decide +kernel

theorem duplicateKeys : parse "{\"x\":1,\"x\":2}".toUTF8 = some
    [.objectOpen, .string [120], .number 5 6 .signed,
     .string [120], .number 11 12 .signed, .objectClose] := by decide +kernel

theorem whitespaceSpans : parse " \n[ 1.0 , true ]\t".toUTF8 = some
    [.arrayOpen, .number 4 7 .decimal, .trueValue, .arrayClose] := by decide +kernel

theorem unsignedBoundary : parse "9223372036854775808".toUTF8 =
    some [.number 0 19 .unsigned] := by decide +kernel

theorem integerOverflow : parse "18446744073709551616".toUTF8 = none := by decide +kernel
theorem negativeIntegerOverflow : parse "-9223372036854775809".toUTF8 = none := by decide +kernel
theorem decimalOverflow : parse "1.7976931348623159e308".toUTF8 = none := by decide +kernel

theorem decimalUnderflow : parse "1e-9999999999999999999999999".toUTF8 =
    some [.number 0 28 .decimal] := by decide +kernel

theorem tooDeepPrefix (d n i : Nat) (tail : Bytes) :
    value n d ⟨List.replicate (d + 1) 91 ++ tail, i⟩ = none := by
  induction d generalizing i with
  | zero => simp [value, ws, skipSpace, whitespace, List.replicate_succ]
  | succ d ih =>
    have h := ih (i + 1)
    simp only [List.replicate_succ, List.cons_append] at h
    simp [value, ws, skipSpace, whitespace, byte, separated, List.replicate_succ, h]

theorem parse_eq_none_of_value (b : ByteArray)
    (h : value b.size maxDepth ⟨b.data.toList, 0⟩ = none) : parse b = none := by
  simp [parse, h]

def nestedArray (n : Nat) : ByteArray :=
  ⟨(List.replicate n (91 : UInt8) ++ [48] ++ List.replicate n 93).toArray⟩

theorem depth1025 : parse (nestedArray 1025) = none := by
  apply parse_eq_none_of_value
  have h := tooDeepPrefix 1024 (nestedArray 1025).size 0 ([48] ++ List.replicate 1025 93)
  simpa only [maxDepth, nestedArray, List.toList_toArray,
    List.append_assoc] using h

def nestedEmptyArray (n : Nat) : ByteArray :=
  ⟨(List.replicate n (91 : UInt8) ++ List.replicate n 93).toArray⟩

theorem emptyDepth1025 : parse (nestedEmptyArray 1025) = none := by
  apply parse_eq_none_of_value
  have h := tooDeepPrefix 1024 (nestedEmptyArray 1025).size 0 (List.replicate 1025 93)
  simpa only [maxDepth, nestedEmptyArray, List.toList_toArray] using h

theorem tooLarge (b : ByteArray) (h : maxBytes < b.size) : parse b = none := by
  simp [parse, h]

#print axioms parse
#print axioms parse_iff
#print axioms deterministic
#print axioms trailingComma
#print axioms unknownEscape
#print axioms leadingZero
#print axioms twoDocuments
#print axioms nonJsonWhitespace
#print axioms surrogatePairScalar
#print axioms surrogatePair
#print axioms unmatchedHigh
#print axioms unmatchedLow
#print axioms escapedNull
#print axioms duplicateKeys
#print axioms whitespaceSpans
#print axioms unsignedBoundary
#print axioms integerOverflow
#print axioms negativeIntegerOverflow
#print axioms decimalOverflow
#print axioms decimalUnderflow
#print axioms tooDeepPrefix
#print axioms parse_eq_none_of_value
#print axioms depth1025
#print axioms emptyDepth1025
#print axioms tooLarge

end JsonSpec
