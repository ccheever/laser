import SShape.Split.Safety.Regions
import SShape.Split.Safety.ScalarExec
import SShape.Split.Safety.PureFrames

-- @ref LLP 0002.003#34-producers — connect each literal pure CFG path to arbitrary actual 64-bit input states.
namespace SShape.Split.Safety.Macro03
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false
set_option linter.unusedVariables false
attribute [local irreducible] Arm64.exec Word.exec

def target : List Instr := shape_target_region% 3
theorem quiet_target : target.all quiet = true := by decide +kernel

def source0 : List RegionStep := shape_source_region% 3 0
theorem checked0 : stepsCheck source0 = true := by decide +kernel
theorem emitted0 : source0.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source0 : (stepCode source0).all quiet = true := by decide +kernel

theorem positions0 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 0 (s.machine.x 4)) : AtSteps base source0 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : (s.machine.x 4).toNat < 48 := by omega
  have h48rev : ¬(48 ≤ (s.machine.x 4).toNat) := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source0,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final0 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 0 (s.machine.x 4)) :
    (Word.execute (stepCode source0) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : (s.machine.x 4).toNat < 48 := by omega
  have h48rev : ¬(48 ≤ (s.machine.x 4).toNat) := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source0,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value0 (s : FragmentV1Machine.State) (range : InZone 0 (s.machine.x 4)) :
    (Word.execute (stepCode source0) s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : (s.machine.x 4).toNat < 48 := by omega
  have h48rev : ¬(48 ≤ (s.machine.x 4).toNat) := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source0,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame0 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source0) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source0,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value0 (s : FragmentV1Machine.State) (range : InZone 0 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h65rev : (s.machine.x 4).toNat < 65 := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬(48 ≤ (s.machine.x 4).toNat) := by omega
  have h48rev : (s.machine.x 4).toNat < 48 := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source1 : List RegionStep := shape_source_region% 3 1
theorem checked1 : stepsCheck source1 = true := by decide +kernel
theorem emitted1 : source1.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source1 : (stepCode source1).all quiet = true := by decide +kernel

theorem positions1 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 1 (s.machine.x 4)) : AtSteps base source1 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source1,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final1 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 1 (s.machine.x 4)) :
    (Word.execute (stepCode source1) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source1,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value1 (s : FragmentV1Machine.State) (range : InZone 1 (s.machine.x 4)) :
    (Word.execute (stepCode source1) s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source1,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame1 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source1) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source1,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value1 (s : FragmentV1Machine.State) (range : InZone 1 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h65rev : (s.machine.x 4).toNat < 65 := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : (s.machine.x 4).toNat ≤ 57 := by omega
  have h57rev : ¬(57 < (s.machine.x 4).toNat) := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source2 : List RegionStep := shape_source_region% 3 2
theorem checked2 : stepsCheck source2 = true := by decide +kernel
theorem emitted2 : source2.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source2 : (stepCode source2).all quiet = true := by decide +kernel

theorem positions2 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 2 (s.machine.x 4)) : AtSteps base source2 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source2,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final2 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 2 (s.machine.x 4)) :
    (Word.execute (stepCode source2) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source2,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value2 (s : FragmentV1Machine.State) (range : InZone 2 (s.machine.x 4)) :
    (Word.execute (stepCode source2) s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : (s.machine.x 4).toNat < 65 := by omega
  have h65rev : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source2,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame2 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source2) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source2,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value2 (s : FragmentV1Machine.State) (range : InZone 2 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬(65 ≤ (s.machine.x 4).toNat) := by omega
  have h65rev : (s.machine.x 4).toNat < 65 := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source3 : List RegionStep := shape_source_region% 3 3
theorem checked3 : stepsCheck source3 = true := by decide +kernel
theorem emitted3 : source3.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source3 : (stepCode source3).all quiet = true := by decide +kernel

theorem positions3 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 3 (s.machine.x 4)) : AtSteps base source3 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source3,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final3 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 3 (s.machine.x 4)) :
    (Word.execute (stepCode source3) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source3,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value3 (s : FragmentV1Machine.State) (range : InZone 3 (s.machine.x 4)) :
    (Word.execute (stepCode source3) s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source3,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame3 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source3) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source3,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value3 (s : FragmentV1Machine.State) (range : InZone 3 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : 65 ≤ (s.machine.x 4).toNat := by omega
  have h65rev : ¬((s.machine.x 4).toNat < 65) := by omega
  have h90 : (s.machine.x 4).toNat ≤ 90 := by omega
  have h90rev : ¬(90 < (s.machine.x 4).toNat) := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source4 : List RegionStep := shape_source_region% 3 4
theorem checked4 : stepsCheck source4 = true := by decide +kernel
theorem emitted4 : source4.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source4 : (stepCode source4).all quiet = true := by decide +kernel

theorem positions4 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 4 (s.machine.x 4)) : AtSteps base source4 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source4,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final4 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 4 (s.machine.x 4)) :
    (Word.execute (stepCode source4) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source4,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value4 (s : FragmentV1Machine.State) (range : InZone 4 (s.machine.x 4)) :
    (Word.execute (stepCode source4) s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source4,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame4 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source4) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source4,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value4 (s : FragmentV1Machine.State) (range : InZone 4 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : 65 ≤ (s.machine.x 4).toNat := by omega
  have h65rev : ¬((s.machine.x 4).toNat < 65) := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source5 : List RegionStep := shape_source_region% 3 5
theorem checked5 : stepsCheck source5 = true := by decide +kernel
theorem emitted5 : source5.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source5 : (stepCode source5).all quiet = true := by decide +kernel

theorem positions5 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 5 (s.machine.x 4)) : AtSteps base source5 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat = 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source5,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final5 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 5 (s.machine.x 4)) :
    (Word.execute (stepCode source5) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat = 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source5,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value5 (s : FragmentV1Machine.State) (range : InZone 5 (s.machine.x 4)) :
    (Word.execute (stepCode source5) s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat = 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source5,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame5 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source5) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source5,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value5 (s : FragmentV1Machine.State) (range : InZone 5 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : 65 ≤ (s.machine.x 4).toNat := by omega
  have h65rev : ¬((s.machine.x 4).toNat < 65) := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat = 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source6 : List RegionStep := shape_source_region% 3 6
theorem checked6 : stepsCheck source6 = true := by decide +kernel
theorem emitted6 : source6.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source6 : (stepCode source6).all quiet = true := by decide +kernel

theorem positions6 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 6 (s.machine.x 4)) : AtSteps base source6 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source6,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final6 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 6 (s.machine.x 4)) :
    (Word.execute (stepCode source6) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source6,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value6 (s : FragmentV1Machine.State) (range : InZone 6 (s.machine.x 4)) :
    (Word.execute (stepCode source6) s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : (s.machine.x 4).toNat < 97 := by omega
  have h97rev : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source6,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame6 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source6) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source6,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value6 (s : FragmentV1Machine.State) (range : InZone 6 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : 65 ≤ (s.machine.x 4).toNat := by omega
  have h65rev : ¬((s.machine.x 4).toNat < 65) := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬(97 ≤ (s.machine.x 4).toNat) := by omega
  have h97rev : (s.machine.x 4).toNat < 97 := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source7 : List RegionStep := shape_source_region% 3 7
theorem checked7 : stepsCheck source7 = true := by decide +kernel
theorem emitted7 : source7.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source7 : (stepCode source7).all quiet = true := by decide +kernel

theorem positions7 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 7 (s.machine.x 4)) : AtSteps base source7 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬((s.machine.x 4).toNat < 97) := by omega
  have h97rev : 97 ≤ (s.machine.x 4).toNat := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source7,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final7 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 7 (s.machine.x 4)) :
    (Word.execute (stepCode source7) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬((s.machine.x 4).toNat < 97) := by omega
  have h97rev : 97 ≤ (s.machine.x 4).toNat := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source7,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value7 (s : FragmentV1Machine.State) (range : InZone 7 (s.machine.x 4)) :
    (Word.execute (stepCode source7) s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬((s.machine.x 4).toNat < 97) := by omega
  have h97rev : 97 ≤ (s.machine.x 4).toNat := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source7,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame7 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source7) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source7,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value7 (s : FragmentV1Machine.State) (range : InZone 7 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 1 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : 65 ≤ (s.machine.x 4).toNat := by omega
  have h65rev : ¬((s.machine.x 4).toNat < 65) := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : 97 ≤ (s.machine.x 4).toNat := by omega
  have h97rev : ¬((s.machine.x 4).toNat < 97) := by omega
  have h122 : (s.machine.x 4).toNat ≤ 122 := by omega
  have h122rev : ¬(122 < (s.machine.x 4).toNat) := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

def source8 : List RegionStep := shape_source_region% 3 8
theorem checked8 : stepsCheck source8 = true := by decide +kernel
theorem emitted8 : source8.flatMap (fun item => Certificate.emitted item.index) = target := by decide +kernel
theorem quiet_source8 : (stepCode source8).all quiet = true := by decide +kernel

theorem positions8 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 8 (s.machine.x 4)) : AtSteps base source8 s := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬((s.machine.x 4).toNat < 97) := by omega
  have h97rev : 97 ≤ (s.machine.x 4).toNat := by omega
  have h122 : ¬((s.machine.x 4).toNat ≤ 122) := by omega
  have h122rev : 122 < (s.machine.x 4).toNat := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  simp (config := {maxSteps := 500000}) (disch := omega) [source8,AtSteps,AtMachine,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem final8 (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3934))
    (range : InZone 8 (s.machine.x 4)) :
    (Word.execute (stepCode source8) s).machine.pc = base+BitVec.ofNat 64 (4*3967) := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬((s.machine.x 4).toNat < 97) := by omega
  have h97rev : 97 ≤ (s.machine.x 4).toNat := by omega
  have h122 : ¬((s.machine.x 4).toNat ≤ 122) := by omega
  have h122rev : 122 < (s.machine.x 4).toNat := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source8,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,pc,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem value8 (s : FragmentV1Machine.State) (range : InZone 8 (s.machine.x 4)) :
    (Word.execute (stepCode source8) s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : ¬((s.machine.x 4).toNat < 65) := by omega
  have h65rev : 65 ≤ (s.machine.x 4).toNat := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : ¬((s.machine.x 4).toNat < 97) := by omega
  have h97rev : 97 ≤ (s.machine.x 4).toNat := by omega
  have h122 : ¬((s.machine.x 4).toNat ≤ 122) := by omega
  have h122rev : 122 < (s.machine.x 4).toNat := by omega
  have h48 : ¬((s.machine.x 4).toNat < 48) := by omega
  have h48rev : 48 ≤ (s.machine.x 4).toNat := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp (config := {maxSteps := 500000}) (disch := omega) [source8,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95]
  all_goals bv_omega

theorem frame8 (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (extra : q.val ≠ 5) :
    (Word.execute (stepCode source8) s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [source8,stepCode,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,extra]

theorem target_value8 (s : FragmentV1Machine.State) (range : InZone 8 (s.machine.x 4)) :
    (Word.execute target s).machine.x 7 = 0 := by
  simp only [InZone,zoneLow,zoneHigh] at range
  have h65 : 65 ≤ (s.machine.x 4).toNat := by omega
  have h65rev : ¬((s.machine.x 4).toNat < 65) := by omega
  have h90 : ¬((s.machine.x 4).toNat ≤ 90) := by omega
  have h90rev : 90 < (s.machine.x 4).toNat := by omega
  have h97 : 97 ≤ (s.machine.x 4).toNat := by omega
  have h97rev : ¬((s.machine.x 4).toNat < 97) := by omega
  have h122 : ¬((s.machine.x 4).toNat ≤ 122) := by omega
  have h122rev : 122 < (s.machine.x 4).toNat := by omega
  have h48 : 48 ≤ (s.machine.x 4).toNat := by omega
  have h48rev : ¬((s.machine.x 4).toNat < 48) := by omega
  have h57 : ¬((s.machine.x 4).toNat ≤ 57) := by omega
  have h57rev : 57 < (s.machine.x 4).toNat := by omega
  have h95 : (s.machine.x 4).toNat ≠ 95 := by omega
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,ascii_fold_literal,digit_fold_literal]
  all_goals simp (config := {maxSteps := 500000}) (disch := omega) [BitVec.ule_eq_decide,h65,h65rev,h90,h90rev,h97,h97rev,h122,h122rev,h48,h48rev,h57,h57rev,h95,←BitVec.toNat_inj]
  all_goals bv_omega

theorem target_frame (s : FragmentV1Machine.State) (q : Fin 31) (different : q.val ≠ 7) (scratch : q.val ≠ 17) :
    (Word.execute target s).machine.x q = s.machine.x q := by
  have differentFin : q ≠ (7 : Fin 31) := by
    intro equal
    apply different
    simpa only [show (7 : Fin 31).val = 7 from rfl] using congrArg Fin.val equal
  have scratchFin : q ≠ (17 : Fin 31) := by
    intro equal
    apply scratch
    simpa only [show (17 : Fin 31).val = 17 from rfl] using congrArg Fin.val equal
  rw [Word.execute_machine]
  simp [target,Lower.execList,List.foldl,execAdd,execLogical,execMoveWide,operand,shift,State.read,State.write,State.writeX,State.readX,Arm64.Width.bits,show (5 : Fin 31).val = 5 from rfl,show (7 : Fin 31).val = 7 from rfl,show (17 : Fin 31).val = 17 from rfl,different,differentFin,scratch,scratchFin]

theorem target_pc (base : Addr) (s : FragmentV1Machine.State)
    (pc : s.machine.pc = base+BitVec.ofNat 64 (4*3896)) :
    (Word.execute target s).machine.pc = base+BitVec.ofNat 64 (4*3907) := by
  have linear : Recipe.linear target = true := by decide +kernel
  have count : target.length = 11 := by decide +kernel
  rw [Word.execute_machine,Recipe.linear_pc target s.machine linear,count,pc]
  bv_omega

end SShape.Split.Safety.Macro03
