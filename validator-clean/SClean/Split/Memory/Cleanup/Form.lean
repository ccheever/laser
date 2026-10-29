import SClean.JointControl
import SClean.Position

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Only constructor restrictions are checked here. In particular,
this check asserts no equality between memory reads or machine values.
-- @ref LLP 0002.003#34-producers — classify actual instruction pairs before applying semantic rules.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def noncallCheck : Instr → Bool
  | .branch false _ | .branchCond .. | .compareBranch .. | .testBranch .. => true
  | .branchReg rn ret => decide (rn = 30 ∧ ret = true)
  | _ => false

def formCheck (instruction : Instr) (next : Option Instr) : Bool :=
  match instruction with
  | .branch true _ => match next with | some (.branch true _) => true | _ => false
  | .compareBranch _ _ rt _ | .testBranch _ rt _ _ =>
    decide (rt.toNat < 31) && next.toList.all noncallCheck
  | .branch false _ | .branchCond .. => next.toList.all noncallCheck
  | .branchReg rn ret => decide (rn = 30 ∧ ret = true) && next.toList.all noncallCheck
  | .memory _ size rt rn (.offset _) =>
    if rn = 6 then true else decide (rt.toNat < 31 ∧ rn.toNat < 31 ∧ rt.toNat ≠ 30 ∧ size ≠ .q)
  | _ => true

def formChunk (chunk : Nat) : Bool :=
  (Array.range (min 64 (8985-64*chunk))).all (fun offset =>
    let index := 64*chunk+offset
    formCheck (Position.source index)
      (if Position.kept index then some (Position.target (Position.point index)) else none))

theorem noncall_of_check (instruction : Instr) (checked : noncallCheck instruction = true) :
    ControlRows.NonCall instruction := by
  cases instruction <;> simp only [noncallCheck] at checked
  case branch link offset =>
    cases link with
    | false => exact .branch offset
    | true => contradiction
  case branchCond condition offset => exact .condition condition offset
  case compareBranch width nonzero rt offset => exact .compare width nonzero rt offset
  case testBranch nonzero rt bit offset => exact .test nonzero rt bit offset
  case branchReg rn ret =>
    obtain ⟨rfl,rfl⟩ := of_decide_eq_true checked
    exact .returned
  all_goals contradiction

theorem noncall_list (next : Option Instr) (checked : next.toList.all noncallCheck = true) :
    ∀ instruction ∈ next.toList, ControlRows.NonCall instruction :=
  fun instruction member => noncall_of_check instruction (List.all_eq_true.mp checked instruction member)

theorem call_form (offset : Addr) (next : Option Instr) (checked : formCheck (.branch true offset) next = true) :
    ∃ targetOffset, next = some (.branch true targetOffset) := by
  cases next with
  | none => contradiction
  | some instruction =>
    cases instruction <;> try contradiction
    case branch link targetOffset =>
      cases link with
      | false => contradiction
      | true => exact ⟨targetOffset,rfl⟩

#print axioms noncall_of_check
end SClean.Split.Memory.Cleanup
