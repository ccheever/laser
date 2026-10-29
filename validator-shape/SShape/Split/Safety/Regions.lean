import SShape.Split.Safety.Predicates
import SShape.Split.Safety.FactsSound

/-!
[inferred] Propose small literal CFG paths, then prove them against actual
states. Quotation is a data producer and is never an execution assumption.
-- @ref LLP 0002.003#34-producers — keep local trace checking bounded and explicit.
-/
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Lean
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

structure RegionStep where
  index : Nat
  instruction : Instr
  deriving Repr
deriving instance ToExpr for RegionStep

def zoneLow : Nat → Nat
  | 0 => 0 | 1 => 48 | 2 => 58 | 3 => 65 | 4 => 91 | 5 => 95 | 6 => 96 | 7 => 97 | _ => 123

def zoneHigh : Nat → Nat
  | 0 => 47 | 1 => 57 | 2 => 64 | 3 => 90 | 4 => 94 | 5 => 95 | 6 => 96 | 7 => 122 | _ => 2^64-1

def InZone (zone : Nat) (value : Addr) : Prop := zoneLow zone ≤ value.toNat ∧ value.toNat ≤ zoneHigh zone

def zone (value : Addr) : Nat :=
  if value.toNat < 48 then 0 else if value.toNat < 58 then 1 else if value.toNat < 65 then 2
  else if value.toNat < 91 then 3 else if value.toNat < 95 then 4 else if value.toNat < 96 then 5
  else if value.toNat < 97 then 6 else if value.toNat < 123 then 7 else 8

theorem in_zone (value : Addr) : zone value < 9 ∧ InZone (zone value) value := by
  have bounded := value.isLt
  unfold zone InZone
  split <;> first | (simp only [zoneLow,zoneHigh]; omega) | skip
  all_goals
    repeat' first | (split <;> skip) | (simp only [zoneLow,zoneHigh]; omega)

syntax (name := sourceRegionPath) "shape_source_region%" num num : term
open Meta Elab Term in
@[term_elab sourceRegionPath] unsafe def elabSourceRegionPath : TermElab := fun stx _ => do
  let index := stx[1].isNatLit?.getD 0
  let z := stx[2].isNatLit?.getD 0
  let data ← evalExpr Certificate.Proposal (mkConst ``Certificate.Proposal) (mkConst ``Certificate.proposal)
  let m := data.macros[index]!
  let code ← evalExpr (Nat → Instr) (← mkArrow (mkConst ``Nat) (mkConst ``Instr)) (mkConst ``Certificate.source)
  let mut state := PureCases.initial m.start m.src (zoneLow z)
  let mut steps := #[]
  for _ in [:128] do
    if state.pc == BitVec.ofNat 64 (4*m.stop) then return toExpr steps.toList
    let i := state.pc.toNat/4
    unless m.start ≤ i && i < m.stop do throwError "region path left its bounds"
    let instruction := code i
    steps := steps.push (RegionStep.mk i instruction)
    state := Arm64.exec instruction state
  throwError "region path exhausted its bound"

syntax (name := targetRegionPath) "shape_target_region%" num : term
open Meta Elab Term in
@[term_elab targetRegionPath] unsafe def elabTargetRegionPath : TermElab := fun stx _ => do
  let data ← evalExpr Certificate.Proposal (mkConst ``Certificate.Proposal) (mkConst ``Certificate.proposal)
  let m := data.macros[(stx[1].isNatLit?.getD 0)]!
  let code ← evalExpr (Nat → Instr) (← mkArrow (mkConst ``Nat) (mkConst ``Instr)) (mkConst ``Certificate.target)
  return toExpr ((List.range (m.targetStop-m.targetStart)).map (fun j => code (m.targetStart+j)))

def AtMachine (base : Addr) : List RegionStep → Arm64.State → Prop
  | [],_ => True
  | item::rest,state => state.pc = base+BitVec.ofNat 64 (4*item.index) ∧
      AtMachine base rest (Arm64.exec item.instruction state)

def AtSteps (base : Addr) (steps : List RegionStep) (state : FragmentV1Machine.State) : Prop :=
  AtMachine base steps state.machine

def stepCode (steps : List RegionStep) : List Instr := steps.map RegionStep.instruction

def stepsCheck (steps : List RegionStep) : Bool := steps.all (fun item =>
  decide (item.index < 4419 ∧ Certificate.source item.index = item.instruction))

theorem steps_located (base : Addr) (steps : List RegionStep) (state : FragmentV1Machine.State)
    (entry : state.entry.input.imageBase = base) (checked : stepsCheck steps = true)
    (positions : AtSteps base steps state) : Word.Located STune.tunedImage (stepCode steps) state := by
  induction steps generalizing state with
  | nil => trivial
  | cons item rest ih =>
    have valid := of_decide_eq_true (List.all_eq_true.mp checked item (List.mem_cons_self))
    have tail : stepsCheck rest = true := by
      apply List.all_eq_true.mpr
      exact fun candidate member => List.all_eq_true.mp checked candidate (List.mem_cons_of_mem _ member)
    refine ⟨⟨item.index,?_,?_,?_⟩,ih (Word.exec item.instruction state) entry tail positions.2⟩
    · rw [STune.DecodeFacts.instruction_count]; exact valid.1
    · have inside : item.index < STune.tunedImage.intentions.length := by rw [STune.DecodeFacts.instruction_count]; exact valid.1
      have found := Lookup.source item.index valid.1
      rw [List.getElem?_eq_getElem inside,Option.getD_some] at found
      rw [List.getElem?_eq_getElem inside,←found,valid.2]
    · rw [entry]; exact positions.1

theorem steps_project (base : Addr) (steps : List RegionStep) (state : FragmentV1Machine.State)
    (entry : state.entry.input.imageBase = base) (checked : stepsCheck steps = true)
    (positions : AtSteps base steps state) :
    project (stepCode steps) state = steps.flatMap (fun item => Certificate.emitted item.index) := by
  induction steps generalizing state with
  | nil => rfl
  | cons item rest ih =>
    have valid := of_decide_eq_true (List.all_eq_true.mp checked item List.mem_cons_self)
    have tail : stepsCheck rest = true := by
      apply List.all_eq_true.mpr
      exact fun candidate member => List.all_eq_true.mp checked candidate (List.mem_cons_of_mem _ member)
    have index := sourceIndex_of_pc state item.index valid.1 (by rw [entry]; exact positions.1)
    change Certificate.emitted (sourceIndex state) ++ project (stepCode rest) (Word.exec item.instruction state) = _
    rw [index,ih (Word.exec item.instruction state) entry tail positions.2]
    rfl

end SShape.Split.Safety
