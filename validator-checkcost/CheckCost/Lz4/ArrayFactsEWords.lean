import CheckCost.Lz4.Table
import Lz4W.Paths.EWords

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.EWords
open Validator Arm64 Lz4W Lz4W.Paths.E
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem word0 : Image.instructions[0]? = some i0 := by
  rw [array_lookup_eq]
  rfl

#print axioms word0

theorem word1 : Image.instructions[1]? = some i1 := by
  rw [array_lookup_eq]
  rfl

#print axioms word1

theorem word2 : Image.instructions[2]? = some i2 := by
  rw [array_lookup_eq]
  rfl

#print axioms word2

theorem word3 : Image.instructions[3]? = some i3 := by
  rw [array_lookup_eq]
  rfl

#print axioms word3

theorem word4 : Image.instructions[4]? = some i4 := by
  rw [array_lookup_eq]
  rfl

#print axioms word4

theorem word5 : Image.instructions[5]? = some i5 := by
  rw [array_lookup_eq]
  rfl

#print axioms word5

theorem word6 : Image.instructions[6]? = some i6 := by
  rw [array_lookup_eq]
  rfl

#print axioms word6

theorem word7 : Image.instructions[7]? = some i7 := by
  rw [array_lookup_eq]
  rfl

#print axioms word7

theorem word8 : Image.instructions[8]? = some i8 := by
  rw [array_lookup_eq]
  rfl

#print axioms word8

theorem word9 : Image.instructions[9]? = some i9 := by
  rw [array_lookup_eq]
  rfl

#print axioms word9

theorem word10 : Image.instructions[10]? = some i10 := by
  rw [array_lookup_eq]
  rfl

#print axioms word10

theorem word11 : Image.instructions[11]? = some i11 := by
  rw [array_lookup_eq]
  rfl

#print axioms word11

theorem word12 : Image.instructions[12]? = some i12 := by
  rw [array_lookup_eq]
  rfl

#print axioms word12

theorem word13 : Image.instructions[13]? = some i13 := by
  rw [array_lookup_eq]
  rfl

#print axioms word13

theorem word14 : Image.instructions[14]? = some i14 := by
  rw [array_lookup_eq]
  rfl

#print axioms word14

theorem word15 : Image.instructions[15]? = some i15 := by
  rw [array_lookup_eq]
  rfl

#print axioms word15

theorem word16 : Image.instructions[16]? = some i16 := by
  rw [array_lookup_eq]
  rfl

#print axioms word16

theorem word17 : Image.instructions[17]? = some i17 := by
  rw [array_lookup_eq]
  rfl

#print axioms word17

theorem word18 : Image.instructions[18]? = some i18 := by
  rw [array_lookup_eq]
  rfl

#print axioms word18

theorem word19 : Image.instructions[19]? = some i19 := by
  rw [array_lookup_eq]
  rfl

#print axioms word19

theorem word20 : Image.instructions[20]? = some i20 := by
  rw [array_lookup_eq]
  rfl

#print axioms word20

theorem word21 : Image.instructions[21]? = some i21 := by
  rw [array_lookup_eq]
  rfl

#print axioms word21

theorem word22 : Image.instructions[22]? = some i22 := by
  rw [array_lookup_eq]
  rfl

#print axioms word22

theorem word23 : Image.instructions[23]? = some i23 := by
  rw [array_lookup_eq]
  rfl

#print axioms word23

theorem word24 : Image.instructions[24]? = some i24 := by
  rw [array_lookup_eq]
  rfl

#print axioms word24

theorem word25 : Image.instructions[25]? = some i25 := by
  rw [array_lookup_eq]
  rfl

#print axioms word25

theorem word64 : Image.instructions[64]? = some i64 := by
  rw [array_lookup_eq]
  rfl

#print axioms word64

theorem word65 : Image.instructions[65]? = some i65 := by
  rw [array_lookup_eq]
  rfl

#print axioms word65

theorem word66 : Image.instructions[66]? = some i66 := by
  rw [array_lookup_eq]
  rfl

#print axioms word66

theorem word67 : Image.instructions[67]? = some i67 := by
  rw [array_lookup_eq]
  rfl

#print axioms word67

theorem word68 : Image.instructions[68]? = some i68 := by
  rw [array_lookup_eq]
  rfl

#print axioms word68

theorem word69 : Image.instructions[69]? = some i69 := by
  rw [array_lookup_eq]
  rfl

#print axioms word69

theorem word234 : Image.instructions[234]? = some i234 := by
  rw [array_lookup_eq]
  rfl

#print axioms word234

theorem word235 : Image.instructions[235]? = some i235 := by
  rw [array_lookup_eq]
  rfl

#print axioms word235

theorem word245 : Image.instructions[245]? = some i245 := by
  rw [array_lookup_eq]
  rfl

#print axioms word245

theorem word246 : Image.instructions[246]? = some i246 := by
  rw [array_lookup_eq]
  rfl

#print axioms word246

theorem word247 : Image.instructions[247]? = some i247 := by
  rw [array_lookup_eq]
  rfl

#print axioms word247

theorem word248 : Image.instructions[248]? = some i248 := by
  rw [array_lookup_eq]
  rfl

#print axioms word248

theorem word249 : Image.instructions[249]? = some i249 := by
  rw [array_lookup_eq]
  rfl

#print axioms word249

end CheckCost.Lz4.ArrayFacts.EWords
