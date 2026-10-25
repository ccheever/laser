import Validator.Showcase.LexerLeaf.Simple.DeclarationSpec
import Validator.Showcase.FragmentV1Rules.ByteList
import Lean.Meta.Tactic.Simp.BuiltinSimprocs.String

/-!
[inferred] The finite keyword comparison agrees with the contract's byte slices.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — exact keyword meaning.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
variable {a : EntryInput} {m : Mem} {start finish : Nat}

def keywordCode (a : EntryInput) (m : Mem) (start finish : Nat) : Bool :=
  ((finish-start == 9) && (byteAt a m (start+0) == 99) && (byteAt a m (start+1) == 111) && (byteAt a m (start+2) == 109) && (byteAt a m (start+3) == 112) && (byteAt a m (start+4) == 111) && (byteAt a m (start+5) == 110) && (byteAt a m (start+6) == 101) && (byteAt a m (start+7) == 110) && (byteAt a m (start+8) == 116)) ||
  ((finish-start == 4) && (byteAt a m (start+0) == 102) && (byteAt a m (start+1) == 111) && (byteAt a m (start+2) == 110) && (byteAt a m (start+3) == 116)) ||
  ((finish-start == 5) && (byteAt a m (start+0) == 115) && (byteAt a m (start+1) == 104) && (byteAt a m (start+2) == 97) && (byteAt a m (start+3) == 112) && (byteAt a m (start+4) == 101)) ||
  ((finish-start == 5) && (byteAt a m (start+0) == 115) && (byteAt a m (start+1) == 116) && (byteAt a m (start+2) == 121) && (byteAt a m (start+3) == 108) && (byteAt a m (start+4) == 101)) ||
  ((finish-start == 2) && (byteAt a m (start+0) == 102) && (byteAt a m (start+1) == 110)) ||
  ((finish-start == 4) && (byteAt a m (start+0) == 116) && (byteAt a m (start+1) == 101) && (byteAt a m (start+2) == 115) && (byteAt a m (start+3) == 116))

theorem keyword_words :
    [ascii "component",ascii "font",ascii "shape",ascii "style",ascii "fn",ascii "test"] =
      [[99,111,109,112,111,110,101,110,116],[102,111,110,116],[115,104,97,112,101],[115,116,121,108,101],[102,110],[116,101,115,116]] := by
  simp [ascii,String.toUTF8_eq_toByteArray,← String.utf8Encode_toList,List.utf8Encode,String.utf8EncodeChar,Hoare.byteList_eq]

theorem keyword_code_iff : keywordCode a m start finish = true ↔
    slice a m start finish ∈ [ascii "component",ascii "font",ascii "shape",ascii "style",ascii "fn",ascii "test"] := by
  by_cases h9 : finish-start = 9
  · simp [keywordCode,slice,h9,keyword_words,List.range_succ,Bool.or_eq_true,Bool.and_eq_true,and_assoc]
  · by_cases h4 : finish-start = 4
    · simp [keywordCode,slice,h4,keyword_words,List.range_succ,Bool.or_eq_true,Bool.and_eq_true,and_assoc]
    · by_cases h5 : finish-start = 5
      · simp [keywordCode,slice,h5,keyword_words,List.range_succ,Bool.or_eq_true,Bool.and_eq_true,and_assoc]
      · by_cases h2 : finish-start = 2
        · simp [keywordCode,slice,h2,keyword_words,List.range_succ,Bool.or_eq_true,Bool.and_eq_true,and_assoc]
        · have notMember : slice a m start finish ∉
              [ascii "component",ascii "font",ascii "shape",ascii "style",ascii "fn",ascii "test"] := by
            intro hm
            rw [keyword_words] at hm
            simp only [List.mem_cons,List.mem_nil_iff,or_false] at hm
            rcases hm with he | he | he | he | he | he <;>
              have hlen := congrArg List.length he <;>
              simp only [slice,List.length_map,List.length_range,List.length_cons,List.length_nil] at hlen <;> omega
          simp [keywordCode,h9,h4,h5,h2,notMember]

end Validator.Showcase.FragmentV1.Lexer.Simple
