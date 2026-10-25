import Validator.Lower.FragmentV1Alloc.Encoded.F00
import Validator.Lower.FragmentV1Alloc.Encoded.F01
import Validator.Lower.FragmentV1Alloc.Encoded.F02
import Validator.Lower.FragmentV1Alloc.Encoded.F03
import Validator.Lower.FragmentV1Alloc.Encoded.F04
import Validator.Lower.FragmentV1Alloc.Encoded.F05
import Validator.Lower.FragmentV1Alloc.Encoded.F06
import Validator.Lower.FragmentV1Alloc.Encoded.F07
import Validator.Lower.FragmentV1Alloc.Encoded.F08
import Validator.Lower.FragmentV1Alloc.Encoded.F09
import Validator.Lower.FragmentV1Alloc.Encoded.F10
import Validator.Lower.FragmentV1Alloc.Encoded.F11
import Validator.Lower.FragmentV1Alloc.Encoded.F12
import Validator.Lower.FragmentV1Alloc.Encoded.F13
import Validator.Lower.FragmentV1Alloc.Encoded.F14
import Validator.Lower.FragmentV1Alloc.Encoded.F15
import Validator.Lower.FragmentV1Alloc.Encoded.F16
import Validator.Lower.FragmentV1Alloc.Encoded.F17
import Validator.Lower.FragmentV1Alloc.Encoded.F18
import Validator.Lower.FragmentV1Alloc.Encoded.F19
import Validator.Lower.FragmentV1Alloc.Encoded.F20
import Validator.Lower.FragmentV1Alloc.Encoded.F21
import Validator.Lower.FragmentV1Alloc.Encoded.F22
import Validator.Lower.FragmentV1Alloc.Encoded.F23
import Validator.Lower.FragmentV1Alloc.Encoded.F24
import Validator.Lower.FragmentV1Alloc.Encoded.F25
import Validator.Lower.FragmentV1Alloc.Encoded.F26
import Validator.Lower.FragmentV1Alloc.Encoded.F27
import Validator.Lower.FragmentV1Alloc.Encoded.F28
import Validator.Lower.FragmentV1Alloc.Encoded.F29
import Validator.Lower.FragmentV1Alloc.Encoded.F30
import Validator.Lower.FragmentV1Alloc.Encoded.F31
import Validator.Lower.FragmentV1Alloc.Encoded.F32
import Validator.Lower.FragmentV1Alloc.Encoded.F33
import Validator.Lower.FragmentV1Alloc.Encoded.F34

-- @ref LLP 0002.003#34-producers — compose kernel-checked encoding blocks.
namespace Validator.Lower.FragmentV1Alloc
open Showcase.FragmentV1 Lower.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerCodeWords : List (BitVec 32) := lexerImage.words.take 17707

theorem lexerInstruction_chunks : lexerImage.intentions =
  lexerInstructionChunk00 ++ (lexerInstructionChunk01 ++ (lexerInstructionChunk02 ++ (lexerInstructionChunk03 ++ (lexerInstructionChunk04 ++ (lexerInstructionChunk05 ++ (lexerInstructionChunk06 ++ (lexerInstructionChunk07 ++ (lexerInstructionChunk08 ++ (lexerInstructionChunk09 ++ (lexerInstructionChunk10 ++ (lexerInstructionChunk11 ++ (lexerInstructionChunk12 ++ (lexerInstructionChunk13 ++ (lexerInstructionChunk14 ++ (lexerInstructionChunk15 ++ (lexerInstructionChunk16 ++ (lexerInstructionChunk17 ++ (lexerInstructionChunk18 ++ (lexerInstructionChunk19 ++ (lexerInstructionChunk20 ++ (lexerInstructionChunk21 ++ (lexerInstructionChunk22 ++ (lexerInstructionChunk23 ++ (lexerInstructionChunk24 ++ (lexerInstructionChunk25 ++ (lexerInstructionChunk26 ++ (lexerInstructionChunk27 ++ (lexerInstructionChunk28 ++ (lexerInstructionChunk29 ++ (lexerInstructionChunk30 ++ (lexerInstructionChunk31 ++ (lexerInstructionChunk32 ++ (lexerInstructionChunk33 ++ (lexerInstructionChunk34 ++ ([]))))))))))))))))))))))))))))))))))) := by
  snapshot_rfl

