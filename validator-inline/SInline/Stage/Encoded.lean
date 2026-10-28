import SInline.Stage.Encoded.F00
import SInline.Stage.Encoded.F01
import SInline.Stage.Encoded.F02
import SInline.Stage.Encoded.F03
import SInline.Stage.Encoded.F04
import SInline.Stage.Encoded.F05
import SInline.Stage.Encoded.F06
import SInline.Stage.Encoded.F07
import SInline.Stage.Encoded.F08
import SInline.Stage.Encoded.F09
import SInline.Stage.Encoded.F10
import SInline.Stage.Encoded.F11
import SInline.Stage.Encoded.F12
import SInline.Stage.Encoded.F13
import SInline.Stage.Encoded.F14
import SInline.Stage.Encoded.F15
import SInline.Stage.Encoded.F16
import SInline.Stage.Encoded.F17

-- @ref LLP 0002.003#34-producers — bounded kernel checks instantiated from V2's proved staging.
namespace SInline.Stage
open Validator.Lower.FragmentV1.S4Homes
open Validator Showcase.FragmentV1 Lower.FragmentV1 Lower.FragmentV1Alloc
set_option maxRecDepth 1000000
set_option maxHeartbeats 0


def lexerCodeWords : List (BitVec 32) := lexerImage.words.take 8967

theorem lexerInstruction_chunks : lexerImage.intentions = lexerInstructionChunk00 ++ (lexerInstructionChunk01 ++ (lexerInstructionChunk02 ++ (lexerInstructionChunk03 ++ (lexerInstructionChunk04 ++ (lexerInstructionChunk05 ++ (lexerInstructionChunk06 ++ (lexerInstructionChunk07 ++ (lexerInstructionChunk08 ++ (lexerInstructionChunk09 ++ (lexerInstructionChunk10 ++ (lexerInstructionChunk11 ++ (lexerInstructionChunk12 ++ (lexerInstructionChunk13 ++ (lexerInstructionChunk14 ++ (lexerInstructionChunk15 ++ (lexerInstructionChunk16 ++ (lexerInstructionChunk17 ++ ([])))))))))))))))))) := by snapshot_rfl
theorem lexerWord_chunks : lexerCodeWords = lexerWordChunk00 ++ (lexerWordChunk01 ++ (lexerWordChunk02 ++ (lexerWordChunk03 ++ (lexerWordChunk04 ++ (lexerWordChunk05 ++ (lexerWordChunk06 ++ (lexerWordChunk07 ++ (lexerWordChunk08 ++ (lexerWordChunk09 ++ (lexerWordChunk10 ++ (lexerWordChunk11 ++ (lexerWordChunk12 ++ (lexerWordChunk13 ++ (lexerWordChunk14 ++ (lexerWordChunk15 ++ (lexerWordChunk16 ++ (lexerWordChunk17 ++ ([])))))))))))))))))) := by snapshot_rfl

theorem lexer_encoded : encodeInstructions lexerImage.intentions = .ok lexerCodeWords := by
  rw [lexerInstruction_chunks]
  rw [encodeInstructions_append_ok lexerEncoded00, encodeInstructions_append_ok lexerEncoded01, encodeInstructions_append_ok lexerEncoded02, encodeInstructions_append_ok lexerEncoded03, encodeInstructions_append_ok lexerEncoded04, encodeInstructions_append_ok lexerEncoded05, encodeInstructions_append_ok lexerEncoded06, encodeInstructions_append_ok lexerEncoded07, encodeInstructions_append_ok lexerEncoded08, encodeInstructions_append_ok lexerEncoded09, encodeInstructions_append_ok lexerEncoded10, encodeInstructions_append_ok lexerEncoded11, encodeInstructions_append_ok lexerEncoded12, encodeInstructions_append_ok lexerEncoded13, encodeInstructions_append_ok lexerEncoded14, encodeInstructions_append_ok lexerEncoded15, encodeInstructions_append_ok lexerEncoded16, encodeInstructions_append_ok lexerEncoded17, encodeInstructions]
  rw [lexerWord_chunks]
  rfl
#print axioms lexer_encoded
end SInline.Stage
