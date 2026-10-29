import SClean.Split.Values.OriginOrdinary
import SClean.Split.Values.OriginForms
import SClean.Split.Values.Machine
import SClean.Split.Values.LiveOperands
import SClean.Split.Values.PositionFacts
import SPromote.PrimitiveMemory

/-!
[inferred] Return-origin meanings advance along each checked graph edge.
Calls and saved-LR copies use actual separate addresses; data writes preserve
protected words without requiring raw equality of those addresses.
-- @ref LLP 0002.003#34-producers — compose the local saved-link invariant needed for terminal values.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.kept Position.point Links.proposal Demand.proposal

def leftOrigin (run : Run) := ControlExecution.origin (BitVec.ofNat 64 run.base) (run.target.machine.x 30)
def rightOrigin (run : Run) := ControlExecution.targetOrigin run.a.imageBase (run.target.machine.x 30)

def NextOrigins (run : Run) (row : Demand.Row) (source target : Arm64.State) : Prop :=
  ∀ next ∈ row.successors, (Links.atRow next.1 next.2).reachable = true ∧
    LinksSound.Holds (leftOrigin run) run.a.frames (Links.atRow next.1 next.2) source ∧
    LinksSound.Holds (rightOrigin run) run.a.frames (Links.atRow next.1 next.2) target

theorem link_edge (facts : Links.Facts) (row : Demand.Row) (instruction : Instr)
    (checked : Links.rowCheck facts row = true) (reachable : facts.reachable = true)
    (source : Position.source row.index = instruction) : Links.edgeCheck facts row instruction = true := by
  simp only [Links.rowCheck,Bool.and_eq_true] at checked
  have control := checked.2
  simp only [reachable,Bool.not_true,Bool.false_or,Bool.and_eq_true] at control
  rw [source] at control
  exact control.1

theorem unchanged_origins (run : Run) (facts : Links.Facts) (row : Demand.Row) (instruction : Instr)
    (source target : Arm64.State) (edge : Links.edgeCheck facts row instruction = true)
    (lookup : ∀ q, Links.after facts row instruction q = SPromote.Abstract.lookup q facts.known)
    (left : LinksSound.Holds (leftOrigin run) run.a.frames facts source)
    (right : LinksSound.Holds (rightOrigin run) run.a.frames facts target) : NextOrigins run row source target := by
  intro next member
  exact JointOrigins.edge _ _ _ facts row instruction source target edge
    (fun q tag known => left q tag (by rw [lookup] at known; exact known))
    (fun q tag known => right q tag (by rw [lookup] at known; exact known)) next member

