import STune.Split.Values.Scalar

/-!
[inferred] Expose the frozen symbolic step with explicit instruction arguments
so generic proofs never unfold the 6,027-site image during case analysis.
-- @ref LLP 0002.003#34-producers — the adapter is definitional equality.
-/
namespace STune.Split.Values.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 SClean.Expressions
open STune.Symbolic
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

def atom (kind index q : Nat) : Term := .input ⟨kind,index,q⟩
def update (values : Nat → Term) (q : Nat) (value : Term) : Nat → Term := fun r => if r = q then value else values r
def step (index : Nat) (old : Instr) (proposed : Option Instr) (values : Symbolic.Pair) : Option Symbolic.Pair :=
  match old,proposed with
  | .memory load size rt rn mode,some (.memory other width dst base addr) => do
    if load != other || size != width then none else do
      let left ← address rn mode values.source
      let right ← address base addr values.target
      if left != right then none else
        if load then
          let value := atom 2 index 0
          some ⟨update values.source rt.toNat value,update values.target dst.toNat value⟩
        else if read values.source rt = read values.target dst then some values else none
  | .memory true _ rt _ _,none => some ⟨update values.source rt.toNat (atom 2 index 0),values.target⟩
  | .adr false rd off,some (.adr false dest _) =>
    let oldByte := (BitVec.ofNat 64 (4*index)+off).toNat
    let value := norm (.add .x64 false false) (atom 3 0 0) (.literal (BitVec.ofNat 64 oldByte))
    if oldByte < 24108 then none else some ⟨update values.source rd.toNat value,update values.target dest.toNat value⟩
  | .adr false rd _,none => some ⟨update values.source rd.toNat (atom 4 index 0),values.target⟩
  | .branch true _,some (.branch true _) =>
    let link := atom 8 index 30
    some ⟨update values.source 30 link,update values.target 30 link⟩
  | .branch false _,some (.branch false _) | .branchReg 30 true,some (.branchReg 30 true) => some values
  | .branchCond ..,_ | .compareBranch ..,_ | .testBranch ..,_ => do
    let instruction ← proposed
    let first ← guard old values.source
    let second ← guard instruction values.target
    if first = second then some values else none
  | _,_ => do
    let left ← scalar old values.source
    let right ← match proposed with | none => some values.target | some instruction => scalar instruction values.target
    return ⟨left,right⟩

theorem bridge (index : Nat) (values : Symbolic.Pair) :
    Symbolic.step index values = step index (Certificate.source index) (Certificate.selected index) values := rfl

end STune.Split.Values.Replay
