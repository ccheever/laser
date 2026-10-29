import STune.Lookup
import SClean.ClassifiedOrigins

/-!
[inferred] Additional literal shapes keep saved links separate from scalar
recipes. These facts contain no actual-state or path assumptions.
-- @ref LLP 0002.003#34-producers — check every instruction used by control lifting.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def destinationShape (index : Nat) (offset : Addr) : Bool :=
  decide ((BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 ∧
    (BitVec.ofNat 64 (4*index)+offset).toNat < 24108)

def scalarForm (instruction : Instr) : Bool :=
  match SPromote.Static.effects instruction with
  | some effect => !effect.uses.contains 30 && !effect.definitions.contains 30
  | none => false

def memoryForm (instruction : Instr) : Bool :=
  match instruction with
  | .memory load size rt rn mode =>
    decide (size ≠ .q ∧ rt.toNat < 31 ∧ rn.toNat < 31) &&
      if rt = 30 then decide (size = .x ∧ rn = 6) && match mode with
        | .offset off => decide (off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904) &&
            SPromote.Context.links.contains off.toNat
        | _ => false
      else decide (rt.toNat < 30)
  | _ => true

def rowShape (index : Nat) : Bool :=
  let old := source index
  let chosen := selected index
  let link := match old with
    | .memory _ .x 30 6 (.offset _) => decide (chosen = some old)
    | _ => true
  let control := match old with
    | .branch _ off | .branchCond _ off => destinationShape index off
    | .compareBranch _ _ rt off | .testBranch _ rt _ off =>
        destinationShape index off && decide (rt.toNat < 30)
    | .branchReg rt returned => decide (rt = 30 ∧ returned = true)
    | .memory .. | .adr .. => true
    | _ => scalarForm old && chosen.toList.all scalarForm
  memoryForm old && chosen.toList.all memoryForm && link && control

def shapeChunk (chunk : Nat) : Bool :=
  (List.range (min 64 (6027-64*chunk))).all (fun offset => rowShape (64*chunk+offset))
theorem shape_0 : shapeChunk 0 = true := by decide +kernel
theorem shape_1 : shapeChunk 1 = true := by decide +kernel
theorem shape_2 : shapeChunk 2 = true := by decide +kernel
theorem shape_3 : shapeChunk 3 = true := by decide +kernel
theorem shape_4 : shapeChunk 4 = true := by decide +kernel
theorem shape_5 : shapeChunk 5 = true := by decide +kernel
theorem shape_6 : shapeChunk 6 = true := by decide +kernel
theorem shape_7 : shapeChunk 7 = true := by decide +kernel
theorem shape_8 : shapeChunk 8 = true := by decide +kernel
theorem shape_9 : shapeChunk 9 = true := by decide +kernel
theorem shape_10 : shapeChunk 10 = true := by decide +kernel
theorem shape_11 : shapeChunk 11 = true := by decide +kernel
theorem shape_12 : shapeChunk 12 = true := by decide +kernel
theorem shape_13 : shapeChunk 13 = true := by decide +kernel
theorem shape_14 : shapeChunk 14 = true := by decide +kernel
theorem shape_15 : shapeChunk 15 = true := by decide +kernel
theorem shape_16 : shapeChunk 16 = true := by decide +kernel
theorem shape_17 : shapeChunk 17 = true := by decide +kernel
theorem shape_18 : shapeChunk 18 = true := by decide +kernel
theorem shape_19 : shapeChunk 19 = true := by decide +kernel
theorem shape_20 : shapeChunk 20 = true := by decide +kernel
theorem shape_21 : shapeChunk 21 = true := by decide +kernel
theorem shape_22 : shapeChunk 22 = true := by decide +kernel
theorem shape_23 : shapeChunk 23 = true := by decide +kernel
theorem shape_24 : shapeChunk 24 = true := by decide +kernel
theorem shape_25 : shapeChunk 25 = true := by decide +kernel
theorem shape_26 : shapeChunk 26 = true := by decide +kernel
theorem shape_27 : shapeChunk 27 = true := by decide +kernel
theorem shape_28 : shapeChunk 28 = true := by decide +kernel
theorem shape_29 : shapeChunk 29 = true := by decide +kernel
theorem shape_30 : shapeChunk 30 = true := by decide +kernel
theorem shape_31 : shapeChunk 31 = true := by decide +kernel
theorem shape_32 : shapeChunk 32 = true := by decide +kernel
theorem shape_33 : shapeChunk 33 = true := by decide +kernel
theorem shape_34 : shapeChunk 34 = true := by decide +kernel
theorem shape_35 : shapeChunk 35 = true := by decide +kernel
theorem shape_36 : shapeChunk 36 = true := by decide +kernel
theorem shape_37 : shapeChunk 37 = true := by decide +kernel
theorem shape_38 : shapeChunk 38 = true := by decide +kernel
theorem shape_39 : shapeChunk 39 = true := by decide +kernel
theorem shape_40 : shapeChunk 40 = true := by decide +kernel
theorem shape_41 : shapeChunk 41 = true := by decide +kernel
theorem shape_42 : shapeChunk 42 = true := by decide +kernel
theorem shape_43 : shapeChunk 43 = true := by decide +kernel
theorem shape_44 : shapeChunk 44 = true := by decide +kernel
theorem shape_45 : shapeChunk 45 = true := by decide +kernel
theorem shape_46 : shapeChunk 46 = true := by decide +kernel
theorem shape_47 : shapeChunk 47 = true := by decide +kernel
theorem shape_48 : shapeChunk 48 = true := by decide +kernel
theorem shape_49 : shapeChunk 49 = true := by decide +kernel
theorem shape_50 : shapeChunk 50 = true := by decide +kernel
theorem shape_51 : shapeChunk 51 = true := by decide +kernel
theorem shape_52 : shapeChunk 52 = true := by decide +kernel
theorem shape_53 : shapeChunk 53 = true := by decide +kernel
theorem shape_54 : shapeChunk 54 = true := by decide +kernel
theorem shape_55 : shapeChunk 55 = true := by decide +kernel
theorem shape_56 : shapeChunk 56 = true := by decide +kernel
theorem shape_57 : shapeChunk 57 = true := by decide +kernel
theorem shape_58 : shapeChunk 58 = true := by decide +kernel
theorem shape_59 : shapeChunk 59 = true := by decide +kernel
theorem shape_60 : shapeChunk 60 = true := by decide +kernel
theorem shape_61 : shapeChunk 61 = true := by decide +kernel
theorem shape_62 : shapeChunk 62 = true := by decide +kernel
theorem shape_63 : shapeChunk 63 = true := by decide +kernel
theorem shape_64 : shapeChunk 64 = true := by decide +kernel
theorem shape_65 : shapeChunk 65 = true := by decide +kernel
theorem shape_66 : shapeChunk 66 = true := by decide +kernel
theorem shape_67 : shapeChunk 67 = true := by decide +kernel
theorem shape_68 : shapeChunk 68 = true := by decide +kernel
theorem shape_69 : shapeChunk 69 = true := by decide +kernel
theorem shape_70 : shapeChunk 70 = true := by decide +kernel
theorem shape_71 : shapeChunk 71 = true := by decide +kernel
theorem shape_72 : shapeChunk 72 = true := by decide +kernel
theorem shape_73 : shapeChunk 73 = true := by decide +kernel
theorem shape_74 : shapeChunk 74 = true := by decide +kernel
theorem shape_75 : shapeChunk 75 = true := by decide +kernel
theorem shape_76 : shapeChunk 76 = true := by decide +kernel
theorem shape_77 : shapeChunk 77 = true := by decide +kernel
theorem shape_78 : shapeChunk 78 = true := by decide +kernel
theorem shape_79 : shapeChunk 79 = true := by decide +kernel
theorem shape_80 : shapeChunk 80 = true := by decide +kernel
theorem shape_81 : shapeChunk 81 = true := by decide +kernel
theorem shape_82 : shapeChunk 82 = true := by decide +kernel
theorem shape_83 : shapeChunk 83 = true := by decide +kernel
theorem shape_84 : shapeChunk 84 = true := by decide +kernel
theorem shape_85 : shapeChunk 85 = true := by decide +kernel
theorem shape_86 : shapeChunk 86 = true := by decide +kernel
theorem shape_87 : shapeChunk 87 = true := by decide +kernel
theorem shape_88 : shapeChunk 88 = true := by decide +kernel
theorem shape_89 : shapeChunk 89 = true := by decide +kernel
theorem shape_90 : shapeChunk 90 = true := by decide +kernel
theorem shape_91 : shapeChunk 91 = true := by decide +kernel
theorem shape_92 : shapeChunk 92 = true := by decide +kernel
theorem shape_93 : shapeChunk 93 = true := by decide +kernel
theorem shape_94 : shapeChunk 94 = true := by decide +kernel


end STune.Split.Control
