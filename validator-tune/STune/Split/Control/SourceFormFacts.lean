import STune.Split.Control.SourceCursor
import STune.Split.Control.Shape

/-!
[inferred] Additional literal facts distinguish frame data from saved links.
The old cleanup retained each surviving memory instruction unchanged.
-- @ref LLP 0002.003#34-producers — pin the memory shapes used for source provenance.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def oldMemoryForm (index : Nat) : Bool :=
  match SClean.Split.Control.selected index with
  | some (.memory load size rt rn mode) =>
    decide (SClean.Position.source index = .memory load size rt rn mode)
  | _ => true

def frameForm (instruction : Instr) : Bool :=
  match instruction with
  | .memory _ size rt 6 mode =>
    decide (size = .x) && match mode with
    | .offset off => decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) &&
      (if rt = 30 then SPromote.Context.links.contains off.toNat else !SPromote.Context.links.contains off.toNat)
    | _ => false
  | _ => true

def sourceFormsChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (8985-64*chunk))).all (fun offset => oldMemoryForm (64*chunk+offset)) &&
  (List.range (min 64 (6027-64*chunk))).all (fun offset => frameForm (source (64*chunk+offset)))
theorem sourceForms_0 : sourceFormsChunk 0 = true := by decide +kernel
theorem sourceForms_1 : sourceFormsChunk 1 = true := by decide +kernel
theorem sourceForms_2 : sourceFormsChunk 2 = true := by decide +kernel
theorem sourceForms_3 : sourceFormsChunk 3 = true := by decide +kernel
theorem sourceForms_4 : sourceFormsChunk 4 = true := by decide +kernel
theorem sourceForms_5 : sourceFormsChunk 5 = true := by decide +kernel
theorem sourceForms_6 : sourceFormsChunk 6 = true := by decide +kernel
theorem sourceForms_7 : sourceFormsChunk 7 = true := by decide +kernel
theorem sourceForms_8 : sourceFormsChunk 8 = true := by decide +kernel
theorem sourceForms_9 : sourceFormsChunk 9 = true := by decide +kernel
theorem sourceForms_10 : sourceFormsChunk 10 = true := by decide +kernel
theorem sourceForms_11 : sourceFormsChunk 11 = true := by decide +kernel
theorem sourceForms_12 : sourceFormsChunk 12 = true := by decide +kernel
theorem sourceForms_13 : sourceFormsChunk 13 = true := by decide +kernel
theorem sourceForms_14 : sourceFormsChunk 14 = true := by decide +kernel
theorem sourceForms_15 : sourceFormsChunk 15 = true := by decide +kernel
theorem sourceForms_16 : sourceFormsChunk 16 = true := by decide +kernel
theorem sourceForms_17 : sourceFormsChunk 17 = true := by decide +kernel
theorem sourceForms_18 : sourceFormsChunk 18 = true := by decide +kernel
theorem sourceForms_19 : sourceFormsChunk 19 = true := by decide +kernel
theorem sourceForms_20 : sourceFormsChunk 20 = true := by decide +kernel
theorem sourceForms_21 : sourceFormsChunk 21 = true := by decide +kernel
theorem sourceForms_22 : sourceFormsChunk 22 = true := by decide +kernel
theorem sourceForms_23 : sourceFormsChunk 23 = true := by decide +kernel
theorem sourceForms_24 : sourceFormsChunk 24 = true := by decide +kernel
theorem sourceForms_25 : sourceFormsChunk 25 = true := by decide +kernel
theorem sourceForms_26 : sourceFormsChunk 26 = true := by decide +kernel
theorem sourceForms_27 : sourceFormsChunk 27 = true := by decide +kernel
theorem sourceForms_28 : sourceFormsChunk 28 = true := by decide +kernel
theorem sourceForms_29 : sourceFormsChunk 29 = true := by decide +kernel
theorem sourceForms_30 : sourceFormsChunk 30 = true := by decide +kernel
theorem sourceForms_31 : sourceFormsChunk 31 = true := by decide +kernel
theorem sourceForms_32 : sourceFormsChunk 32 = true := by decide +kernel
theorem sourceForms_33 : sourceFormsChunk 33 = true := by decide +kernel
theorem sourceForms_34 : sourceFormsChunk 34 = true := by decide +kernel
theorem sourceForms_35 : sourceFormsChunk 35 = true := by decide +kernel
theorem sourceForms_36 : sourceFormsChunk 36 = true := by decide +kernel
theorem sourceForms_37 : sourceFormsChunk 37 = true := by decide +kernel
theorem sourceForms_38 : sourceFormsChunk 38 = true := by decide +kernel
theorem sourceForms_39 : sourceFormsChunk 39 = true := by decide +kernel
theorem sourceForms_40 : sourceFormsChunk 40 = true := by decide +kernel
theorem sourceForms_41 : sourceFormsChunk 41 = true := by decide +kernel
theorem sourceForms_42 : sourceFormsChunk 42 = true := by decide +kernel
theorem sourceForms_43 : sourceFormsChunk 43 = true := by decide +kernel
theorem sourceForms_44 : sourceFormsChunk 44 = true := by decide +kernel
theorem sourceForms_45 : sourceFormsChunk 45 = true := by decide +kernel
theorem sourceForms_46 : sourceFormsChunk 46 = true := by decide +kernel
theorem sourceForms_47 : sourceFormsChunk 47 = true := by decide +kernel
theorem sourceForms_48 : sourceFormsChunk 48 = true := by decide +kernel
theorem sourceForms_49 : sourceFormsChunk 49 = true := by decide +kernel
theorem sourceForms_50 : sourceFormsChunk 50 = true := by decide +kernel
theorem sourceForms_51 : sourceFormsChunk 51 = true := by decide +kernel
theorem sourceForms_52 : sourceFormsChunk 52 = true := by decide +kernel
theorem sourceForms_53 : sourceFormsChunk 53 = true := by decide +kernel
theorem sourceForms_54 : sourceFormsChunk 54 = true := by decide +kernel
theorem sourceForms_55 : sourceFormsChunk 55 = true := by decide +kernel
theorem sourceForms_56 : sourceFormsChunk 56 = true := by decide +kernel
theorem sourceForms_57 : sourceFormsChunk 57 = true := by decide +kernel
theorem sourceForms_58 : sourceFormsChunk 58 = true := by decide +kernel
theorem sourceForms_59 : sourceFormsChunk 59 = true := by decide +kernel
theorem sourceForms_60 : sourceFormsChunk 60 = true := by decide +kernel
theorem sourceForms_61 : sourceFormsChunk 61 = true := by decide +kernel
theorem sourceForms_62 : sourceFormsChunk 62 = true := by decide +kernel
theorem sourceForms_63 : sourceFormsChunk 63 = true := by decide +kernel
theorem sourceForms_64 : sourceFormsChunk 64 = true := by decide +kernel
theorem sourceForms_65 : sourceFormsChunk 65 = true := by decide +kernel
theorem sourceForms_66 : sourceFormsChunk 66 = true := by decide +kernel
theorem sourceForms_67 : sourceFormsChunk 67 = true := by decide +kernel
theorem sourceForms_68 : sourceFormsChunk 68 = true := by decide +kernel
theorem sourceForms_69 : sourceFormsChunk 69 = true := by decide +kernel
theorem sourceForms_70 : sourceFormsChunk 70 = true := by decide +kernel
theorem sourceForms_71 : sourceFormsChunk 71 = true := by decide +kernel
theorem sourceForms_72 : sourceFormsChunk 72 = true := by decide +kernel
theorem sourceForms_73 : sourceFormsChunk 73 = true := by decide +kernel
theorem sourceForms_74 : sourceFormsChunk 74 = true := by decide +kernel
theorem sourceForms_75 : sourceFormsChunk 75 = true := by decide +kernel
theorem sourceForms_76 : sourceFormsChunk 76 = true := by decide +kernel
theorem sourceForms_77 : sourceFormsChunk 77 = true := by decide +kernel
theorem sourceForms_78 : sourceFormsChunk 78 = true := by decide +kernel
theorem sourceForms_79 : sourceFormsChunk 79 = true := by decide +kernel
theorem sourceForms_80 : sourceFormsChunk 80 = true := by decide +kernel
theorem sourceForms_81 : sourceFormsChunk 81 = true := by decide +kernel
theorem sourceForms_82 : sourceFormsChunk 82 = true := by decide +kernel
theorem sourceForms_83 : sourceFormsChunk 83 = true := by decide +kernel
theorem sourceForms_84 : sourceFormsChunk 84 = true := by decide +kernel
theorem sourceForms_85 : sourceFormsChunk 85 = true := by decide +kernel
theorem sourceForms_86 : sourceFormsChunk 86 = true := by decide +kernel
theorem sourceForms_87 : sourceFormsChunk 87 = true := by decide +kernel
theorem sourceForms_88 : sourceFormsChunk 88 = true := by decide +kernel
theorem sourceForms_89 : sourceFormsChunk 89 = true := by decide +kernel
theorem sourceForms_90 : sourceFormsChunk 90 = true := by decide +kernel
theorem sourceForms_91 : sourceFormsChunk 91 = true := by decide +kernel
theorem sourceForms_92 : sourceFormsChunk 92 = true := by decide +kernel
theorem sourceForms_93 : sourceFormsChunk 93 = true := by decide +kernel
theorem sourceForms_94 : sourceFormsChunk 94 = true := by decide +kernel
theorem sourceForms_95 : sourceFormsChunk 95 = true := by decide +kernel
theorem sourceForms_96 : sourceFormsChunk 96 = true := by decide +kernel
theorem sourceForms_97 : sourceFormsChunk 97 = true := by decide +kernel
theorem sourceForms_98 : sourceFormsChunk 98 = true := by decide +kernel
theorem sourceForms_99 : sourceFormsChunk 99 = true := by decide +kernel
theorem sourceForms_100 : sourceFormsChunk 100 = true := by decide +kernel
theorem sourceForms_101 : sourceFormsChunk 101 = true := by decide +kernel
theorem sourceForms_102 : sourceFormsChunk 102 = true := by decide +kernel
theorem sourceForms_103 : sourceFormsChunk 103 = true := by decide +kernel
theorem sourceForms_104 : sourceFormsChunk 104 = true := by decide +kernel
theorem sourceForms_105 : sourceFormsChunk 105 = true := by decide +kernel
theorem sourceForms_106 : sourceFormsChunk 106 = true := by decide +kernel
theorem sourceForms_107 : sourceFormsChunk 107 = true := by decide +kernel
theorem sourceForms_108 : sourceFormsChunk 108 = true := by decide +kernel
theorem sourceForms_109 : sourceFormsChunk 109 = true := by decide +kernel
theorem sourceForms_110 : sourceFormsChunk 110 = true := by decide +kernel
theorem sourceForms_111 : sourceFormsChunk 111 = true := by decide +kernel
theorem sourceForms_112 : sourceFormsChunk 112 = true := by decide +kernel
theorem sourceForms_113 : sourceFormsChunk 113 = true := by decide +kernel
theorem sourceForms_114 : sourceFormsChunk 114 = true := by decide +kernel
theorem sourceForms_115 : sourceFormsChunk 115 = true := by decide +kernel
theorem sourceForms_116 : sourceFormsChunk 116 = true := by decide +kernel
theorem sourceForms_117 : sourceFormsChunk 117 = true := by decide +kernel
theorem sourceForms_118 : sourceFormsChunk 118 = true := by decide +kernel
theorem sourceForms_119 : sourceFormsChunk 119 = true := by decide +kernel
theorem sourceForms_120 : sourceFormsChunk 120 = true := by decide +kernel
theorem sourceForms_121 : sourceFormsChunk 121 = true := by decide +kernel
theorem sourceForms_122 : sourceFormsChunk 122 = true := by decide +kernel
theorem sourceForms_123 : sourceFormsChunk 123 = true := by decide +kernel
theorem sourceForms_124 : sourceFormsChunk 124 = true := by decide +kernel
theorem sourceForms_125 : sourceFormsChunk 125 = true := by decide +kernel
theorem sourceForms_126 : sourceFormsChunk 126 = true := by decide +kernel
theorem sourceForms_127 : sourceFormsChunk 127 = true := by decide +kernel
theorem sourceForms_128 : sourceFormsChunk 128 = true := by decide +kernel
theorem sourceForms_129 : sourceFormsChunk 129 = true := by decide +kernel
theorem sourceForms_130 : sourceFormsChunk 130 = true := by decide +kernel
theorem sourceForms_131 : sourceFormsChunk 131 = true := by decide +kernel
theorem sourceForms_132 : sourceFormsChunk 132 = true := by decide +kernel
theorem sourceForms_133 : sourceFormsChunk 133 = true := by decide +kernel
theorem sourceForms_134 : sourceFormsChunk 134 = true := by decide +kernel
theorem sourceForms_135 : sourceFormsChunk 135 = true := by decide +kernel
theorem sourceForms_136 : sourceFormsChunk 136 = true := by decide +kernel
theorem sourceForms_137 : sourceFormsChunk 137 = true := by decide +kernel
theorem sourceForms_138 : sourceFormsChunk 138 = true := by decide +kernel
theorem sourceForms_139 : sourceFormsChunk 139 = true := by decide +kernel
theorem sourceForms_140 : sourceFormsChunk 140 = true := by decide +kernel

end STune.Split.Control
