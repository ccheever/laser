import SClean.Split.Memory.Cleanup.ControlUses
import SClean.Split.Memory.Cleanup.Sequential
import SClean.Split.Memory.Cleanup.Metadata
import SClean.ReturnSelection
import SClean.Split.Memory.Cleanup.SuccessorSyntax

/-!
[observed] Adapted local helper from the concurrent sc-s4p2b-values
worktree (2026-10-28). [inferred] Independently checked for the memory
induction; no other row theorem or row proof is imported.


[inferred] Local control transitions use interpreted branch operands and
separately relocated saved-link origins. The result is a graph successor or
a root return; it is not the other lane's whole-path control row.
-- @ref LLP 0002.003#34-producers — select actual successors for the value invariant.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept Demand.proposal Links.proposal

def GraphStep (sourceBase targetBase : Addr) (row : Demand.Row) (source target : Arm64.State) : Prop :=
  ∃ next ∈ (Demand.Row.successors row),
    source.pc = sourceBase+BitVec.ofNat 64 (4*next.2) ∧
    target.pc = targetBase+BitVec.ofNat 64 (4*Position.point next.2)

def RootStep (host : Addr) (row : Demand.Row) (instruction : Instr) (source target : Arm64.State) : Prop :=
  instruction = .branchReg 30 true ∧ (Demand.frame row.context).parent = none ∧
    source.pc = host ∧ target.pc = host ∧ target.x 30 = host

theorem branch_accepted (index : Nat) (after : List Nat) (instruction : Instr) (next : Option Instr)
    (values result : Symbolic.Pair) (control : dataInstruction instruction = false)
    (checked : Symbolic.step index after instruction next values = some result) :
    Symbolic.branchCheck index instruction next values = true := by
  cases instruction <;> simp only [dataInstruction] at control <;> try contradiction
  all_goals
    change (if Symbolic.branchCheck index _ next values then _ else none) = some result at checked
    split at checked
    · assumption
    · contradiction

