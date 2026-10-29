import SShape.Split.Control.MacroCode
import SShape.Split.Control.MacroPaths
import SShape.Split.Control.MacroFrame

/-! [inferred] Quote the three newline pieces separately. Every literal is
pinned to the frozen instructions; only the guard source has two local paths.
-- @ref LLP 0002.003#34-producers — retain both newline load guards in actual replay.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def guardTarget : Array Instr := shape_target_code% 76 2
def byteSource : Array Instr := shape_source_code% 80 8
def byteTarget : Array Instr := shape_target_code% 78 4
def incSource : Array Instr := shape_source_code% 88 3
def incTarget : Array Instr := shape_target_code% 82 2

theorem guardTarget_pin : guardTarget.toList = (List.range 2).map (fun j => Certificate.target (76+j)) := by decide +kernel
theorem byteSource_pin : byteSource.toList = (List.range 8).map (fun j => Certificate.source (80+j)) := by decide +kernel
theorem byteTarget_pin : byteTarget.toList = (List.range 4).map (fun j => Certificate.target (78+j)) := by decide +kernel
theorem incSource_pin : incSource.toList = (List.range 3).map (fun j => Certificate.source (88+j)) := by decide +kernel
theorem incTarget_pin : incTarget.toList = (List.range 2).map (fun j => Certificate.target (82+j)) := by decide +kernel

def guardExit (state : Arm64.State) : Bool := decide (state.x 9 ≤ state.x 13)
def guardPath (state : Arm64.State) : List Nat := [0,1,2,3]++if guardExit state then [11] else []
def descriptor (state : Arm64.State) : Addr := state.mem.readLE (state.x 6+19616) 8
def newlineByte (state : Arm64.State) : Addr := (state.mem.readLE (descriptor state+state.x 13) 1).setWidth 64

theorem guard_path_bounds (state : Arm64.State) : ∀ offset ∈ guardPath state, offset ∈ [0,1,2,3,11] := by
  intro offset member
  unfold guardPath at member
  cases guardExit state <;> simp_all <;> omega

theorem guard_path_frames : [0,1,2,3,11].all (fun offset => stepFrame [3] (codeAt newlineSource offset)) = true := by decide +kernel
theorem guard_target_frames : regionFrame [] guardTarget = true := by decide +kernel
theorem byte_source_frames : regionFrame [0,1,3] byteSource = true := by decide +kernel
theorem byte_target_frames : regionFrame [0,1] byteTarget = true := by decide +kernel
theorem inc_source_frames : regionFrame [0,13] incSource = true := by decide +kernel
theorem inc_target_frames : regionFrame [13] incTarget = true := by decide +kernel

end SShape.Split.Control
