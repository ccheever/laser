import S4Homes.R1.Encoded.F00
import S4Homes.R1.Encoded.F01
import S4Homes.R1.Encoded.F02
import S4Homes.R1.Encoded.F03
import S4Homes.R1.Encoded.F04
import S4Homes.R1.Encoded.F05
import S4Homes.R1.Encoded.F06
import S4Homes.R1.Encoded.F07
import S4Homes.R1.Encoded.F08
import S4Homes.R1.Encoded.F09
import S4Homes.R1.Encoded.F10
import S4Homes.R1.Encoded.F11
import S4Homes.R1.Encoded.F12
import S4Homes.R1.Encoded.F13
import S4Homes.R1.Encoded.F14
import S4Homes.R1.Encoded.F15
import S4Homes.R1.Encoded.F16
import S4Homes.R1.Encoded.F17
import S4Homes.R1.Encoded.F18
import S4Homes.R1.Encoded.F19
import S4Homes.R1.Encoded.F20
import S4Homes.R1.Encoded.F21
import S4Homes.R1.Encoded.F22

-- @ref LLP 0002.003#34-producers — compose kernel-checked encoding blocks.
namespace Validator.Lower.FragmentV1.S4Homes.R1
open Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerCodeWords : List (BitVec 32) := lexerImage.words.take 11464

theorem lexerInstruction_chunks : lexerImage.intentions =
  lexerInstructionChunk00 ++ (lexerInstructionChunk01 ++ (lexerInstructionChunk02 ++ (lexerInstructionChunk03 ++ (lexerInstructionChunk04 ++ (lexerInstructionChunk05 ++ (lexerInstructionChunk06 ++ (lexerInstructionChunk07 ++ (lexerInstructionChunk08 ++ (lexerInstructionChunk09 ++ (lexerInstructionChunk10 ++ (lexerInstructionChunk11 ++ (lexerInstructionChunk12 ++ (lexerInstructionChunk13 ++ (lexerInstructionChunk14 ++ (lexerInstructionChunk15 ++ (lexerInstructionChunk16 ++ (lexerInstructionChunk17 ++ (lexerInstructionChunk18 ++ (lexerInstructionChunk19 ++ (lexerInstructionChunk20 ++ (lexerInstructionChunk21 ++ (lexerInstructionChunk22 ++ ([]))))))))))))))))))))))) := by
  snapshot_rfl

theorem lexerWord_chunks : lexerCodeWords =
  lexerWordChunk00 ++ (lexerWordChunk01 ++ (lexerWordChunk02 ++ (lexerWordChunk03 ++ (lexerWordChunk04 ++ (lexerWordChunk05 ++ (lexerWordChunk06 ++ (lexerWordChunk07 ++ (lexerWordChunk08 ++ (lexerWordChunk09 ++ (lexerWordChunk10 ++ (lexerWordChunk11 ++ (lexerWordChunk12 ++ (lexerWordChunk13 ++ (lexerWordChunk14 ++ (lexerWordChunk15 ++ (lexerWordChunk16 ++ (lexerWordChunk17 ++ (lexerWordChunk18 ++ (lexerWordChunk19 ++ (lexerWordChunk20 ++ (lexerWordChunk21 ++ (lexerWordChunk22 ++ ([]))))))))))))))))))))))) := by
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
    encodeInstructions_append_ok lexerEncoded22, encodeInstructions]
  rewrite [lexerWord_chunks]
  rfl

#print axioms lexer_encoded
end Validator.Lower.FragmentV1.S4Homes.R1
