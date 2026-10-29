import STune.Split.Values.ReplayChecks

/-!
[inferred] Typed consequences of the lane-local literal control checks.
The checked edge lists include callee entry and actual return continuations.
-- @ref LLP 0002.003#34-producers — expose checked destinations without assuming target execution.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal

structure FlowValid (index : Nat) : Prop where
  kind : kindShape index = true
  relative : relativeShape index = true
  bounds : ∀ next ∈ nexts index, next < 6027
  edges : edgeEquality index = true
  aligned : alignment index = true

theorem flow_valid (index : Nat) (checked : flowShape index = true) : FlowValid index := by
  simp only [flowShape,Bool.and_eq_true] at checked
  refine ⟨checked.1.1.1.1,checked.1.1.1.2,?_,checked.1.2,checked.2⟩
  intro next member
  exact of_decide_eq_true (List.all_eq_true.mp checked.1.1.2 next member)

theorem kind_branch (index : Nat) (link : Bool) (offset : Addr) (next : Option Instr)
    (actual : Certificate.source index = .branch link offset) (selection : next = Certificate.selected index)
    (checked : kindShape index = true) : ∃ proposed, next = some (.branch link proposed) := by
  unfold kindShape at checked
  rw [actual,←selection] at checked
  cases next with
  | none => contradiction
  | some instruction =>
    cases instruction <;> try contradiction
    case branch other proposed =>
      have equal : link = other := of_decide_eq_true checked
      subst other
      exact ⟨proposed,rfl⟩

theorem kind_return (index : Nat) (rn : Reg) (ret : Bool) (next : Option Instr)
    (actual : Certificate.source index = .branchReg rn ret) (selection : next = Certificate.selected index)
    (checked : kindShape index = true) : next = some (.branchReg 30 true) := by
  unfold kindShape at checked
  rw [actual,←selection] at checked
  exact of_decide_eq_true checked

theorem kind_data (index : Nat) (instruction : Instr) (next : Option Instr)
    (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (data : Checker.internal instruction = true) (checked : kindShape index = true) :
    ∀ candidate ∈ next.toList, Checker.internal candidate = true := by
  unfold kindShape at checked
  rw [actual,←selection] at checked
  cases instruction <;> simp only [Checker.internal] at data <;> try contradiction
  all_goals exact fun candidate member => List.all_eq_true.mp checked candidate member

theorem relative_offset (index : Nat) (instruction : Instr) (next : Option Instr) (offset : Addr)
    (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (sourceOffset : branchOffset instruction = some offset) (checked : relativeShape index = true) :
    ∃ candidate proposed, next = some candidate ∧ branchOffset candidate = some proposed ∧
      proposed = Certificate.displacement index offset := by
  unfold relativeShape at checked
  rw [actual,sourceOffset,←selection] at checked
  cases next with
  | none => contradiction
  | some candidate =>
    dsimp only at checked
    cases found : branchOffset candidate with
    | none => rw [found] at checked; contradiction
    | some proposed =>
      rw [found] at checked
      exact ⟨candidate,proposed,rfl,found,of_decide_eq_true checked⟩

def notReturn : Instr → Bool | .branchReg .. => false | _ => true

theorem source_edges (index : Nat) (instruction : Instr)
    (actual : Certificate.source index = instruction) (ordinary : notReturn instruction = true)
    (checked : edgeEquality index = true) : nexts index = directNext index instruction := by
  unfold edgeEquality at checked
  rw [actual] at checked
  cases instruction <;> simp only [notReturn] at ordinary <;> try contradiction
  all_goals exact of_decide_eq_true checked

theorem source_aligned (index : Nat) (instruction : Instr) (offset : Addr)
    (actual : Certificate.source index = instruction) (sourceOffset : branchOffset instruction = some offset)
    (checked : alignment index = true) : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 := by
  unfold alignment at checked
  rw [actual,sourceOffset] at checked
  exact of_decide_eq_true checked

#print axioms flow_valid
end STune.Split.Values
