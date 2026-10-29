import SShape.Split.Control.MacroFacts
import SShape.Split.Control.Offsets
import SShape.Split.Control.Pure0
import SShape.Split.Control.Pure1
import SShape.Split.Control.Pure2
import SShape.Split.Control.Pure3
import SShape.Split.Control.Targets
import SShape.Split.Control.LocalPath

/-! [inferred] Each pure macro packages independently proved actual ISA paths
and values, plus small checked image pins and live-register framing facts.
-- @ref LLP 0002.003#34-producers — instantiate whole-CFG replay from checked data and closed semantics.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure PureReplay where
  start : Nat
  stop : Nat
  src : Fin 31
  dst : Fin 31
  sCode : Array Instr
  tCode : Array Instr
  path : Addr → List Nat
  value : Addr → Addr
  sWrites : List Nat
  tWrites : List Nat
  span : start+sCode.size = stop
  bounds : start < stop ∧ stop < 4419
  targetBound : point start+tCode.size ≤ 4359
  targetStop : point stop = point start+tCode.size
  startCoordinate : coordinate start = point start
  stopCoordinate : coordinate stop = point stop
  boundary : boundary stop = true
  sPin : sCode.toList = (List.range sCode.size).map (fun j => Certificate.source (start+j))
  tPin : tCode.toList = (List.range tCode.size).map (fun j => Certificate.target (point start+j))
  emission : emissionCheck start sCode.size tCode.toList = true
  sFrame : regionFrame sWrites sCode = true
  tFrame : regionFrame tWrites tCode = true
  sourceLink : 30 ∉ sWrites
  targetLink : 30 ∉ tWrites
  flagsDead : 32 ∉ live stop
  inputLive : src.val ∈ live start
  carryCheck : (live stop).all (fun q => if q = dst.val then true else
    (live start).contains q && !sWrites.contains q && !tWrites.contains q) = true
  linear : Recipe.linear tCode.toList = true
  pathShape : ∀ input, ∃ tail, path input = 0::tail ∧ ∀ offset ∈ tail, 0 < offset ∧ offset < sCode.size
  sourceFollow : ∀ state : Arm64.State, ∀ base : Addr, state.pc = base →
    machineFollows (codeAt sCode) base (path (state.x src)) state ∧
      (calculate ((path (state.x src)).map (codeAt sCode)) state).pc = base+BitVec.ofNat 64 (4*sCode.size)
  sourceValue : ∀ state : Arm64.State,
    (calculate ((path (state.x src)).map (codeAt sCode)) state).x dst = value (state.x src)
  targetValue : ∀ state : Arm64.State, (calculate tCode.toList state).x dst = value (state.x src)

def replay0 : PureReplay := {
  start := 3362, stop := 3376, src := 12, dst := 0,
  sCode := pureSource0, tCode := pureTarget0, path := initialPath, value := initialValue,
  sWrites := [0], tWrites := [0,17],
  span := by decide +kernel, bounds := by decide +kernel, targetBound := by decide +kernel,
  targetStop := by decide +kernel, startCoordinate := by decide +kernel,
  stopCoordinate := by decide +kernel, boundary := by decide +kernel,
  sPin := pureSource0_pin, tPin := by decide +kernel, emission := pure0_emission,
  sFrame := pure0_source_frame, tFrame := pure0_target_frame,
  sourceLink := by decide +kernel, targetLink := by decide +kernel,
  flagsDead := by decide +kernel, inputLive := by decide +kernel, carryCheck := by decide +kernel,
  linear := pure0_target_linear, pathShape := initialPath_shape,
  sourceFollow := pure0_source_follow, sourceValue := pure0_source_value, targetValue := pure0_target_value }

def replay1 : PureReplay := {
  start := 3390, stop := 3413, src := 4, dst := 0,
  sCode := pureSource1, tCode := pureTarget1, path := wordPath, value := wordValue,
  sWrites := [0], tWrites := [0,17],
  span := by decide +kernel, bounds := by decide +kernel, targetBound := by decide +kernel,
  targetStop := by decide +kernel, startCoordinate := by decide +kernel,
  stopCoordinate := by decide +kernel, boundary := by decide +kernel,
  sPin := pureSource1_pin, tPin := by decide +kernel, emission := pure1_emission,
  sFrame := pure1_source_frame, tFrame := pure1_target_frame,
  sourceLink := by decide +kernel, targetLink := by decide +kernel,
  flagsDead := by decide +kernel, inputLive := by decide +kernel, carryCheck := by decide +kernel,
  linear := pure1_target_linear, pathShape := wordPath_shape,
  sourceFollow := pure1_source_follow, sourceValue := pure1_source_value, targetValue := pure1_target_value }

def replay2 : PureReplay := {
  start := 1844, stop := 1867, src := 12, dst := 0,
  sCode := pureSource2, tCode := pureTarget2, path := wordPath, value := wordValue,
  sWrites := [0], tWrites := [0,17],
  span := by decide +kernel, bounds := by decide +kernel, targetBound := by decide +kernel,
  targetStop := by decide +kernel, startCoordinate := by decide +kernel,
  stopCoordinate := by decide +kernel, boundary := by decide +kernel,
  sPin := pureSource2_pin, tPin := by decide +kernel, emission := pure2_emission,
  sFrame := pure2_source_frame, tFrame := pure2_target_frame,
  sourceLink := by decide +kernel, targetLink := by decide +kernel,
  flagsDead := by decide +kernel, inputLive := by decide +kernel, carryCheck := by decide +kernel,
  linear := pure2_target_linear, pathShape := wordPath_shape,
  sourceFollow := pure2_source_follow, sourceValue := pure2_source_value, targetValue := pure2_target_value }

def replay3 : PureReplay := {
  start := 3934, stop := 3967, src := 4, dst := 7,
  sCode := pureSource3, tCode := pureTarget3, path := wideWordPath, value := wordValue,
  sWrites := [5,7], tWrites := [7,17],
  span := by decide +kernel, bounds := by decide +kernel, targetBound := by decide +kernel,
  targetStop := by decide +kernel, startCoordinate := by decide +kernel,
  stopCoordinate := by decide +kernel, boundary := by decide +kernel,
  sPin := pureSource3_pin, tPin := by decide +kernel, emission := pure3_emission,
  sFrame := pure3_source_frame, tFrame := pure3_target_frame,
  sourceLink := by decide +kernel, targetLink := by decide +kernel,
  flagsDead := by decide +kernel, inputLive := by decide +kernel, carryCheck := by decide +kernel,
  linear := pure3_target_linear, pathShape := wideWordPath_shape,
  sourceFollow := pure3_source_follow, sourceValue := pure3_source_value, targetValue := pure3_target_value }

end SShape.Split.Control
