import STune.Split.Values.Certified
import STune.Split.Values.ReturnPC
import STune.Split.Values.MachineAfter

/-!
[inferred] A cursor names an actual checked block prefix on the actual source
trace. Its scalar meaning, memory relation and origins advance together.
-- @ref LLP 0002.003#34-producers — compose checked recipe prefixes on actual located execution.
-/
namespace STune.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 SClean.Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.selected Certificate.point Certificate.proposal

structure Cursor (run : STune.Run) (source target : FragmentV1Machine.State) where
  number : Nat
  block : Certificate.Block
  certificate : Certified number block
  offset : Nat
  bound : offset < block.stop-block.start
  values : Symbolic.Pair
  ran : ranPrefix block offset = some values
  machine : MachinePair run (block.start+offset) source target
  meaning : Meaning run.a.imageBase values source.machine target.machine

namespace Cursor
variable {run : STune.Run} {source target : FragmentV1Machine.State}

abbrev index (cursor : Cursor run source target) := cursor.block.start+cursor.offset
abbrev instruction (cursor : Cursor run source target) := Certificate.source cursor.index
abbrev next (cursor : Cursor run source target) := Certificate.selected cursor.index
abbrev sourceAfter (cursor : Cursor run source target) := Word.exec cursor.instruction source
abbrev targetAfter (cursor : Cursor run source target) := optional cursor.next target

theorem indexBound (cursor : Cursor run source target) : cursor.index < 6027 := by
  have shape := cursor.certificate.bounds
  have within := cursor.bound
  dsimp only [index]
  omega

theorem source_instruction (cursor : Cursor run source target) (instruction : Instr)
    (located : (∃ index, index < SClean.cleanImage.intentions.length ∧ SClean.cleanImage.intentions[index]? = some instruction ∧
      source.machine.pc = source.entry.input.imageBase + BitVec.ofNat 64 (4*index))) : instruction = cursor.instruction := by
  obtain ⟨index,bound,lookup,pc⟩ := located
  have indexBound : index < 6027 := by rw [←SClean.DecodeFacts.instruction_count]; exact bound
  have actualIndex := STune.sourceIndex_of_pc source index indexBound pc
  have same : index = cursor.index := actualIndex.symm.trans (pair_source_index run cursor.index source target cursor.machine cursor.indexBound)
  rw [same] at lookup
  have actual := Lookup.source cursor.index cursor.indexBound
  rw [lookup] at actual
  exact actual.symm

theorem project_cons (cursor : Cursor run source target) (rest : List Instr) :
    STune.project (cursor.instruction::rest) source = cursor.next.toList ++ STune.project rest cursor.sourceAfter := by
  simp only [STune.project,pair_source_index run cursor.index source target cursor.machine cursor.indexBound]
  unfold next Certificate.selected
  cases Certificate.kept cursor.index <;> rfl

theorem projection_execute (cursor : Cursor run source target) (rest : List Instr) :
    Word.execute (STune.project (cursor.instruction::rest) source) target =
      Word.execute (STune.project rest cursor.sourceAfter) cursor.targetAfter := by
  rw [cursor.project_cons rest,Word.execute_append]
  have actual : Word.execute cursor.next.toList target = cursor.targetAfter := by change Word.execute cursor.next.toList target = optional cursor.next target; cases cursor.next <;> rfl
  rw [actual]

end Cursor

structure RowDone (run : STune.Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target) where
  values : Symbolic.Pair
  ran : ranPrefix cursor.block (cursor.offset+1) = some values
  meaning : Meaning run.a.imageBase values cursor.sourceAfter.machine cursor.targetAfter.machine
  fields : DataAfter run cursor.sourceAfter cursor.targetAfter
  control : GraphStep run cursor.index cursor.sourceAfter cursor.targetAfter ∨ RootStep run cursor.index cursor.sourceAfter cursor.targetAfter

theorem actual_row (run : STune.Run) (source target : FragmentV1Machine.State) (cursor : Cursor run source target)
    (safe : ∀ event ∈ Lower.accesses cursor.instruction source.machine, FragmentV1Machine.AccessAllowed source event)
    (primitive : SourceReads.Primitive run.a cursor.instruction source)
    (returns : SourceReads.ReturnPrimitive run.a (run.target.machine.x 30) cursor.instruction source) :
    Nonempty (RowDone run source target cursor) := by
  obtain ⟨after,step,ran⟩ := cursor.certificate.next_prefix cursor.offset cursor.bound cursor.values cursor.ran
  have obligations := checked_one cursor.block cursor.values after cursor.offset step
  have semantics := checked_semantics cursor.block cursor.values after cursor.offset step
  have stableSource : ∀ q, Ordinary q → SClean.Interpretation.Stable cursor.index (cursor.values.source q) :=
    fun q ordinary => freshValues_sound cursor.index cursor.values.source obligations.1 q ordinary.1
  have stableTarget : ∀ q, Ordinary q → SClean.Interpretation.Stable cursor.index (cursor.values.target q) :=
    fun q ordinary => freshValues_sound cursor.index cursor.values.target obligations.2.1 q ordinary.1
  have checked := obligations.2.2.2
  rw [Replay.bridge] at checked
  have interpreted := local_row run cursor.index source target cursor.machine cursor.values after cursor.meaning
    cursor.instruction cursor.next cursor.indexBound rfl rfl obligations.2.2.1 semantics.2.2 stableSource stableTarget safe primitive checked
  have control := local_control run cursor.index source target cursor.machine cursor.values after cursor.meaning
    cursor.instruction cursor.next cursor.indexBound rfl rfl obligations.2.2.1 (flow_valid cursor.index semantics.2.1) semantics.1 returns checked
  exact ⟨⟨after,ran,interpreted.1,interpreted.2,control⟩⟩

#print axioms actual_row
end STune.Split.Values
