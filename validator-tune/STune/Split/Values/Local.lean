import STune.Split.Values.MemoryRows
import STune.Split.Values.LinkRows
import STune.Split.Values.ADRRows
import STune.Split.Values.ControlRows
import STune.Split.Values.SiteFacts
import STune.Split.Values.ConditionalRows
import STune.Split.Values.MemoryCheckSound

/-!
[inferred] The actual local interpreter consumes only checked instruction
forms, actual source footprints, and independently justified machine fields.
-- @ref LLP 0002.003#34-producers — interpret one checked tuned recipe on actual machines.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal

theorem fallback_adapter (instruction : Instr) (next : Option Instr) (values : Symbolic.Pair) :
    Replay.fallback instruction next values = (do
      let left ← Symbolic.scalar instruction values.source
      let right ← optionalScalar next values.target
      pure (Symbolic.Pair.mk left right)) := by
  cases next <;> rfl

theorem fallback_row (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values result : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (instruction : Instr) (next : Option Instr)
    (sourceForm : instructionForm instruction = true)
    (targetForm : ∀ candidate ∈ next.toList, instructionForm candidate = true)
    (checked : Replay.fallback instruction next values = some result) :
    Meaning run.a.imageBase result (Word.exec instruction source).machine (optional next target).machine ∧
      DataAfter run (Word.exec instruction source) (optional next target) := by
  rw [fallback_adapter] at checked
  cases first : Symbolic.scalar instruction values.source with
  | none => simp only [first,Bind.bind,Option.bind] at checked; contradiction
  | some left =>
    cases second : optionalScalar next values.target with
    | none => simp only [first,second,Bind.bind,Option.bind] at checked; contradiction
    | some right =>
      simp only [first,second,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
      subst result
      apply scalar_row run index source target pair values meaning instruction next left right
        (scalar_instruction_form instruction values.source left sourceForm first) ?_ first second
      intro candidate member
      cases next with
      | none => contradiction
      | some proposed =>
        have same : candidate = proposed := by simpa only [Option.toList_some,List.mem_singleton] using member
        subst candidate
        exact scalar_instruction_form proposed values.target right (targetForm proposed (by simp)) second

theorem local_row (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values result : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine)
    (instruction : Instr) (next : Option Instr) (bound : index < 6027)
    (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (extra : extraSite index = true) (parity : linkParity instruction next = true)
    (stableSource : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.source q))
    (stableTarget : ∀ q, Ordinary q → SClean.Interpretation.Stable index (values.target q))
    (safe : ∀ event ∈ Lower.accesses instruction source.machine, FragmentV1Machine.AccessAllowed source event)
    (primitive : SourceReads.Primitive run.a instruction source)
    (checked : Replay.step index instruction next values = some result) :
    Meaning run.a.imageBase result (Word.exec instruction source).machine (optional next target).machine ∧
      DataAfter run (Word.exec instruction source) (optional next target) := by
  have forms := extra_forms index instruction next actual selection extra
  have sourceForm := forms.1
  have targetForm := forms.2.1
  have rigid := forms.2.2
  cases instruction with
  | memory load size rt rn mode =>
    cases next with
    | none =>
      cases load with
      | false => rw [Replay.store_deleted_eq] at checked; contradiction
      | true =>
        rw [Replay.load_deleted_eq] at checked
        cases Option.some.inj checked
        by_cases link : rt = 30
        · subst rt
          have form := sourceForm
          simp only [instructionForm,↓reduceIte] at form
          cases mode with
          | offset offset =>
            obtain ⟨rfl,rfl,_member⟩ := of_decide_eq_true form
            have impossible := rigid true offset rfl
            contradiction
          | _ => contradiction
        · exact deleted_load run index source target pair values meaning size rt rn mode sourceForm link stableSource stableTarget
    | some proposed =>
      cases proposed with
      | memory other width dst base addr =>
        rw [Replay.memory_eq] at checked
        obtain ⟨loadEq,widthEq,term,leftAddress,rightAddress,payload,resultEq⟩ :=
          memory_checked index load size rt rn mode other width dst base addr values result checked
        subst other
        subst width
        subst result
        by_cases link : rt = 30
        · subst rt
          have form := sourceForm
          simp only [instructionForm,↓reduceIte] at form
          cases mode with
          | offset offset =>
            obtain ⟨rfl,rfl,member⟩ := of_decide_eq_true form
            have fixed := rigid load offset rfl
            cases Option.some.inj fixed
            exact saved_link run index source target pair values meaning load offset member safe
          | _ => contradiction
        · have same : (rt = 30) = (dst = 30) := of_decide_eq_true parity
          have targetOrdinary : dst ≠ 30 := fun equal => link (Eq.mpr same equal)
          exact ordinary_memory run index source target pair values meaning load size rt rn dst base mode addr term
            sourceForm (targetForm _ (by simp)) link targetOrdinary stableSource stableTarget leftAddress rightAddress payload primitive
      | _ => rw [Replay.memory_other_eq _ _ _ _ _ _ _ _ rfl] at checked; contradiction
  | adr page rd offset =>
    cases page with
    | true =>
      rw [Replay.nonspecial_eq index _ next values rfl] at checked
      exact fallback_row run index source target pair values result meaning _ next sourceForm targetForm checked
    | false =>
      have sourceParts : rd.toNat < 31 ∧ rd.toNat ≠ 6 ∧ rd.toNat ≠ 30 := of_decide_eq_true sourceForm
      have sourceOrdinary : rd ≠ 30 := by intro equal; exact sourceParts.2.2 (by rw [equal]; rfl)
      cases next with
      | none =>
        rw [Replay.adr_deleted_eq] at checked
        cases Option.some.inj checked
        exact deleted_adr run index source target pair values meaning rd offset sourceOrdinary actual
      | some proposed =>
        cases proposed with
        | adr page dest other =>
          cases page with
          | true => rw [Replay.adr_other_eq _ _ _ _ _ rfl] at checked; contradiction
          | false =>
            rw [Replay.adr_eq] at checked
            unfold Replay.adr at checked
            dsimp only at checked
            split at checked
            · contradiction
            · rename_i pool
              cases Option.some.inj checked
              have targetParts : dest.toNat < 31 ∧ dest.toNat ≠ 6 ∧ dest.toNat ≠ 30 :=
                of_decide_eq_true (targetForm (.adr false dest other) (by simp))
              have targetOrdinary : dest ≠ 30 := by intro equal; exact targetParts.2.2 (by rw [equal]; rfl)
              have control := control_site index bound
              unfold Checker.control at control
              rw [actual,←selection] at control
              have offsetEq : other = Certificate.displacement index offset := of_decide_eq_true control
              exact retained_adr run index source target pair values meaning rd dest offset other sourceOrdinary targetOrdinary pool offsetEq
        | _ => rw [Replay.adr_other_eq _ _ _ _ _ rfl] at checked; contradiction
  | branch link offset =>
    cases next with
    | none => rw [Replay.branch_none_eq] at checked; contradiction
    | some proposed =>
      cases proposed with
      | branch targetLink other =>
        cases link <;> cases targetLink
        · rw [Replay.branch_eq] at checked
          cases Option.some.inj checked
          exact control_row run index source target pair values meaning _ _ rfl (by
            intro candidate member
            have same : candidate = .branch false other := by
              simpa only [Option.toList_some,List.mem_singleton] using member
            subst candidate
            rfl)
        · have impossible := Replay.branch_mismatch_eq index false offset other values
          simp only [Bool.not_false] at impossible
          rw [impossible] at checked
          contradiction
        · have impossible := Replay.branch_mismatch_eq index true offset other values
          simp only [Bool.not_true] at impossible
          rw [impossible] at checked
          contradiction
        · rw [Replay.call_eq] at checked
          cases Option.some.inj checked
          exact call_row run index source target pair values meaning bound (selected_some index _ selection) offset other
      | _ => rw [Replay.branch_other_eq _ _ _ _ _ rfl] at checked; contradiction
  | branchCond condition offset | compareBranch width nonzero register offset | testBranch nonzero register bit offset =>
    rw [Replay.conditional_eq index _ next values rfl] at checked
    exact conditional_row run index source target pair values result meaning _ next checked
  | branchReg rn returned =>
    obtain ⟨rfl,rfl⟩ := of_decide_eq_true sourceForm
    cases next with
    | none => rw [Replay.return_none_eq] at checked; contradiction
    | some proposed =>
      cases proposed with
      | branchReg rn returned =>
        have parts : rn = 30 ∧ returned = true := of_decide_eq_true (targetForm (.branchReg rn returned) (by simp))
        rcases parts with ⟨rfl,rfl⟩
        rw [Replay.return_eq] at checked
        cases Option.some.inj checked
        exact control_row run index source target pair values meaning _ _ rfl (by
          intro candidate member
          have same : candidate = .branchReg 30 true := by
            simpa only [Option.toList_some,List.mem_singleton] using member
          subst candidate
          rfl)
      | _ => rw [Replay.return_other_eq _ _ _ rfl] at checked; contradiction
  | _ =>
    rw [Replay.nonspecial_eq index _ next values rfl] at checked
    exact fallback_row run index source target pair values result meaning _ next sourceForm targetForm checked

#print axioms local_row
end STune.Split.Values
