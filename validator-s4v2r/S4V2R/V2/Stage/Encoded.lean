import S4V2R.V2.Stage.Encoded.F00
import S4V2R.V2.Stage.Encoded.F01
import S4V2R.V2.Stage.Encoded.F02
import S4V2R.V2.Stage.Encoded.F03
import S4V2R.V2.Stage.Encoded.F04
import S4V2R.V2.Stage.Encoded.F05
import S4V2R.V2.Stage.Encoded.F06
import S4V2R.V2.Stage.Encoded.F07
import S4V2R.V2.Stage.Encoded.F08
import S4V2R.V2.Stage.Encoded.F09
import S4V2R.V2.Stage.Encoded.F10
import S4V2R.V2.Stage.Encoded.F11
import S4V2R.V2.Stage.Encoded.F12
import S4V2R.V2.Stage.Encoded.F13
import S4V2R.V2.Stage.Encoded.F14
import S4V2R.V2.Stage.Encoded.F15
import S4V2R.V2.Stage.Encoded.F16

-- @ref LLP 0002.003#34-producers — staged checks on the literal V2 candidate.
namespace S4V2R.V2.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0

def lexerCodeWords : List (BitVec 32) := lexerImage.words.take 8246
theorem lexerInstruction_chunks : lexerImage.intentions =
  lexerInstructionChunk00 ++ (lexerInstructionChunk01 ++ (lexerInstructionChunk02 ++ (lexerInstructionChunk03 ++ (lexerInstructionChunk04 ++ (lexerInstructionChunk05 ++ (lexerInstructionChunk06 ++ (lexerInstructionChunk07 ++ (lexerInstructionChunk08 ++ (lexerInstructionChunk09 ++ (lexerInstructionChunk10 ++ (lexerInstructionChunk11 ++ (lexerInstructionChunk12 ++ (lexerInstructionChunk13 ++ (lexerInstructionChunk14 ++ (lexerInstructionChunk15 ++ (lexerInstructionChunk16 ++ (([])))))))))))))))))) := by snapshot_rfl
theorem lexerWord_chunks : lexerCodeWords =
  lexerWordChunk00 ++ (lexerWordChunk01 ++ (lexerWordChunk02 ++ (lexerWordChunk03 ++ (lexerWordChunk04 ++ (lexerWordChunk05 ++ (lexerWordChunk06 ++ (lexerWordChunk07 ++ (lexerWordChunk08 ++ (lexerWordChunk09 ++ (lexerWordChunk10 ++ (lexerWordChunk11 ++ (lexerWordChunk12 ++ (lexerWordChunk13 ++ (lexerWordChunk14 ++ (lexerWordChunk15 ++ (lexerWordChunk16 ++ (([])))))))))))))))))) := by snapshot_rfl
theorem lexer_encoded : encodeInstructions lexerImage.intentions = .ok lexerCodeWords := by
  rw [lexerInstruction_chunks]
  rw [encodeInstructions_append_ok lexerEncoded00, encodeInstructions_append_ok lexerEncoded01, encodeInstructions_append_ok lexerEncoded02, encodeInstructions_append_ok lexerEncoded03, encodeInstructions_append_ok lexerEncoded04, encodeInstructions_append_ok lexerEncoded05, encodeInstructions_append_ok lexerEncoded06, encodeInstructions_append_ok lexerEncoded07, encodeInstructions_append_ok lexerEncoded08, encodeInstructions_append_ok lexerEncoded09, encodeInstructions_append_ok lexerEncoded10, encodeInstructions_append_ok lexerEncoded11, encodeInstructions_append_ok lexerEncoded12, encodeInstructions_append_ok lexerEncoded13, encodeInstructions_append_ok lexerEncoded14, encodeInstructions_append_ok lexerEncoded15, encodeInstructions_append_ok lexerEncoded16, encodeInstructions]
  rw [lexerWord_chunks]
  rfl
#print axioms lexer_encoded
end S4V2R.V2.Stage
