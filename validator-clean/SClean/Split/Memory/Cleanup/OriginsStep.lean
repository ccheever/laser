import SClean.Split.Memory.Cleanup.OriginsUnknown
import SClean.Split.Memory.Cleanup.OriginsSpecial
import SClean.Split.Memory.Cleanup.OriginsADR

/-!
[inferred] Saved-link origins advance on each checked graph edge. Unknown
stores use actual source scope, and private data copies touch only unprotected
locations; no equality is imposed on dead private payloads.
-- @ref LLP 0002.003#34-producers — join the independent origin cases for the memory cursor.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def OriginsAt (run : Run) (successor : Nat × Nat) (source target : Arm64.State) : Prop :=
  (Links.atRow successor.1 successor.2).reachable = true ∧
    LinksSound.Holds (ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)) run.a.frames
      (Links.atRow successor.1 successor.2) source ∧
    LinksSound.Holds (ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)) run.a.frames
      (Links.atRow successor.1 successor.2) target

theorem origins_step (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair)
    (bound : index < 8985) (coordinates : row.context = context ∧ row.index = index)
    (sourceShape : Position.source index = instruction)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (sourceDemand : Demand.rowCheck row instruction = true)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (form : formCheck instruction next = true)
    (sourcePure : PureForms.check instruction = true) (targetPure : ∀ candidate ∈ next.toList, PureForms.check candidate = true)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) row.live targetRow.live values source.machine target.machine)
    (linkCheck : Links.rowCheck (Links.atRow context index) row = true) (linkForms : Links.forms index = true)
    (scope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken instruction source)
    (checked : Symbolic.step index row.out instruction next values = some result)
    (successor : Nat × Nat) (member : successor ∈ (Demand.Row.successors row)) :
    OriginsAt run successor (Arm64.exec instruction source.machine) (JointInterpretation.optional next target.machine) := by
  have names := ClassifiedOrigins.names (Links.atRow context index) row linkCheck
  have edge := origin_edge (Links.atRow context index) row index coordinates.2 linkCheck pair.reachable
  rw [sourceShape] at edge
  by_cases special : specialOrigin instruction = true
  · rcases special_origin_cases instruction special with ⟨offset,rfl⟩ | ⟨load,offset,rfl⟩
    · exact call_origins run source target context index pair row offset next coordinates.2 bound
        sourceShape targetShape form edge successor member
    · exact saved_link_origins run source target context index pair row load offset next values result
        sourceShape targetShape linkForms edge checked successor member
  · have notSpecial : specialOrigin instruction = false := Bool.eq_false_iff.mpr special
    have ordinary := origin_forms index instruction next sourceShape targetShape linkForms notSpecial
    have paired (compiled : Symbolic.pairedOrdinary instruction next values = some result) :
        OriginsAt run successor (Arm64.exec instruction source.machine) (JointInterpretation.optional next target.machine) :=
      ordinary_origins _ _ run.a.frames _ row source.machine target.machine instruction next values result compiled ordinary.1 ordinary.2
        sourcePure targetPure pair.sourceBase pair.targetBase run.entry.frameNoWrap names pair.sourceOrigins pair.targetOrigins edge successor member
    have control (sourceControl : ControlRows.NonCall instruction)
        (targetControl : ∀ candidate ∈ next.toList, ControlRows.NonCall candidate) :
        OriginsAt run successor (Arm64.exec instruction source.machine) (JointInterpretation.optional next target.machine) :=
      noncall_origins _ _ run.a.frames _ row source.machine target.machine instruction next sourceControl targetControl
        pair.sourceOrigins pair.targetOrigins edge successor member
    cases instruction with
    | branch link offset =>
      cases link with
      | true => contradiction
      | false => exact control (.branch offset) (noncall_list next form)
    | branchCond condition offset => exact control (.condition condition offset) (noncall_list next form)
    | compareBranch width nonzero rt offset =>
      have controls : next.toList.all noncallCheck = true := by
        simp only [formCheck,Bool.and_eq_true] at form
        exact form.2
      exact control (.compare width nonzero rt offset) (noncall_list next controls)
    | testBranch nonzero rt bit offset =>
      have controls : next.toList.all noncallCheck = true := by
        simp only [formCheck,Bool.and_eq_true] at form
        exact form.2
      exact control (.test nonzero rt bit offset) (noncall_list next controls)
    | branchReg register returned =>
      have forms : decide (register=30 ∧ returned=true) = true ∧ next.toList.all noncallCheck = true := by
        simpa only [formCheck,Bool.and_eq_true] using form
      obtain ⟨rfl,rfl⟩ := of_decide_eq_true forms.1
      exact control .returned (noncall_list next forms.2)
    | adr page rt offset =>
      cases page with
      | true => exact paired checked
      | false =>
        exact pool_adr_origins run source target context index pair row rt offset next values result
          ordinary.1 names edge checked successor member
    | memory load size rt rn address =>
      cases address with
      | pre offset => exact paired checked
      | post offset => exact paired checked
      | reg input extend amount => exact paired checked
      | offset offset =>
        by_cases direct : rn = 6
        · subst rn
          exact paired checked
        · have physical : rt.toNat < 31 ∧ rn.toNat < 31 ∧ rt.toNat ≠ 30 ∧ size ≠ .q := by
            simpa only [formCheck,if_neg direct,decide_eq_true_eq] using form
          obtain ⟨rtBound,rnBound,notLink,scalar⟩ := physical
          let input : Fin 31 := ⟨rt.toNat,rtBound⟩
          let base : Fin 31 := ⟨rn.toNat,rnBound⟩
          have rtEq : rt = Recipe.reg input := SPromote.PrivateForm.register rt rtBound
          have rnEq : rn = Recipe.reg base := SPromote.PrivateForm.register rn rnBound
          have nonframe : base.val ≠ 6 := by intro same; exact direct (BitVec.eq_of_toNat_eq same)
          rw [rtEq,rnEq] at sourceDemand scope edge checked ⊢
          exact unknown_origins run source target context index pair row targetRow nextDemand load size input base offset nonframe notLink scalar
            next values result meaning sourceDemand targetDemand names scope edge checked successor member
    | _ => exact paired checked

#print axioms origins_step
end SClean.Split.Memory.Cleanup
