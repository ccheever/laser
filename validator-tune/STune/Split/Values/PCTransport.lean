import STune.Split.Values.PCAlgebra
import STune.Split.Values.SiteFacts
import STune.Split.Values.Local

/-!
[inferred] Actual branch tests use the two independent scalar meanings. Saved
returns use origins rather than equality of compacted code addresses.
-- @ref LLP 0002.003#34-producers — transport actual source-selected PCs through every recipe.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal

def GraphStep (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop :=
  ∃ next ∈ nexts index, source.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*next) ∧
    target.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*Certificate.point next)

structure RootStep (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State) : Prop where
  instruction : Certificate.source index = .branchReg 30 true
  bound : index < 1251
  exits : nexts index = []
  sourceReturn : source.machine.pc = run.target.machine.x 30
  targetReturn : target.machine.pc = run.target.machine.x 30
  link : target.machine.x 30 = run.target.machine.x 30

theorem pair_source_index (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 6027) : STune.sourceIndex source = index := by
  have entryBase : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
  exact STune.sourceIndex_of_pc source index bound (by rw [entryBase]; exact pair.sourcePC)

theorem selected_none (index : Nat) (selection : none = Certificate.selected index) : Certificate.kept index = false := by
  cases kept : Certificate.kept index with
  | false => rfl
  | true => unfold Certificate.selected at selection; rw [kept] at selection; contradiction

theorem data_edges (index : Nat) (instruction : Instr) (data : Checker.internal instruction = true) :
    directNext index instruction = if index+1 < 6027 then [index+1] else [] := by
  cases instruction <;> simp only [Checker.internal] at data <;> first | contradiction | rfl

theorem data_nonreturn (instruction : Instr) (data : Checker.internal instruction = true) : notReturn instruction = true := by
  cases instruction <;> simp only [Checker.internal] at data <;> first | contradiction | rfl

theorem conditional_nonreturn (instruction : Instr) (condition : isConditional instruction = true) : notReturn instruction = true := by
  cases instruction <;> simp only [isConditional] at condition <;> first | contradiction | rfl

theorem conditional_edges (index : Nat) (instruction : Instr) (offset : Addr)
    (condition : isConditional instruction = true) (relative : branchOffset instruction = some offset) :
    directNext index instruction = [index+1,(BitVec.ofNat 64 (4*index)+offset).toNat/4] := by
  cases instruction <;> simp only [isConditional] at condition <;> try contradiction
  all_goals cases Option.some.inj relative
  all_goals rfl

