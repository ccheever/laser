import S4Shape.Functions
import Validator.Showcase.LexerLeaf.Scanners.IdentPrep

-- @ref LLP 0002.003#118-s4-the-route — pin every entry of both 256-byte tables to frozen predicates.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
open Showcase.FragmentV1.Lexer.Scanners
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000

def classBytes : List Byte := (List.range 256).map fun n => if wordByte n then 1 else 0
def letterBytes : List Byte := (List.range 256).map fun n => if letterByte n then 1 else 0

def classPool : Constant := ⟨"$shapeClassTable", classBytes, 1⟩
def letterPool : Constant := ⟨"$shapeLetterTable", letterBytes, 1⟩

theorem tables_exact : shapeProgram.constants = lexerS3.constants ++ [classPool,letterPool] := by
  snapshot_rfl

theorem class_length : classBytes.length = 256 := by simp [classBytes]
theorem letter_length : letterBytes.length = 256 := by simp [letterBytes]

theorem class_lookup (n : Nat) (bound : n < 256) :
    classBytes[n]? = some (if wordByte n then (1 : Byte) else 0) := by
  simp [classBytes,bound]

theorem letter_lookup (n : Nat) (bound : n < 256) :
    letterBytes[n]? = some (if letterByte n then (1 : Byte) else 0) := by
  simp [letterBytes,bound]

theorem class_test (b : Byte) : (classBytes[b.toNat]?.getD 0 != 0) = wordByte b.toNat := by
  rw [class_lookup b.toNat b.isLt]
  cases wordByte b.toNat <;> rfl

theorem letter_test (b : Byte) : (letterBytes[b.toNat]?.getD 0 != 0) = letterByte b.toNat := by
  rw [letter_lookup b.toNat b.isLt]
  cases letterByte b.toNat <;> rfl

/-- Logical characterization of the table loop's exact test. Its lookahead is
the same cursor+1 read as frozen identAdmit; actual at-call safety is a run row. -/
def tableAdmit (a : EntryInput) (m : Mem) (cursor limit : Nat) : Bool :=
  decide (cursor < limit) &&
    ((classBytes[(m (a.source + BitVec.ofNat 64 cursor)).toNat]?.getD 0 != 0) ||
      (byteAt a m cursor == 45 &&
        (letterBytes[(m (a.source + BitVec.ofNat 64 (cursor+1))).toNat]?.getD 0 != 0)))

theorem table_admit_eq (a : EntryInput) (m : Mem) (cursor limit : Nat) :
    tableAdmit a m cursor limit = identAdmit a m cursor limit := by
  simp only [tableAdmit,class_test,letter_test,identAdmit,byteAt]

theorem table_limit (a : EntryInput) (m : Mem) (limit : Nat) : tableAdmit a m limit limit = false := by
  simp [table_admit_eq,identAdmit]

#print axioms tables_exact
#print axioms class_lookup
#print axioms letter_lookup
#print axioms table_admit_eq
end S4Shape.IdentProof
