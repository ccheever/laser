import SDscan.DecodeCheck
import SDscan.Split.Line.Mask
import Validator.Lower.ExecRules
import SShape.Split.Control.SmallSteps

/-! [observed] Small literals are checked against the frozen chunk getters.
-- @ref LLP 0002.003#34-producers — pin each instruction used in the line substitution.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

local instance : Inhabited Instr := ⟨.branch false 0⟩

def sourceCode : Array Instr := #[
  .addSub .x64 true true 31 13 (.shifted 9 .lsl 0),
  .branchCond 2 28,
  .memory true .x 1 6 (.offset 19616),
  .memory true .b 0 1 (.reg 13 .uxtx 0),
  .addSub .x64 true true 31 0 (.imm 10),
  .branchCond 0 12,
  .addSub .x64 false false 13 13 (.imm 1),
  .branch false (-28)]

def gapCode : Array Instr := #[
  .memory true .x 1 6 (.offset 19616),
  .vecMovi 1 10 false,
  .addSub .x64 false false 8 1 (.shifted 13 .lsl 0),
  .memory true .q 0 8 (.offset 0),
  .vecCompare .eq 0 0 (some 1),
  .vecShrn 0 0 4,
  .vecToGP .x64 64 0 0 0,
  .compareBranch .x64 true 0 12,
  .addSub .x64 false false 13 13 (.imm 16),
  .branch false (-28),
  .bit .x64 .rbit 0 0,
  .bit .x64 .clz 0 0,
  .addSub .x64 false false 13 13 (.shifted 0 .lsr 2),
  .addSub .x64 true true 31 13 (.shifted 9 .lsl 0),
  .select .x64 .csel 13 13 9 3,
  .branch false (-17164)]

def instruction (offset : Nat) : Instr := gapCode[offset]!
def scalarInstruction (offset : Nat) : Instr := sourceCode[offset]!

theorem source_pin : (List.range 8).all (fun i =>
    decide (Arm64.decode (WordTransport.wordAt 3 (76+i)) = some (scalarInstruction i))) = true := by
  decide +kernel

theorem target_pin : (List.range 16).all (fun i =>
    decide (Arm64.decode (WordTransport.wordAt 4 (4360+i)) = some (instruction i))) = true := by
  decide +kernel

theorem entry_pin : Arm64.decode (WordTransport.wordAt 4 76) = some (.branch false 17136) := by
  decide +kernel

def gather : List Instr := [instruction 2,instruction 3,instruction 4,instruction 5,instruction 6]
def miss : List Instr := gather ++ [instruction 7,instruction 8,instruction 9]
def hit : List Instr := gather ++ [instruction 7,instruction 10,instruction 11,
  instruction 12,instruction 13,instruction 14,instruction 15]
def setup : List Instr := [.branch false 17136,instruction 0,instruction 1]

def calculate : List Instr → Arm64.State → Arm64.State
  | [],state => state
  | first::rest,state => calculate rest (Arm64.exec first state)

theorem calculate_append (left right : List Instr) (state : Arm64.State) :
    calculate (left++right) state = calculate right (calculate left state) := by
  induction left generalizing state with
  | nil => rfl
  | cons first rest ih => exact ih _

#print axioms source_pin
#print axioms target_pin
end SDscan.Split.Line
