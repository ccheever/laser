import SClean.Split.Memory.ReplayState
import SClean.InstructionRows

/-!
[inferred] Replay classifies the actual source, including its unique
pool-pointer corridor and the absence of ordinary reads of relocated LR.
-- @ref LLP 0002.003#34-producers — check source relocation side conditions on literal instructions.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option backward.isDefEq.respectTransparency false

def corridor : Array Arm64.Instr :=
  #[.adr false 1 15964,Recipe.add 0 1 0,.memory true .b 0 0 (.offset 0),
    Recipe.move 10 0,.branch false 4,Recipe.move 0 10,.moveWide .x64 .movz 1 48 0]

def form (index : Nat) (instruction : Arm64.Instr) : Bool :=
  if 4994 ≤ index ∧ index ≤ 5000 then decide (instruction = corridor[index-4994]?.getD (.branch false 0))
  else match instruction with
    | .memory _ _ _ base (.offset _) => decide (base ≠ 30)
    | .branch .. | .branchCond .. => true
    | .branchReg register returned => decide (register = 30 ∧ returned = true)
    | .compareBranch _ _ register _ | .testBranch _ register _ _ => decide (register ≠ 30)
    | instruction => SPromote.PureSound.supported instruction

def formChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all fun offset =>
    form (64*chunk+offset) (Position.source (64*chunk+offset))

theorem forms : (Array.range 141).all formChunk = true := by decide +kernel

end SClean.Split.Memory.Replay