theorem lexerWord_chunks : lexerCodeWords =
  lexerWordChunk00 ++ (lexerWordChunk01 ++ (lexerWordChunk02 ++ (lexerWordChunk03 ++ (lexerWordChunk04 ++ (lexerWordChunk05 ++ (lexerWordChunk06 ++ (lexerWordChunk07 ++ (lexerWordChunk08 ++ (lexerWordChunk09 ++ (lexerWordChunk10 ++ (lexerWordChunk11 ++ (lexerWordChunk12 ++ (lexerWordChunk13 ++ (lexerWordChunk14 ++ (lexerWordChunk15 ++ (lexerWordChunk16 ++ (lexerWordChunk17 ++ (lexerWordChunk18 ++ (lexerWordChunk19 ++ (lexerWordChunk20 ++ (lexerWordChunk21 ++ (lexerWordChunk22 ++ (lexerWordChunk23 ++ (lexerWordChunk24 ++ (lexerWordChunk25 ++ (lexerWordChunk26 ++ (lexerWordChunk27 ++ (lexerWordChunk28 ++ (lexerWordChunk29 ++ (lexerWordChunk30 ++ (lexerWordChunk31 ++ (lexerWordChunk32 ++ (lexerWordChunk33 ++ (lexerWordChunk34 ++ ([]))))))))))))))))))))))))))))))))))) := by
  snapshot_rfl

theorem lexer_encoded : encodeInstructions lexerImage.intentions = .ok lexerCodeWords := by
  rewrite [lexerInstruction_chunks]
  rewrite [encodeInstructions_append_ok lexerEncoded00,
    encodeInstructions_append_ok lexerEncoded01,
    encodeInstructions_append_ok lexerEncoded02,
    encodeInstructions_append_ok lexerEncoded03,
    encodeInstructions_append_ok lexerEncoded04,
    encodeInstructions_append_ok lexerEncoded05,
    encodeInstructions_append_ok lexerEncoded06,
    encodeInstructions_append_ok lexerEncoded07,
    encodeInstructions_append_ok lexerEncoded08,
    encodeInstructions_append_ok lexerEncoded09,
    encodeInstructions_append_ok lexerEncoded10,
    encodeInstructions_append_ok lexerEncoded11,
    encodeInstructions_append_ok lexerEncoded12,
    encodeInstructions_append_ok lexerEncoded13,
    encodeInstructions_append_ok lexerEncoded14,
    encodeInstructions_append_ok lexerEncoded15,
    encodeInstructions_append_ok lexerEncoded16,
    encodeInstructions_append_ok lexerEncoded17,
    encodeInstructions_append_ok lexerEncoded18,
    encodeInstructions_append_ok lexerEncoded19,
    encodeInstructions_append_ok lexerEncoded20,
    encodeInstructions_append_ok lexerEncoded21,
    encodeInstructions_append_ok lexerEncoded22,
    encodeInstructions_append_ok lexerEncoded23,
    encodeInstructions_append_ok lexerEncoded24,
    encodeInstructions_append_ok lexerEncoded25,
    encodeInstructions_append_ok lexerEncoded26,
    encodeInstructions_append_ok lexerEncoded27,
    encodeInstructions_append_ok lexerEncoded28,
    encodeInstructions_append_ok lexerEncoded29,
    encodeInstructions_append_ok lexerEncoded30,
    encodeInstructions_append_ok lexerEncoded31,
    encodeInstructions_append_ok lexerEncoded32,
    encodeInstructions_append_ok lexerEncoded33,
    encodeInstructions_append_ok lexerEncoded34, encodeInstructions]
  rewrite [lexerWord_chunks]
  rfl

#print axioms lexer_encoded
end Validator.Lower.FragmentV1Alloc
