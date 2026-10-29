import STune.Split.Values.Replay

-- @ref LLP 0002.003#34-producers — expose bounded constructor equations for recipe replay.
namespace STune.Split.Values.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def memory (index : Nat) (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (other : Bool) (width : Arm64.Size) (dst base : Reg) (addr : Address) (values : Symbolic.Pair) : Option Symbolic.Pair := do
  if load != other || size != width then none else do
    let left ← Symbolic.address rn mode values.source
    let right ← Symbolic.address base addr values.target
    if left != right then none else
      if load then
        some ⟨update values.source rt.toNat (atom 2 index 0),update values.target dst.toNat (atom 2 index 0)⟩
      else if read values.source rt = read values.target dst then some values else none

theorem memory_eq (index : Nat) (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (other : Bool) (width : Arm64.Size) (dst base : Reg) (addr : Address) (values : Symbolic.Pair) :
    step index (.memory load size rt rn mode) (some (.memory other width dst base addr)) values =
      memory index load size rt rn mode other width dst base addr values := rfl

theorem load_deleted_eq (index : Nat) (size : Arm64.Size) (rt rn : Reg) (mode : Address) (values : Symbolic.Pair) :
    step index (.memory true size rt rn mode) none values =
      some ⟨update values.source rt.toNat (atom 2 index 0),values.target⟩ := rfl

def fallback (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair) : Option Symbolic.Pair := do
  let left ← Symbolic.scalar instruction values.source
  let right ← match next with | none => some values.target | some instruction => Symbolic.scalar instruction values.target
  pure ⟨left,right⟩

def nonspecial : Instr → Bool
  | .memory .. | .adr false .. | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => false
  | _ => true

theorem nonspecial_eq (index : Nat) (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair)
    (plain : nonspecial instruction = true) : step index instruction next values = fallback instruction next values := by
  cases instruction <;> simp only [nonspecial] at plain <;> try contradiction
  case adr page register offset => cases page <;> first | contradiction | rfl
  all_goals rfl

def memoryTarget : Instr → Bool | .memory .. => true | _ => false

theorem memory_other_eq (index : Nat) (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (next : Instr) (values : Symbolic.Pair) (other : memoryTarget next = false) :
    step index (.memory load size rt rn mode) (some next) values = none := by
  cases next <;> first | contradiction | rfl

theorem store_deleted_eq (index : Nat) (size : Arm64.Size) (rt rn : Reg) (mode : Address) (values : Symbolic.Pair) :
    step index (.memory false size rt rn mode) none values = none := rfl

theorem adr_deleted_eq (index : Nat) (rd : Reg) (offset : Addr) (values : Symbolic.Pair) :
    step index (.adr false rd offset) none values =
      some ⟨update values.source rd.toNat (atom 4 index 0),values.target⟩ := rfl

def adr (index : Nat) (rd dest : Reg) (offset : Addr) (values : Symbolic.Pair) : Option Symbolic.Pair :=
  let oldByte := (BitVec.ofNat 64 (4*index)+offset).toNat
  let value := Symbolic.norm (.add .x64 false false) (atom 3 0 0) (.literal (BitVec.ofNat 64 oldByte))
  if oldByte < 24108 then none else some ⟨update values.source rd.toNat value,update values.target dest.toNat value⟩

theorem adr_eq (index : Nat) (rd dest : Reg) (offset other : Addr) (values : Symbolic.Pair) :
    step index (.adr false rd offset) (some (.adr false dest other)) values = adr index rd dest offset values := rfl

def adrTarget : Instr → Bool | .adr false .. => true | _ => false

theorem adr_other_eq (index : Nat) (rd : Reg) (offset : Addr) (next : Instr) (values : Symbolic.Pair)
    (other : adrTarget next = false) : step index (.adr false rd offset) (some next) values = none := by
  cases next <;> try contradiction <;> try rfl
  case adr page register offset => cases page <;> first | contradiction | rfl
  all_goals rfl

def conditional : Instr → Bool | .branchCond .. | .compareBranch .. | .testBranch .. => true | _ => false

def conditionalStep (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair) : Option Symbolic.Pair := do
  let proposed ← next
  let left ← Symbolic.guard instruction values.source
  let right ← Symbolic.guard proposed values.target
  if left = right then some values else none

theorem conditional_eq (index : Nat) (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair)
    (condition : conditional instruction = true) : step index instruction next values = conditionalStep instruction next values := by
  cases instruction <;> first | contradiction | rfl

theorem call_eq (index : Nat) (offset other : Addr) (values : Symbolic.Pair) :
    step index (.branch true offset) (some (.branch true other)) values =
      some ⟨update values.source 30 (atom 8 index 30),update values.target 30 (atom 8 index 30)⟩ := rfl

theorem branch_eq (index : Nat) (offset other : Addr) (values : Symbolic.Pair) :
    step index (.branch false offset) (some (.branch false other)) values = some values := rfl

theorem branch_none_eq (index : Nat) (link : Bool) (offset : Addr) (values : Symbolic.Pair) :
    step index (.branch link offset) none values = none := by cases link <;> rfl

def branchTarget : Instr → Bool | .branch .. => true | _ => false

theorem branch_other_eq (index : Nat) (link : Bool) (offset : Addr) (next : Instr) (values : Symbolic.Pair)
    (other : branchTarget next = false) : step index (.branch link offset) (some next) values = none := by
  cases next <;> first | contradiction | (cases link <;> rfl)

theorem branch_mismatch_eq (index : Nat) (link : Bool) (offset other : Addr) (values : Symbolic.Pair) :
    step index (.branch link offset) (some (.branch (!link) other)) values = none := by cases link <;> rfl

theorem return_eq (index : Nat) (values : Symbolic.Pair) :
    step index (.branchReg 30 true) (some (.branchReg 30 true)) values = some values := rfl

theorem return_none_eq (index : Nat) (values : Symbolic.Pair) : step index (.branchReg 30 true) none values = none := rfl

def returnTarget : Instr → Bool | .branchReg .. => true | _ => false

theorem return_other_eq (index : Nat) (next : Instr) (values : Symbolic.Pair) (other : returnTarget next = false) :
    step index (.branchReg 30 true) (some next) values = none := by
  cases next <;> first | contradiction | rfl

end STune.Split.Values.Replay
