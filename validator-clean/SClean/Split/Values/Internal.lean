import SClean.Split.Values.RowStep

/-!
[inferred] Inside a frozen block, actual execution stays at the next source
coordinate. The only internal control instruction is a checked erased
comparison; its real untaken behavior was established by local_control.
-- @ref LLP 0002.003#34-producers — continue the actual checked table and source prefixes inside a block.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.kept Position.point Demand.proposal

theorem internal_successors (row : Demand.Row) (index : Nat) (instruction : Instr)
    (coordinate : row.index = index) (demand : DemandSound.Valid row instruction)
    (internal : Flow.internal index instruction = true) : row.successors = [(row.context,index+1)] := by
  rw [demand.successors]
  cases instruction with
  | compareBranch width nonzero rt offset =>
    have removed : Position.kept index = false := by simpa only [Flow.internal,Bool.not_eq_true'] using internal
    change (if Position.kept row.index then [row.index+1,(BitVec.ofNat 64 (4*row.index)+offset).toNat/4] else [row.index+1]).map (row.context,·) = _
    rw [coordinate,removed]
    rfl
  | branch link offset => cases internal
  | branchCond condition offset => cases internal
  | testBranch nonzero rt bit offset => cases internal
  | branchReg rn ret => cases internal
  | _ => rw [data_successors row _ rfl,coordinate]

theorem inside_cursor (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (done : RowDone run source target cursor) (inside : cursor.offset+1 < cursor.block.source.size)
    (control : GraphStep (BitVec.ofNat 64 run.base) run.a.imageBase cursor.sourceRow cursor.sourceAfter.machine cursor.targetAfter.machine) :
    Nonempty (Cursor run cursor.sourceAfter cursor.targetAfter) := by
  have sourceFacts := cursor.certificate.source cursor.offset cursor.bound
  have checked := cursor.certificate.flow.internal cursor.offset inside
  simp only [Array.getElem?_eq_getElem cursor.bound,Option.getD_some] at checked
  have valid := DemandSound.valid cursor.sourceRow cursor.instruction sourceFacts.2.2
  have successors := internal_successors cursor.sourceRow (cursor.block.start+cursor.offset) cursor.instruction sourceFacts.2.1 valid checked
  obtain ⟨successor,member,sourcePC,targetPC⟩ := control
  have single := member
  rw [successors] at single
  have same := List.mem_singleton.mp single
  subst successor
  have shape := cursor.certificate.row cursor.offset cursor.bound
  have pair := machine_step run source target cursor.block.context (cursor.block.start+cursor.offset) cursor.machine cursor.sourceRow cursor.instruction cursor.next
    (cursor.certificate.bounds cursor.offset cursor.bound).2.2 shape.1.symm shape.2 done.memory
    (by simpa only [Cursor.sourceAfter,Cursor.targetAfter,optional_machine,Word.exec] using done.origins) _ member
    (by simpa only [Cursor.sourceAfter,Word.exec] using sourcePC)
    (by simpa only [Cursor.targetAfter,optional_machine] using targetPC)
  have sourceSubset := (valid.edges _ member).2
  have targetEq := target_out _ _ _ _ (cursor.certificate.targetRow cursor.offset cursor.bound).2.2
  rw [if_pos inside] at targetEq
  have nextMeaning := meaning_restrict run.a.frames (sourcePool run.base) (targetPool run.a)
    cursor.sourceRow.out cursor.targetRow.out
    (Demand.rowAt cursor.block.context (cursor.block.start+(cursor.offset+1))).live
    (cursor.rows[cursor.offset+1]?.getD default).live (Tables.interpret done.after)
    cursor.sourceAfter.machine cursor.targetAfter.machine done.meaning
    (fun q present => sourceSubset q (by simpa only [sourceFacts.1,Nat.add_assoc] using present))
    (fun q present => by rw [targetEq]; exact present)
  have execution : cursor.sourceAfter = Word.execute (cursor.block.source.toList.take (cursor.offset+1)) cursor.blockSource := by
    have expanded : Word.execute (cursor.block.source.toList.take (cursor.offset+1)) cursor.blockSource =
        Word.exec cursor.instruction (Word.execute (cursor.block.source.toList.take cursor.offset) cursor.blockSource) := by
      rw [List.take_succ_eq_append_getElem (by simpa only [Array.length_toList] using cursor.bound),Word.execute_append]
      rfl
    exact (congrArg (Word.exec cursor.instruction) cursor.blockExecution).trans expanded.symm
  refine ⟨{
    number := cursor.number,block := cursor.block,rows := cursor.rows,certificate := cursor.certificate,
    offset := cursor.offset+1,bound := inside,before := done.after,tableRun := done.tableRun,
    blockSource := cursor.blockSource,blockPC := cursor.blockPC,blockExecution := execution,guard := cursor.guard,
    machine := ?_,meaning := nextMeaning }⟩
  simpa only [sourceFacts.1,Nat.add_assoc] using pair

#print axioms inside_cursor
end SClean.Split.Values
