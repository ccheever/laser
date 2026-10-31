import SDscan.Split.InlineIdent.ScalarHelper.Branches
import SDscan.Split.InlineIdent.Scalar.FrameMemory

/-! [inferred] Actual scalar source paths for ordinary characters and stops.
-- @ref LLP 0002.003#34-producers — retain the original PCs while summarizing local register effects.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def scalarWordPath : List Instr := scalarReadCode++[atScalar 1850]++scalarAdvanceCode
def scalarOrdinaryStopPath : List Instr := scalarReadCode++scalarStopCode

theorem scalar_source_branch_gp (s : Arm64.State) : (Arm64.exec (atScalar 1850) s).x = s.x := rfl

theorem scalar_word_path_cursor (s : FragmentV1Machine.State) :
    (Word.execute scalarWordPath s).machine.x 11 = s.machine.x 11+1 := by
  rw [scalarWordPath,Word.execute_append,Word.execute_append]
  change (Lower.execList scalarAdvanceCode (Arm64.exec (atScalar 1850) (Word.execute scalarReadCode s).machine)).x 11 = _
  rw [scalar_advance_cursor,scalar_source_branch_gp,scalar_read_gp _ 11 (by decide) (by decide) (by decide) (by decide)]

theorem scalar_word_path_pc (s : FragmentV1Machine.State) (active : s.machine.x 11 < s.machine.x 10)
    (word : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = true) :
    (Word.execute scalarWordPath s).machine.pc = s.machine.pc := by
  have value : (Word.execute scalarReadCode s).machine.x 0 = 0 := by rw [scalar_read_value,word]; rfl
  rw [scalarWordPath,Word.execute_append,Word.execute_append]
  change (Lower.execList scalarAdvanceCode (Arm64.exec (atScalar 1850) (Word.execute scalarReadCode s).machine)).pc = _
  rw [scalar_advance_pc,scalar_word_branch_pc _ value,scalar_read_pc s active]
  bv_omega

theorem scalar_ordinary_stop_pc (s : FragmentV1Machine.State) (active : s.machine.x 11 < s.machine.x 10)
    (notWord : SShape.Split.Values.wordPredicate ((scalarCurrent s).setWidth 64) = false)
    (notHyphen : (scalarCurrent s).setWidth 64 ≠ 45) :
    (Word.execute scalarOrdinaryStopPath s).machine.pc = s.machine.pc+228 := by
  have value : (Word.execute scalarReadCode s).machine.x 0 ≠ 0 := by rw [scalar_read_value,notWord]; decide
  have hyphen : (Word.execute scalarReadCode s).machine.x 12 ≠ 45 := by rw [scalar_read_byte]; exact notHyphen
  rw [scalarOrdinaryStopPath,Word.execute_append]
  change (Lower.execList scalarStopCode (Word.execute scalarReadCode s).machine).pc = _
  rw [scalar_stop_pc _ value hyphen,scalar_read_pc s active]
  bv_omega

theorem scalar_ordinary_stop_cursor (s : FragmentV1Machine.State) :
    (Word.execute scalarOrdinaryStopPath s).machine.x 11 = s.machine.x 11 := by
  rw [scalarOrdinaryStopPath,Word.execute_append,scalar_stop_gp _ _ (by decide)]
  exact scalar_read_gp s 11 (by decide) (by decide) (by decide) (by decide)

#print axioms scalar_word_path_pc
#print axioms scalar_ordinary_stop_pc
end SDscan.Split.InlineIdent.ScalarHelper
