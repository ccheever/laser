import SShape.Split.Safety.Regions
import SShape.Split.Safety.ScalarExec
import SShape.Split.Safety.ReadFrames

-- @ref LLP 0002.003#34-producers — pin literal guarded-loop paths before interpreting actual memory accesses.
namespace SShape.Split.Safety.Newline
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

syntax (name := newlineSource) "shape_newline_source%" : term
open Meta Elab Term in
@[term_elab newlineSource] unsafe def elabNewlineSource : TermElab := fun _ _ => do
  let code ← evalExpr (Nat → Instr) (← mkArrow (mkConst ``Nat) (mkConst ``Instr)) (mkConst ``Certificate.source)
  return toExpr ((List.range 15).map (fun j => RegionStep.mk (76+j) (code (76+j))))
syntax (name := newlineTarget) "shape_newline_target%" : term
open Meta Elab Term in
@[term_elab newlineTarget] unsafe def elabNewlineTarget : TermElab := fun _ _ => do
  let code ← evalExpr (Nat → Instr) (← mkArrow (mkConst ``Nat) (mkConst ``Instr)) (mkConst ``Certificate.target)
  return toExpr ((List.range 8).map (fun j => code (76+j)))

def sourceFull : List RegionStep := shape_newline_source%
def targetFull : List Instr := shape_newline_target%
def sourceExit : List RegionStep := sourceFull.take 4 ++ (sourceFull.drop 11).take 1
def oldExit : List Instr := stepCode sourceExit
def oldGuard : List Instr := stepCode (sourceFull.take 4)
def oldBeforeByte : List Instr := stepCode (sourceFull.take 5)
def oldEqual : List Instr := stepCode (sourceFull.take 12)
def oldContinue : List Instr := stepCode sourceFull

def newGuard : List Instr := targetFull.take 2
def newBeforeByte : List Instr := targetFull.take 3
def newEqual : List Instr := targetFull.take 6

def descriptor (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+19616#64) 8
def byte (s : Arm64.State) : Addr := (s.mem.readLE (descriptor s+s.x 13) 1).setWidth 64

def descriptorLoad : Instr := .memory true .x (1#5) (6#5) (.offset 19616#64)
def oldByteLoad : Instr := .memory true .b (3#5) (1#5) (.reg (13#5) .uxtx 0)
def newByteLoad : Instr := .memory true .b (0#5) (1#5) (.reg (13#5) .uxtx 0)

theorem exit_checked : stepsCheck sourceExit = true := by decide +kernel
theorem exit_emitted : sourceExit.flatMap (fun item => Certificate.emitted item.index) = newGuard := by decide +kernel
theorem old_exit_frames : oldExit.all frameOnly = true := by decide +kernel
theorem old_exit_changes : oldExit.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem old_exit_pure : oldExit.all quiet = true := by decide +kernel

theorem source_checked : stepsCheck sourceFull = true := by decide +kernel
theorem source_equal_checked : stepsCheck (sourceFull.take 12) = true := by decide +kernel
theorem source_guard_checked : stepsCheck (sourceFull.take 4) = true := by decide +kernel

theorem guard_emitted : (sourceFull.take 4).flatMap (fun item => Certificate.emitted item.index) = newGuard := by decide +kernel
theorem equal_emitted : (sourceFull.take 12).flatMap (fun item => Certificate.emitted item.index) = newEqual := by decide +kernel
theorem continue_emitted : sourceFull.flatMap (fun item => Certificate.emitted item.index) = targetFull := by decide +kernel

theorem old_guard_frames : oldGuard.all frameOnly = true := by decide +kernel
theorem old_before_frames : oldBeforeByte.all frameOnly = true := by decide +kernel
theorem old_equal_frames : oldEqual.all frameOnly = true := by decide +kernel
theorem old_continue_frames : oldContinue.all frameOnly = true := by decide +kernel
theorem new_guard_frames : newGuard.all frameOnly = true := by decide +kernel
theorem new_before_frames : newBeforeByte.all frameOnly = true := by decide +kernel
theorem new_equal_frames : newEqual.all frameOnly = true := by decide +kernel
theorem new_continue_frames : targetFull.all frameOnly = true := by decide +kernel

theorem old_guard_changes : oldGuard.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem old_before_changes : oldBeforeByte.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem old_equal_changes : oldEqual.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem old_continue_changes : oldContinue.all (changesOnly [0,1,3,13]) = true := by decide +kernel
theorem new_guard_changes : newGuard.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem new_before_changes : newBeforeByte.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem new_equal_changes : newEqual.all (changesOnly [0,1,3]) = true := by decide +kernel
theorem new_continue_changes : targetFull.all (changesOnly [0,1,3,13]) = true := by decide +kernel

theorem old_equal_split : oldEqual = oldGuard++[descriptorLoad,oldByteLoad]++(oldEqual.drop 6) := by decide +kernel
theorem old_continue_split : oldContinue = oldGuard++[descriptorLoad,oldByteLoad]++(oldContinue.drop 6) := by decide +kernel
theorem new_equal_split : newEqual = newGuard++[descriptorLoad,newByteLoad]++(newEqual.drop 4) := by decide +kernel
theorem new_continue_split : targetFull = newGuard++[descriptorLoad,newByteLoad]++(targetFull.drop 4) := by decide +kernel

theorem old_before_split : oldBeforeByte = oldGuard++[descriptorLoad] := by decide +kernel
theorem new_before_split : newBeforeByte = newGuard++[descriptorLoad] := by decide +kernel

theorem old_suffix_pure : (oldEqual.drop 6).all quiet = true ∧ (oldContinue.drop 6).all quiet = true := by decide +kernel
theorem new_suffix_pure : (newEqual.drop 4).all quiet = true ∧ (targetFull.drop 4).all quiet = true := by decide +kernel
theorem guard_pure : oldGuard.all quiet = true ∧ newGuard.all quiet = true := by decide +kernel

end SShape.Split.Safety.Newline