theorem graph_data (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (instruction : Instr) (next : Option Instr)
    (bound : index < 6027) (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (flow : FlowValid index) (data : Checker.internal instruction = true) :
    GraphStep run index (Word.exec instruction source) (optional next target) := by
  have nextBound := nonterminal index instruction bound actual (data_nonreturn instruction data)
  have edges := source_edges index instruction actual (data_nonreturn instruction data) flow.edges
  have member : index+1 ∈ nexts index := by
    rw [edges,data_edges index instruction data,if_pos nextBound]
    simp
  refine ⟨index+1,member,?_,?_⟩
  · change (Arm64.exec instruction source.machine).pc = _
    rw [sequential_pc instruction source.machine data,pair.sourcePC,advance]
  · have targetData := kind_data index instruction next actual selection data flow.kind
    cases next with
    | none =>
      change target.machine.pc = _
      rw [pair.targetPC]
      exact deleted_advance run.a.imageBase index bound (selected_none index selection)
    | some candidate =>
      change (Arm64.exec candidate target.machine).pc = _
      rw [sequential_pc candidate target.machine (targetData candidate (by simp)),pair.targetPC]
      exact Links.sequential run.a.imageBase index bound (selected_some index candidate selection)

theorem branch_pc (state : Arm64.State) (link : Bool) (offset : Addr) :
    (Arm64.exec (.branch link offset) state).pc = state.pc+offset := by cases link <;> rfl

theorem graph_branch (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (link : Bool) (offset : Addr) (next : Option Instr)
    (actual : Certificate.source index = .branch link offset) (selection : next = Certificate.selected index)
    (flow : FlowValid index) :
    GraphStep run index (Word.exec (.branch link offset) source) (optional next target) := by
  let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have edges := source_edges index (.branch link offset) actual rfl flow.edges
  have member : destination ∈ nexts index := by rw [edges]; exact List.mem_singleton.mpr rfl
  have bound := flow.bounds destination member
  have aligned := source_aligned index (.branch link offset) offset actual rfl flow.aligned
  have bytes : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*destination := by
    have identity := Nat.mod_add_div (BitVec.ofNat 64 (4*index)+offset).toNat 4
    rw [aligned, Nat.zero_add] at identity
    exact identity.symm
  obtain ⟨proposed,chosen⟩ := kind_branch index link offset next actual selection flow.kind
  obtain ⟨candidate,newOffset,other,relative,transport⟩ := relative_offset index (.branch link offset) next offset actual selection rfl flow.relative
  have same : candidate = .branch link proposed := Option.some.inj (other.symm.trans chosen)
  subst candidate
  have sameOffset : proposed = newOffset := Option.some.inj relative
  rw [sameOffset] at chosen
  refine ⟨destination,member,?_,?_⟩
  · change (Arm64.exec (.branch link offset) source.machine).pc = _
    rw [branch_pc]
    exact source_relative run.a.imageBase source.machine index destination offset pair.sourcePC bytes
  · rw [chosen]
    change (Arm64.exec (.branch link newOffset) target.machine).pc = _
    rw [branch_pc,pair.targetPC,transport]
    exact relative_pc run.a.imageBase index destination offset bound bytes

theorem conditional_guards (instruction : Instr) (next : Option Instr) (values result : Symbolic.Pair)
    (checked : Replay.conditionalStep instruction next values = some result) :
    ∃ candidate guard, next = some candidate ∧ Symbolic.guard instruction values.source = some guard ∧
      Symbolic.guard candidate values.target = some guard := by
  cases next with
  | none => contradiction
  | some candidate =>
    unfold Replay.conditionalStep at checked
    simp only [Bind.bind,Option.bind] at checked
    cases first : Symbolic.guard instruction values.source with
    | none => simp only [first] at checked; contradiction
    | some left =>
      cases second : Symbolic.guard candidate values.target with
      | none => simp only [first,second] at checked; contradiction
      | some right =>
        simp only [first,second] at checked
        split at checked
        · rename_i equal
          subst right
          exact ⟨candidate,left,rfl,rfl,second⟩
        · contradiction

theorem graph_conditional (run : STune.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (values result : Symbolic.Pair)
    (meaning : Meaning run.a.imageBase values source.machine target.machine) (instruction : Instr) (offset : Addr) (next : Option Instr)
    (actual : Certificate.source index = instruction) (selection : next = Certificate.selected index)
    (sourceForm : instructionForm instruction = true) (targetForm : ∀ candidate ∈ next.toList, instructionForm candidate = true)
    (flow : FlowValid index) (safe : rowGuardSafe index values = true)
    (condition : isConditional instruction = true) (sourceOffset : branchOffset instruction = some offset)
    (checked : Replay.conditionalStep instruction next values = some result) :
    GraphStep run index (Word.exec instruction source) (optional next target) := by
  obtain ⟨environment,based,adrs,left,right⟩ := meaning
  obtain ⟨candidate,guard,chosen,sourceGuard,targetGuard⟩ := conditional_guards instruction next values result checked
  obtain ⟨proposed,newOffset,other,targetOffset,transport⟩ := relative_offset index instruction next offset actual selection sourceOffset flow.relative
  have same : proposed = candidate := Option.some.inj (other.symm.trans chosen)
  subst proposed
  unfold rowGuardSafe at safe
  rw [actual,←selection,chosen] at safe
  simp only [Bool.and_eq_true,Option.toList_some,List.all_cons,List.all_nil,Bool.and_true] at safe
  have sourceTest := guard_sound instruction values.source guard environment source.machine left sourceForm safe.1 sourceGuard
  have targetTest := guard_sound candidate values.target guard environment target.machine right
    (targetForm candidate (by rw [chosen]; simp)) safe.2 targetGuard
  have sourcePC := conditional_pc instruction source.machine offset (guardValue environment guard) sourceOffset sourceTest
  have targetPC := conditional_pc candidate target.machine newOffset (guardValue environment guard) targetOffset targetTest
  let destination := (BitVec.ofNat 64 (4*index)+offset).toNat/4
  have edges := source_edges index instruction actual (conditional_nonreturn instruction condition) flow.edges
  rw [conditional_edges index instruction offset condition sourceOffset] at edges
  have first : index+1 ∈ nexts index := by rw [edges]; simp
  have second : destination ∈ nexts index := by rw [edges]; simp [destination]
  have bound := flow.bounds destination second
  have aligned := source_aligned index instruction offset actual sourceOffset flow.aligned
  have bytes : (BitVec.ofNat 64 (4*index)+offset).toNat = 4*destination := by
    have identity := Nat.mod_add_div (BitVec.ofNat 64 (4*index)+offset).toNat 4
    rw [aligned, Nat.zero_add] at identity
    exact identity.symm
  cases taken : guardValue environment guard with
  | false =>
    refine ⟨index+1,first,?_,?_⟩
    · change (Arm64.exec instruction source.machine).pc = _
      rw [sourcePC,taken]
      exact advance run.a.imageBase index ▸ congrArg (fun pc => pc+4) pair.sourcePC
    · rw [chosen]
      change (Arm64.exec candidate target.machine).pc = _
      rw [targetPC,taken,pair.targetPC]
      exact Links.sequential run.a.imageBase index (by have := flow.bounds (index+1) first; omega)
        (selected_some index candidate (by rw [←selection]; exact chosen.symm))
  | true =>
    refine ⟨destination,second,?_,?_⟩
    · change (Arm64.exec instruction source.machine).pc = _
      rw [sourcePC,taken]
      exact source_relative run.a.imageBase source.machine index destination offset pair.sourcePC bytes
    · rw [chosen]
      change (Arm64.exec candidate target.machine).pc = _
      rw [targetPC,taken,pair.targetPC,transport]
      exact relative_pc run.a.imageBase index destination offset bound bytes

#print axioms graph_conditional
end STune.Split.Values
