import SShape.Split.Control.MacroCode
import SShape.Split.Control.SmallSteps

/-! [inferred] These lists name the complete actual source paths through each
acyclic pure CFG. Their decisions are ordinary unsigned comparisons on the
entry operand; the following semantic modules must verify those decisions.
-- @ref LLP 0002.003#34-producers — use complete CFGs as replay boundaries.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def uppercase (value : Addr) : Prop := 65 ≤ value ∧ value ≤ 90
def lowercase (value : Addr) : Prop := 97 ≤ value ∧ value ≤ 122
def alphabetic (value : Addr) : Prop := uppercase value ∨ lowercase value
def numeric (value : Addr) : Prop := 48 ≤ value ∧ value ≤ 57

instance (value : Addr) : Decidable (uppercase value) := by unfold uppercase; infer_instance
instance (value : Addr) : Decidable (lowercase value) := by unfold lowercase; infer_instance
instance (value : Addr) : Decidable (alphabetic value) := by unfold alphabetic; infer_instance
instance (value : Addr) : Decidable (numeric value) := by unfold numeric; infer_instance

def initialValue (value : Addr) : Addr := if alphabetic value ∨ value = 95 then 1 else 0
def wordValue (value : Addr) : Addr := if alphabetic value ∨ numeric value ∨ value = 95 then 1 else 0

def initialPath (value : Addr) : List Nat :=
  [0,1,2] ++ (if 65 ≤ value then [3,4] else []) ++ [5] ++
  (if uppercase value then [] else [6,7,8] ++ (if 97 ≤ value then [9,10] else [])) ++
  [11] ++ (if alphabetic value then [] else [12,13])

def wordPath (value : Addr) : List Nat :=
  [0,1,2,3] ++ (if 65 ≤ value then [4,5] else []) ++ [6] ++
  (if uppercase value then [] else [7,8,9,10] ++ (if 97 ≤ value then [11,12] else [])) ++ [13] ++
  (if alphabetic value then [] else [14,15,16,17] ++ (if 48 ≤ value then [18,19] else []) ++ [20] ++
    (if numeric value then [] else [21,22]))

def wideWordPath (value : Addr) : List Nat :=
  [0,1,2,3] ++ (if 65 ≤ value then [4,5,6] else []) ++ [7,8] ++
  (if uppercase value then [9] else [10,11,12,13] ++ (if 97 ≤ value then [14,15,16] else []) ++ [17]) ++
  [18,19] ++ (if alphabetic value then [20] else [21,22,23,24] ++ (if 48 ≤ value then [25,26,27] else [])) ++
  [28,29] ++ (if alphabetic value ∨ numeric value then [30] else [31,32])

def codeAt (code : Array Instr) (index : Nat) : Instr := code[index]?.getD (.branch false 0)

def calculate : List Instr → Arm64.State → Arm64.State
  | [],state => state
  | instruction::rest,state => calculate rest (Arm64.exec instruction state)

 theorem execute_machine (instructions : List Instr) (state : FragmentV1Machine.State) :
    (Word.execute instructions state).machine = calculate instructions state.machine := by
  induction instructions generalizing state with
  | nil => rfl
  | cons instruction rest ih => exact ih (Word.exec instruction state)

def machineFollows (code : Nat → Instr) (base : Addr) : List Nat → Arm64.State → Prop
  | [],_ => True
  | index::rest,state => state.pc = base+BitVec.ofNat 64 (4*index) ∧
      machineFollows code base rest (Arm64.exec (code index) state)

end SShape.Split.Control