theorem selected_ordinary (index : Nat) (next : Option Instr)
    (shape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (form : Position.kept index = true → Links.ordinary (Position.target (Position.point index)) = true) :
    ∀ instruction ∈ next.toList, Links.ordinary instruction = true := by
  intro instruction member
  rw [shape] at member
  cases retained : Position.kept index with
  | false => simp only [retained,Bool.false_eq_true,↓reduceIte,Option.toList_none,List.not_mem_nil] at member
  | true =>
    simp only [retained,↓reduceIte,Option.toList_some,List.mem_singleton] at member
    subst instruction
    exact form retained

theorem optional_origins (run : Run) (facts : Links.Facts) (source : Arm64.State) (next : Option Instr)
    (control : ∀ instruction ∈ next.toList, ControlRows.NonCall instruction)
    (holds : LinksSound.Holds (rightOrigin run) run.a.frames facts source) :
    LinksSound.Holds (rightOrigin run) run.a.frames facts (JointInterpretation.optional next source) := by
  cases next with
  | none => exact holds
  | some instruction => exact noncall_origins _ _ _ source instruction (control instruction (by simp)) holds

theorem noncall_next (run : Run) (facts : Links.Facts) (row : Demand.Row)
    (source target : Arm64.State) (instruction : Instr) (next : Option Instr)
    (edge : Links.edgeCheck facts row instruction = true) (control : ControlRows.NonCall instruction)
    (targetControl : ∀ candidate ∈ next.toList, ControlRows.NonCall candidate)
    (left : LinksSound.Holds (leftOrigin run) run.a.frames facts source)
    (right : LinksSound.Holds (rightOrigin run) run.a.frames facts target) :
    NextOrigins run row (Arm64.exec instruction source) (JointInterpretation.optional next target) :=
  unchanged_origins run facts row instruction _ _ edge (noncall_after facts row instruction control)
    (noncall_origins _ _ _ source instruction control left) (optional_origins run facts target next targetControl right)

theorem ordinary_next (run : Run) (facts : Links.Facts) (row : Demand.Row)
    (source target : Arm64.State) (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair)
    (sourceBase : source.x 6 = run.a.frames) (targetBase : target.x 6 = run.a.frames)
    (edge : Links.edgeCheck facts row instruction = true)
    (names : facts.known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (sourceForm : Links.ordinary instruction = true) (targetForm : ∀ candidate ∈ next.toList, Links.ordinary candidate = true)
    (sourcePure : PureForms.check instruction = true) (targetPure : ∀ candidate ∈ next.toList, PureForms.check candidate = true)
    (left : LinksSound.Holds (leftOrigin run) run.a.frames facts source)
    (right : LinksSound.Holds (rightOrigin run) run.a.frames facts target)
    (checked : Symbolic.pairedOrdinary instruction next values = some result) :
    NextOrigins run row (Arm64.exec instruction source) (JointInterpretation.optional next target) := by
  obtain ⟨leftValues,rightValues,leftRun,rightRun⟩ := paired_runs instruction next values result checked
  have leftAfter := ordinary_origins (leftOrigin run) run.a.frames facts source instruction values.source leftValues sourceBase run.entry.frameNoWrap leftRun sourceForm sourcePure names left
  have rightAfter : LinksSound.Holds (rightOrigin run) run.a.frames facts (JointInterpretation.optional next target) := by
    cases next with
    | none => exact right
    | some candidate =>
      exact ordinary_origins (rightOrigin run) run.a.frames facts target candidate values.target rightValues targetBase run.entry.frameNoWrap rightRun
        (targetForm candidate (by simp)) (targetPure candidate (by simp)) names right
  exact unchanged_origins run facts row instruction _ _ edge (ordinary_after facts row instruction values.source leftValues leftRun sourceForm) leftAfter rightAfter

theorem unknown_next (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (load : Bool) (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr)
    (nonframe : rn.val ≠ 6) (ordinary : rt.val ≠ 30) (scalar : size ≠ .q)
    (next : Option Instr) (values result : Symbolic.Pair)
    (sourceDemand : Demand.rowCheck row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) row.live targetRow.live values source.machine target.machine)
    (edge : Links.edgeCheck (Links.atRow context index) row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) = true)
    (names : (Links.atRow context index).known.all (fun pair => SPromote.OriginShape.allowed pair.1) = true)
    (primitive : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken
      (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source)
    (checked : Symbolic.step index row.out (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) next values = some result) :
    NextOrigins run row (Arm64.exec (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) source.machine)
      (JointInterpretation.optional next target.machine) := by
  have lookup q : Links.after (Links.atRow context index) row (.memory load size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) q =
      SPromote.Abstract.lookup q (Links.atRow context index).known := by
    rw [LinksSound.after,SPromote.OriginMemory.after _ _ load size rt rn offset ordinary]
  cases load with
  | false =>
    have operands := store_operands row targetRow nextDemand values result index (sourcePool run.base) (targetPool run.a) run.a.frames source.machine target.machine size rt rn offset nonframe ordinary scalar meaning
      (DemandSound.valid row _ sourceDemand).checked next targetDemand checked
    rw [operands.1]
    have classified := SPromote.PrimitiveMemory.classified run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken source false size rt rn offset nonframe primitive
    have after := ClassifiedOrigins.store (leftOrigin run) (rightOrigin run) run.a.frames (BitVec.ofNat 64 run.base)
      (Links.atRow context index) source.machine target.machine size rt rn offset scalar run.entry.frameNoWrap names classified operands.2.1 pair.sourceOrigins pair.targetOrigins
    exact unchanged_origins run _ row _ _ _ edge lookup after.1 after.2
  | true =>
    have after := ClassifiedOrigins.load (leftOrigin run) (rightOrigin run) run.a.frames (Links.atRow context index)
      source.machine target.machine size rt rn offset scalar ordinary names pair.sourceOrigins pair.targetOrigins
    cases next with
    | none => exact unchanged_origins run _ row _ _ _ edge lookup after.1 pair.targetOrigins
    | some candidate =>
      have notBase : Recipe.reg rn ≠ (6 : Reg) := by
        intro equal
        exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat equal)
      simp only [Symbolic.step,Recipe.reg_toNat] at checked
      rw [if_neg notBase,if_pos ⟨rt.isLt,rn.isLt,scalar⟩] at checked
      try dsimp only at checked
      split at checked
      · rename_i equal
        subst candidate
        exact unchanged_origins run _ row _ _ _ edge lookup after.1 after.2
      · contradiction

theorem origins_step (run : Run) (source target : FragmentV1Machine.State) (context index : Nat)
    (pair : MachinePair run context index source target) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair)
    (coordinates : row.context = context ∧ row.index = index)
    (bound : index < 8985) (sourceShape : Position.source index = instruction)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (sourceDemand : Demand.rowCheck row instruction = true)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (form : formCheck instruction next = true) (linkCheck : Links.rowCheck (Links.atRow context index) row = true)
    (forms : Links.forms index = true)
    (sourcePure : PureForms.check instruction = true) (targetPure : ∀ candidate ∈ next.toList, PureForms.check candidate = true)
    (meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) row.live targetRow.live values source.machine target.machine)
    (primitive : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken instruction source)
    (checked : Symbolic.step index row.out instruction next values = some result) :
    NextOrigins run row (Arm64.exec instruction source.machine) (JointInterpretation.optional next target.machine) := by
  have edge := link_edge (Links.atRow context index) row instruction linkCheck pair.reachable (by rw [coordinates.2]; exact sourceShape)
  have names := ClassifiedOrigins.names (Links.atRow context index) row linkCheck
  have rawForms : FormLogic.check instruction (Position.target (Position.point index)) (Position.kept index) Links.proposal.links = true := by
    rw [←sourceShape,←FormLogic.adapter]
    exact forms
  rcases form_parts instruction _ _ _ rawForms with call | saved | ordinary
  · obtain ⟨offset,rfl⟩ := call
    obtain ⟨targetOffset,nextEq⟩ := call_form offset next form
    have shape : next.isSome = Position.kept index := by rw [targetShape]; cases Position.kept index <;> rfl
    rw [nextEq] at shape
    clear targetShape
    subst next
    intro successor member
    apply JointOrigins.call (leftOrigin run) (rightOrigin run) run.a.frames (Links.atRow context index) row source.machine target.machine offset targetOffset pair.sourceOrigins pair.targetOrigins
    · rw [coordinates.2]
      exact ControlExecution.source_link _ _ _ index pair.sourcePC
    · rw [coordinates.2]
      exact ControlExecution.target_link _ _ _ index bound shape.symm pair.targetPC
    · exact edge
    · exact member
  · obtain ⟨load,offset,rfl,retained,targetEq,aligned,extent⟩ := saved
    have nextEq : next = some (.memory load .x 30 6 (.offset offset)) := by rw [targetShape,retained,targetEq]; rfl
    clear targetShape
    subst next
    let slot : Fin 3238 := ⟨offset.toNat/8,by omega⟩
    have numeric : 8*slot.val = offset.toNat := by dsimp [slot]; omega
    have offsetEq : offset = BitVec.ofNat 64 (8*slot.val) := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    rw [offsetEq] at edge ⊢
    intro successor member
    cases load with
    | true => exact JointOrigins.load _ _ _ _ row source.machine target.machine slot pair.sourceOrigins pair.targetOrigins pair.sourceBase pair.targetBase edge successor member
    | false => exact JointOrigins.store _ _ _ _ row source.machine target.machine slot pair.sourceOrigins pair.targetOrigins pair.sourceBase pair.targetBase run.entry.frameNoWrap edge successor member
  · have targetOrdinary := selected_ordinary index next targetShape ordinary.2
    have plain := ordinary_next run (Links.atRow context index) row source.machine target.machine instruction next values result pair.sourceBase pair.targetBase edge names ordinary.1 targetOrdinary sourcePure targetPure pair.sourceOrigins pair.targetOrigins
    cases instruction with
    | branch link offset =>
      cases link with
      | true => cases ordinary.1
      | false => exact noncall_next run _ row _ _ _ next edge (.branch offset) (noncall_list next form) pair.sourceOrigins pair.targetOrigins
    | branchCond condition offset => exact noncall_next run _ row _ _ _ next edge (.condition condition offset) (noncall_list next form) pair.sourceOrigins pair.targetOrigins
    | compareBranch width nonzero rt offset =>
      have controls : next.toList.all noncallCheck = true := by
        have parts : decide (rt.toNat < 31) = true ∧ next.toList.all noncallCheck = true := by simpa only [formCheck,Bool.and_eq_true] using form
        exact parts.2
      exact noncall_next run _ row _ _ _ next edge (.compare width nonzero rt offset) (noncall_list next controls) pair.sourceOrigins pair.targetOrigins
    | testBranch nonzero rt bit offset =>
      have controls : next.toList.all noncallCheck = true := by
        have parts : decide (rt.toNat < 31) = true ∧ next.toList.all noncallCheck = true := by simpa only [formCheck,Bool.and_eq_true] using form
        exact parts.2
      exact noncall_next run _ row _ _ _ next edge (.test nonzero rt bit offset) (noncall_list next controls) pair.sourceOrigins pair.targetOrigins
    | branchReg rn ret =>
      have parts : decide (rn = 30 ∧ ret = true) = true ∧ next.toList.all noncallCheck = true := by simpa only [formCheck,Bool.and_eq_true] using form
      obtain ⟨rfl,rfl⟩ := of_decide_eq_true parts.1
      exact noncall_next run _ row _ _ _ next edge .returned (noncall_list next parts.2) pair.sourceOrigins pair.targetOrigins
    | adr page rt offset =>
      cases page with
      | true => exact plain checked
      | false =>
        change (if (BitVec.ofNat 64 (4*index)+offset).toNat = 4*8985 ∧ rt.toNat < 31 then
          match next with
          | some (.adr false other otherOffset) =>
            if other = rt ∧ (BitVec.ofNat 64 (4*Position.point index)+otherOffset).toNat = 4*6027 then
              some ⟨Symbolic.update values.source rt.toNat (Symbolic.atom 3 0 0),Symbolic.update values.target rt.toNat (Symbolic.atom 4 0 0)⟩
            else none
          | _ => none else none) = some result at checked
        split at checked
        · rename_i physical
          split at checked
          · rename_i discarded other otherOffset
            split at checked
            · rename_i targetShape
              obtain ⟨sameRegister,_address⟩ := targetShape
              subst other
              let register : Fin 31 := ⟨rt.toNat,physical.2⟩
              have registerEq := SPromote.PrivateForm.register rt physical.2
              have normal := ordinary.1
              rw [registerEq] at normal
              have noLR := adr_ordinary register offset normal
              rw [registerEq] at edge ⊢
              intro successor member
              exact JointOrigins.edge _ _ _ _ row _ _ _ edge
                (by simpa only [LinksSound.after,SPromote.Links.view] using SPromote.AdrBoundary.origin (leftOrigin run) run.a.frames _ (LinksSound.row row) source.machine register offset noLR names pair.sourceOrigins)
                (by simpa only [JointInterpretation.optional,LinksSound.after,Links.after,SPromote.Links.after,SPromote.Links.view] using SPromote.AdrBoundary.origin (rightOrigin run) run.a.frames _ (LinksSound.row row) target.machine register otherOffset noLR names pair.targetOrigins)
                successor member
            · contradiction
          · contradiction
        · contradiction
    | memory load size rt rn address =>
      cases address with
      | offset offset =>
        by_cases direct : rn = 6
        · subst rn; exact plain checked
        · have physical : rt.toNat < 31 ∧ rn.toNat < 31 ∧ rt.toNat ≠ 30 ∧ size ≠ .q := by
            simpa only [formCheck,if_neg direct,decide_eq_true_eq] using form
          have rtBound : rt.toNat < 31 := physical.1
          have rnBound : rn.toNat < 31 := physical.2.1
          let input : Fin 31 := ⟨rt.toNat,rtBound⟩
          let base : Fin 31 := ⟨rn.toNat,rnBound⟩
          have rtEq := SPromote.PrivateForm.register rt rtBound
          have rnEq := SPromote.PrivateForm.register rn rnBound
          have nonframe : base.val ≠ 6 := by intro same; exact direct (BitVec.eq_of_toNat_eq same)
          rw [rtEq,rnEq] at sourceDemand checked edge primitive ⊢
          exact unknown_next run source target context index pair row targetRow nextDemand load size input base offset nonframe physical.2.2.1 physical.2.2.2 next values result sourceDemand targetDemand meaning edge names primitive checked
      | _ => exact plain checked
    | _ => exact plain checked

#print axioms origins_step
end SClean.Split.Values
