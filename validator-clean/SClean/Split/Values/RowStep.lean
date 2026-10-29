import SClean.Split.Values.RowFacts
import SClean.Split.Values.ActualReads
import SClean.Split.Values.ControlTransitions
import SClean.Split.Values.MachineStep

/-!
[inferred] One actual source row advances all lane-local ingredients together.
The target executes its checked optional literal instruction, and the table
state is the next state of the authoritative finite fold.
-- @ref LLP 0002.003#34-producers — compose actual read, value, memory, control and origin row semantics.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Position.source Position.target Position.kept Position.point

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}
abbrev sourceRow (cursor : Cursor run source target) := Demand.rowAt cursor.block.context (cursor.block.start+cursor.offset)
abbrev targetRow (cursor : Cursor run source target) := cursor.rows[cursor.offset]?.getD default
abbrev nextDemand (cursor : Cursor run source target) := if cursor.offset+1 < cursor.block.source.size then
  (cursor.rows[cursor.offset+1]?.getD default).live else cursor.block.out
abbrev instruction (cursor : Cursor run source target) := cursor.block.source[cursor.offset]'cursor.bound
abbrev next (cursor : Cursor run source target) := cursor.block.target[cursor.offset]?.getD none
abbrev sourceAfter (cursor : Cursor run source target) := Word.exec cursor.instruction source
abbrev targetAfter (cursor : Cursor run source target) := optionalExec cursor.next target
end Cursor

structure RowDone (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target) where
  after : Tables.State
  tableRun : tablePrefix cursor.block (cursor.offset+1) = some after
  meaning : Meaning run.a.frames (sourcePool run.base) (targetPool run.a) cursor.sourceRow.out cursor.targetRow.out
    (Tables.interpret after) cursor.sourceAfter.machine cursor.targetAfter.machine
  memory : MemoryAfter run cursor.sourceAfter cursor.targetAfter
  origins : NextOrigins run cursor.sourceRow cursor.sourceAfter.machine cursor.targetAfter.machine
  control : GraphStep (BitVec.ofNat 64 run.base) run.a.imageBase cursor.sourceRow cursor.sourceAfter.machine cursor.targetAfter.machine ∨
    RootStep (run.target.machine.x 30) cursor.sourceRow cursor.instruction cursor.sourceAfter.machine cursor.targetAfter.machine

theorem unknown_form (size : Arm64.Size) (rt rn : Fin 31) (offset : Addr) (next : Option Instr)
    (nonframe : rn.val ≠ 6)
    (checked : formCheck (.memory true size (Recipe.reg rt) (Recipe.reg rn) (.offset offset)) next = true) : rt.val ≠ 30 := by
  have notBase : Recipe.reg rn ≠ (6 : Reg) := by
    intro equal
    exact nonframe (by simpa only [Recipe.reg_toNat,show (6 : Reg).toNat = 6 from rfl] using congrArg BitVec.toNat equal)
  have physical : rt.val < 31 ∧ rn.val < 31 ∧ rt.val ≠ 30 ∧ size ≠ .q := by
    simpa only [formCheck,if_neg notBase,Recipe.reg_toNat,decide_eq_true_eq] using checked
  exact physical.2.2.1

