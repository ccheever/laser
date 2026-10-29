import SShape.Split.Values.Scan.SourceOutside
import SShape.Split.Values.Scan.SourceEnter
import SShape.Split.Values.Scan.SourceStop
import SShape.Split.Values.Scan.SourceMore
import SShape.Split.Values.Scan.TargetOutside
import SShape.Split.Values.Scan.TargetStop
import SShape.Split.Values.Scan.TargetMore
import SShape.Split.Values.SmallPins

-- @ref LLP 0002.003#34-producers — check the live interface and projection of each guarded scan path.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def sourcePlan : Nat → Plan | 0 => sourceOutsidePlan | 1 => sourceStopPlan | _ => sourceMorePlan
def targetPlan : Nat → Plan | 0 => targetOutsidePlan | 1 => targetStopPlan | _ => targetMorePlan
def stopIndex : Nat → Nat | 2 => 76 | _ => 91

def validCheck (p : Plan) : Bool := p.all (fun item => decide (item.1 < 4419 ∧ Certificate.source item.1 = item.2))

def static (mode : Nat) : Bool :=
  validCheck (sourcePlan mode) && decide ((sourcePlan mode).isEmpty = false) &&
  (instructions (sourcePlan mode)).all readOnly &&
  (instructions (sourcePlan mode)).all (SClean.RegisterPath.keeps 30) &&
  (instructions (targetPlan mode)).all readOnly &&
  (instructions (targetPlan mode)).all shapeReserved &&
  (instructions (targetPlan mode)).all (SClean.RegisterPath.keeps 30) &&
  decide ((sourcePlan mode).flatMap (fun item => Certificate.emitted item.1) = instructions (targetPlan mode)) &&
  (ordinaryLive (stopIndex mode)).all (fun q => decide (q < 31) &&
    if q = 13 then true else decide (q ∈ ordinaryLive 76) &&
      (instructions (sourcePlan mode)).all (SClean.RegisterPath.keeps q) &&
      (instructions (targetPlan mode)).all (SClean.RegisterPath.keeps q)) &&
  decide (boundary (stopIndex mode) = true ∧ stopIndex mode < 4419)

theorem static_checked : ∀ mode : Fin 3, static mode.val = true := by decide +kernel

def probeSource : Plan := sourceEnterPlan++[(80,s80),(81,s81)]
def beforeSource : List Instr := instructions sourceEnterPlan
def beforeTarget : List Instr := [t76,t77]

def probeCheck : Bool :=
  validCheck probeSource && (instructions probeSource).all readOnly &&
  beforeSource.all (SClean.RegisterPath.keeps 6) && beforeSource.all (SClean.RegisterPath.keeps 13) &&
  beforeTarget.all readOnly && beforeTarget.all (SClean.RegisterPath.keeps 6) && beforeTarget.all (SClean.RegisterPath.keeps 13) &&
  decide (13 ∈ ordinaryLive 76 ∧ 9 ∈ ordinaryLive 76) &&
  decide (Certificate.point 76 = 76 ∧ Certificate.point 91 = 84)

theorem probe_checked : probeCheck = true := by decide +kernel
end SShape.Split.Values.Scan