theorem graph_data (sourceBase targetBase : Addr) (row : Demand.Row) (instruction : Instr)
    (next : Option Instr) (index context : Nat) (values result : Symbolic.Pair) (source target : Arm64.State)
    (coordinates : row.context = context ∧ row.index = index)
    (demand : DemandSound.Valid row instruction) (data : dataInstruction instruction = true)
    (bound : index < 8985) (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (shape : next.isSome = Position.kept index)
    (checked : Symbolic.step index row.out instruction next values = some result) :
    GraphStep sourceBase targetBase row (Arm64.exec instruction source) (JointInterpretation.optional next target) := by
  have successor : (context,index+1) ∈ (Demand.Row.successors row) := by
    rw [demand.successors]
    cases instruction <;> simp only [dataInstruction] at data <;> try contradiction
    all_goals change (context,index+1) ∈ [(row.context,row.index+1)]
    all_goals rw [coordinates.1,coordinates.2]
    all_goals exact List.mem_singleton.mpr rfl
  have pcs := data_sequential sourceBase targetBase index instruction next row.out values result source target bound sourcePC targetPC shape data checked
  exact ⟨(context,index+1),successor,pcs⟩

theorem graph_branch (sourceBase targetBase : Addr) (row : Demand.Row) (index context : Nat)
    (source target : Arm64.State) (link : Bool) (offset : Addr) (next : Option Instr)
    (coordinates : row.context = context ∧ row.index = index)
    (demand : DemandSound.Valid row (.branch link offset))
    (bound : index < 8985) (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (sourceShape : Position.source index = .branch link offset)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (aligned : branchAligned index (.branch link offset) = true)
    (child : childPresent context index (.branch link offset) = true) :
    GraphStep sourceBase targetBase row (Arm64.exec (.branch link offset) source) (JointInterpretation.optional next target) := by
  obtain ⟨retained,nextEq⟩ := rigid_shape index bound _ next sourceShape targetShape rfl
  simp only [Position.relocate] at nextEq
  rw [nextEq]
  let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have aligned : (BitVec.ofNat 64 (4*index)+offset).toNat%4 = 0 := of_decide_eq_true aligned
  have address := aligned_destination index offset aligned
  have successor : ∃ childContext, (childContext,destination) ∈ (Demand.Row.successors row) := by
    rw [demand.successors]
    cases link with
    | false =>
      change ∃ called, (called,destination) ∈ [(row.context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
      rw [coordinates.1,coordinates.2]
      exact ⟨context,List.mem_singleton.mpr rfl⟩
    | true =>
      rw [call_successors,coordinates.1,coordinates.2]
      cases found : Demand.child context index with
      | none => simp only [childPresent,found,Option.isSome_none] at child; contradiction
      | some called => exact ⟨called,List.mem_singleton.mpr rfl⟩
  obtain ⟨called,member⟩ := successor
  have nextBound := (valid_coordinate called destination (demand.edges _ member).1).2.2.2.1
  have pcs := MappedControl.branch sourceBase targetBase index destination offset source target link sourcePC targetPC nextBound address
  exact ⟨(called,destination),member,pcs⟩

theorem graph_condition (sourceBase targetBase frame : Addr) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (index context : Nat) (values : Symbolic.Pair) (environment : Environment)
    (source target : Arm64.State) (condition : BitVec 4) (offset : Addr) (next : Option Instr)
    (coordinates : row.context = context ∧ row.index = index)
    (demand : DemandSound.Valid row (.branchCond condition offset))
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (related : JointRows.Related row.live targetRow.live values environment frame source target)
    (bound : index < 8985) (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (sourceShape : Position.source index = .branchCond condition offset)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (aligned : branchAligned index (.branchCond condition offset) = true)
    (accepted : Symbolic.branchCheck index (.branchCond condition offset) next values = true) :
    GraphStep sourceBase targetBase row (Arm64.exec (.branchCond condition offset) source) (JointInterpretation.optional next target) := by
  obtain ⟨retained,nextEq⟩ := rigid_shape index bound _ next sourceShape targetShape rfl
  simp only [Position.relocate] at nextEq
  rw [nextEq] at targetDemand accepted ⊢
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked row nextDemand targetRow _ targetDemand
  have flags := ControlSelection.flags row.live targetRow.live values environment frame source target related
    (condition_live row condition offset demand.checked)
    (condition_live (TargetEffects.row row targetRow effect) condition _ targetEffects) (by
      simpa only [Symbolic.branchCheck] using accepted)
  let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have member (selected : Nat) (present : selected ∈ [index+1,destination]) : (context,selected) ∈ (Demand.Row.successors row) := by
    rw [demand.successors]
    change (context,selected) ∈ [(row.context,row.index+1),(row.context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    rw [coordinates.1,coordinates.2]
    rcases List.mem_cons.mp present with rfl | rest
    · exact List.mem_cons_self
    · have same := List.mem_singleton.mp rest
      subst selected
      exact List.mem_cons_of_mem _ (List.mem_singleton.mpr rfl)
  have targetMember := member destination (by simp)
  have nextBound := (valid_coordinate context destination (demand.edges _ targetMember).1).2.2.2.1
  have address := aligned_destination index offset (of_decide_eq_true aligned)
  have pcs := MappedControl.conditional sourceBase targetBase index destination offset source target condition sourcePC targetPC bound retained nextBound address flags
  refine ⟨(context,if Arm64.condition source.flags condition then destination else index+1),member _ ?_,pcs⟩
  split <;> simp

theorem graph_compare (sourceBase targetBase frame : Addr) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (index context : Nat) (values : Symbolic.Pair) (environment : Environment)
    (source target : Arm64.State) (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr) (next : Option Instr)
    (ordinary : register.val ≠ 30) (coordinates : row.context = context ∧ row.index = index)
    (demand : DemandSound.Valid row (.compareBranch width nonzero (Recipe.reg register) offset))
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (related : JointRows.Related row.live targetRow.live values environment frame source target)
    (bound : index < 8985) (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (sourceShape : Position.source index = .compareBranch width nonzero (Recipe.reg register) offset)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (aligned : branchAligned index (.compareBranch width nonzero (Recipe.reg register) offset) = true)
    (accepted : Symbolic.branchCheck index (.compareBranch width nonzero (Recipe.reg register) offset) next values = true) :
    GraphStep sourceBase targetBase row (Arm64.exec (.compareBranch width nonzero (Recipe.reg register) offset) source) (JointInterpretation.optional next target) := by
  have sourceLive := compare_live row width nonzero register offset ordinary demand.checked
  have shapes := compare_shape index bound width nonzero (Recipe.reg register) offset next sourceShape targetShape
  rcases shapes with ⟨removed,rfl⟩ | ⟨retained,same | same⟩
  · have actual := ControlSelection.removed_compare (fun q => q ∈ row.live ∨ q = 33) values environment frame source register width nonzero index offset related.1 (Or.inl sourceLive) accepted
    have member : (context,index+1) ∈ (Demand.Row.successors row) := by
      rw [demand.successors]
      change (context,index+1) ∈ ((if Position.kept row.index then
        [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·))
      rw [coordinates.1,coordinates.2,removed]
      exact List.mem_singleton.mpr rfl
    refine ⟨(context,index+1),member,?_,?_⟩
    · rw [actual,sourcePC]
      exact MappedControl.source_next sourceBase index
    · exact targetPC.trans (ControlExecution.deleted targetBase index bound removed)
  · rw [same] at targetDemand accepted ⊢
    obtain ⟨effect,targetEffects⟩ := TargetEffects.checked row nextDemand targetRow _ targetDemand
    have targetLive := compare_live (TargetEffects.row row targetRow effect) width nonzero register _ ordinary targetEffects
    have equal := JointValues.register row.live targetRow.live values environment frame source target related register sourceLive targetLive (by simpa [Symbolic.branchCheck,Recipe.reg_toNat,register.isLt] using accepted)
    have readEqual : source.read width (Recipe.reg register) = target.read width (Recipe.reg register) := by
      simp only [Arm64.State.read,Recipe.read_reg,equal]
    let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
    have member (selected : Nat) (present : selected ∈ [index+1,destination]) : (context,selected) ∈ (Demand.Row.successors row) := by
      rw [demand.successors]
      change (context,selected) ∈ ((if Position.kept row.index then
        [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·))
      rw [coordinates.1,coordinates.2,retained]
      exact List.mem_map.mpr ⟨selected,present,rfl⟩
    have nextBound := (valid_coordinate context destination (demand.edges _ (member destination (by simp))).1).2.2.2.1
    have pcs := MappedControl.comparison sourceBase targetBase index destination offset source target width nonzero (Recipe.reg register) sourcePC targetPC bound retained nextBound
      (aligned_destination index offset (of_decide_eq_true aligned)) readEqual
    refine ⟨(context,if ((source.read width (Recipe.reg register) != 0) == nonzero) then destination else index+1),member _ ?_,pcs⟩
    split <;> simp
  · rw [same] at targetDemand accepted ⊢
    let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
    have member : (context,destination) ∈ (Demand.Row.successors row) := by
      rw [demand.successors]
      change (context,destination) ∈ ((if Position.kept row.index then
        [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·))
      rw [coordinates.1,coordinates.2,retained]
      exact List.mem_map.mpr ⟨destination,List.mem_cons_of_mem _ (List.mem_singleton.mpr rfl),rfl⟩
    have nextBound := (valid_coordinate context destination (demand.edges _ member).1).2.2.2.1
    have actual := ControlSelection.unconditional_compare (fun q => q ∈ row.live ∨ q = 33) values environment frame source register width nonzero index offset _ related.1 (Or.inl sourceLive) accepted
    refine ⟨(context,destination),member,?_,?_⟩
    · rw [actual,sourcePC]
      exact MappedControl.source_relative sourceBase index destination offset (aligned_destination index offset (of_decide_eq_true aligned))
    · change target.pc+Position.displacement index offset = _
      rw [targetPC]
      exact ControlExecution.relative targetBase index destination offset nextBound (aligned_destination index offset (of_decide_eq_true aligned))

theorem graph_test (sourceBase targetBase frame : Addr) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (index context : Nat) (values : Symbolic.Pair) (environment : Environment)
    (source target : Arm64.State) (nonzero : Bool) (register : Fin 31) (bit : Nat) (offset : Addr) (next : Option Instr)
    (ordinary : register.val ≠ 30) (coordinates : row.context = context ∧ row.index = index)
    (demand : DemandSound.Valid row (.testBranch nonzero (Recipe.reg register) bit offset))
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (related : JointRows.Related row.live targetRow.live values environment frame source target)
    (bound : index < 8985) (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (sourceShape : Position.source index = .testBranch nonzero (Recipe.reg register) bit offset)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (aligned : branchAligned index (.testBranch nonzero (Recipe.reg register) bit offset) = true)
    (accepted : Symbolic.branchCheck index (.testBranch nonzero (Recipe.reg register) bit offset) next values = true) :
    GraphStep sourceBase targetBase row (Arm64.exec (.testBranch nonzero (Recipe.reg register) bit offset) source) (JointInterpretation.optional next target) := by
  obtain ⟨retained,nextEq⟩ := rigid_shape index bound _ next sourceShape targetShape rfl
  simp only [Position.relocate] at nextEq
  rw [nextEq] at targetDemand accepted ⊢
  obtain ⟨effect,targetEffects⟩ := TargetEffects.checked row nextDemand targetRow _ targetDemand
  have equal := JointValues.register row.live targetRow.live values environment frame source target related register
    (test_live row nonzero register bit offset ordinary demand.checked)
    (test_live (TargetEffects.row row targetRow effect) nonzero register bit _ ordinary targetEffects) (by
      simpa [Symbolic.branchCheck,Recipe.reg_toNat,register.isLt] using accepted)
  have readEqual : source.readX (Recipe.reg register) = target.readX (Recipe.reg register) := by simp only [Recipe.read_reg,equal]
  let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have member (selected : Nat) (present : selected ∈ [index+1,destination]) : (context,selected) ∈ (Demand.Row.successors row) := by
    rw [demand.successors]
    change (context,selected) ∈ [(row.context,row.index+1),(row.context,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4)]
    rw [coordinates.1,coordinates.2]
    rcases List.mem_cons.mp present with rfl | rest
    · exact List.mem_cons_self
    · have same := List.mem_singleton.mp rest
      subst selected
      exact List.mem_cons_of_mem _ (List.mem_singleton.mpr rfl)
  have nextBound := (valid_coordinate context destination (demand.edges _ (member destination (by simp))).1).2.2.2.1
  have pcs := MappedControl.test sourceBase targetBase index destination offset source target nonzero (Recipe.reg register) bit sourcePC targetPC bound retained nextBound
    (aligned_destination index offset (of_decide_eq_true aligned)) readEqual
  refine ⟨(context,if ((source.readX (Recipe.reg register)).getLsbD bit == nonzero) then destination else index+1),member _ ?_,pcs⟩
  split <;> simp

theorem graph_return (sourceBase targetBase frame host : Addr) (row : Demand.Row) (index : Nat)
    (source target : Arm64.State) (next : Option Instr)
    (coordinate : row.index = index) (demand : DemandSound.Valid row (.branchReg 30 true))
    (sourceShape : Position.source index = .branchReg 30 true)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (bound : index < 8985) (linkCheck : Links.rowCheck (Links.atRow row.context index) row = true)
    (reachable : (Links.atRow row.context index).reachable = true)
    (left : LinksSound.Holds (ControlExecution.origin sourceBase host) frame (Links.atRow row.context index) source)
    (right : LinksSound.Holds (ControlExecution.targetOrigin targetBase host) frame (Links.atRow row.context index) target) :
    GraphStep sourceBase targetBase row (Arm64.exec (.branchReg 30 true) source) (JointInterpretation.optional next target) ∨
      RootStep host row (.branchReg 30 true) (Arm64.exec (.branchReg 30 true) source) (JointInterpretation.optional next target) := by
  obtain ⟨retained,nextEq⟩ := rigid_shape index bound _ next sourceShape targetShape rfl
  simp only [Position.relocate] at nextEq
  rw [nextEq]
  have known := ReturnSelection.checked _ row linkCheck reachable (by rw [coordinate]; exact sourceShape)
  have pcs := ReturnSelection.mapped sourceBase targetBase host frame _ source target _ left right known
  cases parent : (Demand.frame row.context).parent with
  | none =>
    have zero : SPromote.Abstract.lookup 30 (Links.atRow row.context index).known = some 0 := by simpa only [parent,Option.map_none,Option.getD_none] using known
    have link := right 30 0 zero
    refine Or.inr ⟨rfl,parent,?_,?_,?_⟩
    · simpa only [parent,Option.map_none,Option.getD_none,↓reduceIte] using pcs.1
    · simpa only [JointInterpretation.optional,parent,Option.map_none,Option.getD_none,↓reduceIte] using pcs.2
    · simpa [JointInterpretation.optional,Arm64.exec,ControlExecution.targetOrigin,SPromote.Links.view,SPromote.WordView.view] using link
  | some called =>
    obtain ⟨caller,call⟩ := called
    have member : (caller,call+1) ∈ (Demand.Row.successors row) := by
      rw [demand.successors]
      rw [return_successors,parent]
      exact List.mem_singleton.mpr rfl
    refine Or.inl ⟨(caller,call+1),member,?_,?_⟩
    · simpa only [parent,Option.map_some,Option.getD_some,show call+1 ≠ 0 by omega,↓reduceIte] using pcs.1
    · simpa only [JointInterpretation.optional,parent,Option.map_some,Option.getD_some,show call+1 ≠ 0 by omega,↓reduceIte] using pcs.2

theorem local_control (sourceBase targetBase frame host : Addr) (row : Demand.Row) (targetRow : TargetDemand.Row)
    (nextDemand : List Nat) (index context : Nat) (instruction : Instr) (next : Option Instr)
    (values result : Symbolic.Pair) (source target : Arm64.State)
    (coordinates : row.context = context ∧ row.index = index)
    (sourceDemand : Demand.rowCheck row instruction = true)
    (targetDemand : TargetDemand.rowCheck row nextDemand targetRow next = true)
    (meaning : Meaning frame (sourceBase+35940) (targetBase+24108) row.live targetRow.live values source target)
    (bound : index < 8985) (sourcePC : source.pc = sourceBase+BitVec.ofNat 64 (4*index))
    (targetPC : target.pc = targetBase+BitVec.ofNat 64 (4*Position.point index))
    (sourceShape : Position.source index = instruction)
    (targetShape : next = if Position.kept index then some (Position.target (Position.point index)) else none)
    (inputs : controlInputs instruction = true) (aligned : branchAligned index instruction = true)
    (child : childPresent context index instruction = true) (form : formCheck instruction next = true)
    (linkCheck : Links.rowCheck (Links.atRow context index) row = true)
    (reachable : (Links.atRow context index).reachable = true)
    (left : LinksSound.Holds (ControlExecution.origin sourceBase host) frame (Links.atRow context index) source)
    (right : LinksSound.Holds (ControlExecution.targetOrigin targetBase host) frame (Links.atRow context index) target)
    (checked : Symbolic.step index row.out instruction next values = some result) :
    GraphStep sourceBase targetBase row (Arm64.exec instruction source) (JointInterpretation.optional next target) ∨
      RootStep host row instruction (Arm64.exec instruction source) (JointInterpretation.optional next target) := by
  have demand := DemandSound.valid row instruction sourceDemand
  by_cases data : dataInstruction instruction = true
  · have shape : next.isSome = Position.kept index := by rw [targetShape]; cases Position.kept index <;> rfl
    exact Or.inl (graph_data sourceBase targetBase row instruction next index context values result source target coordinates demand data bound sourcePC targetPC shape checked)
  · have control : dataInstruction instruction = false := Bool.eq_false_iff.mpr data
    have accepted := branch_accepted index row.out instruction next values result control checked
    obtain ⟨environment,_bases,related⟩ := meaning
    cases instruction with
    | branch link offset =>
      exact Or.inl (graph_branch sourceBase targetBase row index context source target link offset next coordinates demand bound sourcePC targetPC sourceShape targetShape aligned child)
    | branchCond condition offset =>
      exact Or.inl (graph_condition sourceBase targetBase frame row targetRow nextDemand index context values environment source target condition offset next coordinates demand targetDemand related bound sourcePC targetPC sourceShape targetShape aligned accepted)
    | compareBranch width nonzero rt offset =>
      have physical : rt.toNat < 31 ∧ rt.toNat ≠ 30 := of_decide_eq_true inputs
      let register : Fin 31 := ⟨rt.toNat,physical.1⟩
      have registerEq := SPromote.PrivateForm.register rt physical.1
      rw [registerEq] at demand sourceShape aligned accepted ⊢
      exact Or.inl (graph_compare sourceBase targetBase frame row targetRow nextDemand index context values environment source target width nonzero register offset next physical.2 coordinates demand targetDemand related bound sourcePC targetPC sourceShape targetShape aligned accepted)
    | testBranch nonzero rt bit offset =>
      have physical : rt.toNat < 31 ∧ rt.toNat ≠ 30 := of_decide_eq_true inputs
      let register : Fin 31 := ⟨rt.toNat,physical.1⟩
      have registerEq := SPromote.PrivateForm.register rt physical.1
      rw [registerEq] at demand sourceShape aligned accepted ⊢
      exact Or.inl (graph_test sourceBase targetBase frame row targetRow nextDemand index context values environment source target nonzero register bit offset next physical.2 coordinates demand targetDemand related bound sourcePC targetPC sourceShape targetShape aligned accepted)
    | branchReg rn ret =>
      have shape : rn = 30 ∧ ret = true := by
        have form : decide (rn = 30 ∧ ret = true) = true ∧ next.toList.all noncallCheck = true := by
          simpa only [formCheck,Bool.and_eq_true] using form
        exact of_decide_eq_true form.1
      obtain ⟨rfl,rfl⟩ := shape
      apply graph_return sourceBase targetBase frame host row index source target next coordinates.2 demand sourceShape targetShape bound
      all_goals simpa only [coordinates.1] using (by assumption)
    | _ => contradiction

#print axioms local_control
#print axioms graph_branch
#print axioms graph_condition
end SClean.Split.Memory.Cleanup