theorem actual_row (run : Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (safe : ∀ event ∈ Lower.accesses cursor.instruction source.machine, FragmentV1Machine.AccessAllowed source event)
    (scope : SPromote.AccessClass.Primitive run.a.frames (BitVec.ofNat 64 run.base) SPromote.Context.proposal.taken cursor.instruction source)
    (reads : Source.ReadPrimitive run.a.frames (BitVec.ofNat 64 run.base) 19984 cursor.instruction source) :
    Nonempty (RowDone run source target cursor) := by
  obtain ⟨after,step,ran⟩ := next_prefix cursor.block cursor.offset cursor.bound cursor.before cursor.tableRun cursor.certificate.tables
  obtain ⟨result,computed,reified⟩ := row_result cursor.block cursor.offset cursor.instruction cursor.before after cursor.sourceRow.out
    (cursor.certificate.sourceOut cursor.offset cursor.bound) step
  have sourceFacts := cursor.certificate.source cursor.offset cursor.bound
  have targetFacts := cursor.certificate.targetRow cursor.offset cursor.bound
  have bounds := (cursor.certificate.bounds cursor.offset cursor.bound).2.2
  have shape := cursor.certificate.row cursor.offset cursor.bound
  have form := cursor.certificate.form cursor.offset cursor.bound
  have pure := cursor.certificate.pure cursor.offset cursor.bound
  have copies := cursor.certificate.linkCopies cursor.offset cursor.bound
  have data := cursor.certificate.data cursor.offset cursor.bound
  have links := cursor.certificate.links cursor.offset cursor.bound
  have metadata := metadata_row cursor.block cursor.certificate.metadata cursor.offset cursor.bound
  have interpreted := symbolic_row cursor.sourceRow cursor.targetRow cursor.nextDemand cursor.instruction cursor.next
    (Tables.interpret cursor.before) result (cursor.block.start+cursor.offset) (BitVec.ofNat 64 run.base) run.a.imageBase run.a.frames
    source.machine target.machine cursor.machine.sourceBase cursor.machine.targetBase run.entry.frameNoWrap cursor.machine.sourcePC cursor.machine.targetPC
    (prefix_stable cursor.block cursor.offset cursor.before (by have := cursor.bound; omega) cursor.tableRun) cursor.meaning sourceFacts.2.2 targetFacts.2.2
    data.1 data.2 copies.1 copies.2 pure.1 pure.2 form
    (fun size rt rn offset nonframe sourceEq nextEq demanded => actual_read run source target cursor size rt rn offset nonframe
      (unknown_form size rt rn offset cursor.next nonframe (by rw [←sourceEq]; exact form)) sourceEq nextEq demanded safe reads) computed
  have keys := cursor.certificate.outKeys cursor.offset cursor.bound
  have finalMeaning := meaning_reify run.a.frames (sourcePool run.base) (targetPool run.a) (Tables.keys cursor.block)
    cursor.sourceRow.out cursor.targetRow.out result _ _ interpreted keys.1 keys.2 (TableDomain.scalar cursor.block 33 (by simp))
  rw [←reified] at finalMeaning
  have memory := memory_step run source target cursor.block.context (cursor.block.start+cursor.offset) cursor.machine cursor.sourceRow cursor.targetRow cursor.nextDemand cursor.instruction cursor.next
    (Tables.interpret cursor.before) result bounds shape.1.symm shape.2 sourceFacts.2.2 targetFacts.2.2 form cursor.meaning safe computed
  have origins := origins_step run source target cursor.block.context (cursor.block.start+cursor.offset) cursor.machine cursor.sourceRow cursor.targetRow cursor.nextDemand cursor.instruction cursor.next
    (Tables.interpret cursor.before) result ⟨sourceFacts.1,sourceFacts.2.1⟩ bounds shape.1.symm shape.2 sourceFacts.2.2 targetFacts.2.2 form links.1 links.2 pure.1 pure.2 cursor.meaning scope computed
  have control := local_control (BitVec.ofNat 64 run.base) run.a.imageBase run.a.frames (run.target.machine.x 30)
    cursor.sourceRow cursor.targetRow cursor.nextDemand (cursor.block.start+cursor.offset) cursor.block.context cursor.instruction cursor.next
    (Tables.interpret cursor.before) result source.machine target.machine ⟨sourceFacts.1,sourceFacts.2.1⟩ sourceFacts.2.2 targetFacts.2.2 cursor.meaning bounds cursor.machine.sourcePC cursor.machine.targetPC
    shape.1.symm shape.2 metadata.1 metadata.2.1 metadata.2.2 form links.1 cursor.machine.reachable cursor.machine.sourceOrigins cursor.machine.targetOrigins computed
  exact ⟨⟨after,ran,by simpa only [Cursor.sourceAfter,Cursor.targetAfter,optional_machine,Word.exec] using finalMeaning,
    memory,by simpa only [Cursor.sourceAfter,Cursor.targetAfter,optional_machine,Word.exec] using origins,
    by simpa only [Cursor.sourceAfter,Cursor.targetAfter,optional_machine,Word.exec] using control⟩⟩

#print axioms actual_row
end SClean.Split.Values
