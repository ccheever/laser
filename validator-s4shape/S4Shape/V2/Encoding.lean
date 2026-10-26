import S4Shape.V2.Encoding.B00
import S4Shape.V2.Encoding.B01
import S4Shape.V2.Encoding.B02
import S4Shape.V2.Encoding.B03
import S4Shape.V2.Encoding.B04
import S4Shape.V2.Encoding.B05
import S4Shape.V2.Encoding.B06
import S4Shape.V2.Encoding.B07
import S4Shape.V2.Encoding.B08
import S4Shape.V2.Encoding.B09
import S4Shape.V2.Encoding.B10
import S4Shape.V2.Encoding.B11
import S4Shape.V2.Encoding.B12
import S4Shape.V2.Encoding.B13
import S4Shape.V2.Encoding.B14
import S4Shape.V2.Encoding.B15
import S4Shape.V2.Encoding.B16
import S4Shape.V2.Encoding.B17
import S4Shape.V2.Encoding.B18
import S4Shape.V2.Encoding.B19
import S4Shape.V2.Encoding.B20
import S4Shape.V2.Encoding.B21
import S4Shape.V2.Encoding.B22
import S4Shape.V2.Encoding.B23
import S4Shape.V2.Encoding.B24
import S4Shape.V2.Encoding.B25
import S4Shape.V2.Encoding.B26

-- @ref LLP 0002.003#34-producers — assemble exact code-word equality from bounded encoding proofs.
namespace S4Shape.V2
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc Encoding
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def shapeCodeWords : List (BitVec 32) := shapeImage.words.take 13750

theorem image_code_words : shapeImage.codeWords = 13750 := rfl

theorem intentions_chunks : shapeImage.intentions =
  instructions00 ++ (instructions01 ++ (instructions02 ++ (instructions03 ++ (instructions04 ++ (instructions05 ++ (instructions06 ++ (instructions07 ++ (instructions08 ++ (instructions09 ++ (instructions10 ++ (instructions11 ++ (instructions12 ++ (instructions13 ++ (instructions14 ++ (instructions15 ++ (instructions16 ++ (instructions17 ++ (instructions18 ++ (instructions19 ++ (instructions20 ++ (instructions21 ++ (instructions22 ++ (instructions23 ++ (instructions24 ++ (instructions25 ++ (instructions26 ++ [])))))))))))))))))))))))))) := by snapshot_rfl

theorem code_chunks : shapeCodeWords =
  words00 ++ (words01 ++ (words02 ++ (words03 ++ (words04 ++ (words05 ++ (words06 ++ (words07 ++ (words08 ++ (words09 ++ (words10 ++ (words11 ++ (words12 ++ (words13 ++ (words14 ++ (words15 ++ (words16 ++ (words17 ++ (words18 ++ (words19 ++ (words20 ++ (words21 ++ (words22 ++ (words23 ++ (words24 ++ (words25 ++ (words26 ++ [])))))))))))))))))))))))))) := by snapshot_rfl

theorem shape_encoded : encodeInstructions shapeImage.intentions = .ok shapeCodeWords := by
  rw [intentions_chunks]
  rw [encodeInstructions_append_ok encoded00,
    encodeInstructions_append_ok encoded01,
    encodeInstructions_append_ok encoded02,
    encodeInstructions_append_ok encoded03,
    encodeInstructions_append_ok encoded04,
    encodeInstructions_append_ok encoded05,
    encodeInstructions_append_ok encoded06,
    encodeInstructions_append_ok encoded07,
    encodeInstructions_append_ok encoded08,
    encodeInstructions_append_ok encoded09,
    encodeInstructions_append_ok encoded10,
    encodeInstructions_append_ok encoded11,
    encodeInstructions_append_ok encoded12,
    encodeInstructions_append_ok encoded13,
    encodeInstructions_append_ok encoded14,
    encodeInstructions_append_ok encoded15,
    encodeInstructions_append_ok encoded16,
    encodeInstructions_append_ok encoded17,
    encodeInstructions_append_ok encoded18,
    encodeInstructions_append_ok encoded19,
    encodeInstructions_append_ok encoded20,
    encodeInstructions_append_ok encoded21,
    encodeInstructions_append_ok encoded22,
    encodeInstructions_append_ok encoded23,
    encodeInstructions_append_ok encoded24,
    encodeInstructions_append_ok encoded25,
    encodeInstructions_append_ok encoded26,encodeInstructions]
  rw [code_chunks]
  rfl

#print axioms shape_encoded
end S4Shape.V2
