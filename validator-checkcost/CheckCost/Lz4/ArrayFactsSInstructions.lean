import CheckCost.Lz4.Table
import Lz4W.Paths.SInstructions

/-! [observed] Original statements, transported through the decoded table.
-- @ref LLP 0010.002#3-stages — family-sized kernel measurement.
-/
namespace CheckCost.Lz4.ArrayFacts.SInstructions
open Validator Arm64 Lz4W Lz4W.Paths.S
set_option maxRecDepth 32768
set_option maxHeartbeats 16000000
set_option linter.unusedSimpArgs false

theorem instr_26 : instr 26 = (.memory true .q 0 0 (.offset 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_26

theorem instr_27 : instr 27 = (.memory false .q 0 2 (.offset 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_27

theorem instr_28 : instr 28 = (.addSub .x64 false false 0 0 (.shifted 7 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_28

theorem instr_29 : instr 29 = (.addSub .x64 false false 2 2 (.shifted 7 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_29

theorem instr_30 : instr 30 = (.memory true .h 8 0 (.post 2) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_30

theorem instr_31 : instr 31 = (.addSub .x64 true false 12 2 (.shifted 4 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_31

theorem instr_32 : instr 32 = (.addSub .x64 true true 31 8 (.shifted 12 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_32

theorem instr_33 : instr 33 = (.condCompare .x64 true 8 (.imm 0) 9 4 : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_33

theorem instr_34 : instr 34 = (.branchCond 0 800 : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_34

theorem instr_35 : instr 35 = (.addSub .x64 true false 9 2 (.shifted 8 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_35

theorem instr_36 : instr 36 = (.logical .x64 .and false 7 6 (.imm 15) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_36

theorem instr_37 : instr 37 = (.logical .x64 .orr false 5 31 (.shifted 2 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_37

theorem instr_38 : instr 38 = (.addSub .w32 true true 31 7 (.imm 15) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_38

theorem instr_39 : instr 39 = (.branchCond 0 336 : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_39

theorem instr_40 : instr 40 = (.addSub .x64 false false 7 7 (.imm 4) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_40

theorem instr_41 : instr 41 = (.addSub .x64 false false 10 2 (.shifted 7 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_41

theorem instr_42 : instr 42 = (.addSub .w32 true true 31 8 (.imm 8) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_42

theorem instr_43 : instr 43 = (.branchCond 3 436 : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_43

theorem instr_44 : instr 44 = (.memory true .x 12 9 (.offset 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_44

theorem instr_45 : instr 45 = (.memory false .x 12 2 (.offset 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_45

theorem instr_46 : instr 46 = (.memory true .x 13 9 (.offset 8) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_46

theorem instr_47 : instr 47 = (.memory false .x 13 2 (.offset 8) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_47

theorem instr_48 : instr 48 = (.memory true .h 12 9 (.offset 16) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_48

theorem instr_49 : instr 49 = (.memory false .h 12 2 (.offset 16) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_49

theorem instr_50 : instr 50 = (.logical .x64 .orr false 2 31 (.shifted 10 .lsl 0) : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_50

theorem instr_51 : instr 51 = (.branch false 0xffffffffffffff80 : Instr) := by
  unfold instr
  rw [array_lookup_eq]
  rfl

#print axioms instr_51

end CheckCost.Lz4.ArrayFacts.SInstructions
