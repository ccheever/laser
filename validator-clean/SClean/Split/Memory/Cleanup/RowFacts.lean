import SClean.Split.Memory.Cleanup.Cursor

/-!
[inferred] A cursor exposes one real checked symbolic step and all its
independent source/target demand and constructor facts.
-- @ref LLP 0002.003#34-producers — use checked table prefixes for concrete row interpretation.
-/
namespace SClean.Split.Memory.Cleanup
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Position.target Position.point Position.kept

namespace Cursor
variable {run : Run} {source target : FragmentV1Machine.State}

abbrev index (cursor : Cursor run source target) := cursor.block.start+cursor.offset
abbrev instruction (cursor : Cursor run source target) := cursor.block.source[cursor.offset]'cursor.bound
abbrev next (cursor : Cursor run source target) := cursor.block.target[cursor.offset]?.getD none
abbrev row (cursor : Cursor run source target) := Demand.rowAt cursor.block.context cursor.index
abbrev targetRow (cursor : Cursor run source target) := cursor.rows[cursor.offset]?.getD default
abbrev nextDemand (cursor : Cursor run source target) := if cursor.offset+1 < cursor.block.source.size then
  (cursor.rows[cursor.offset+1]?.getD default).live else cursor.block.out

theorem indexBound (cursor : Cursor run source target) : cursor.index < 8985 :=
  (cursor.certificate.bounds cursor.offset cursor.bound).2.2

theorem sourceShape (cursor : Cursor run source target) : Position.source cursor.index = cursor.instruction :=
  (cursor.certificate.row cursor.offset cursor.bound).1.symm

theorem targetShape (cursor : Cursor run source target) : cursor.next = if Position.kept cursor.index then
    some (Position.target (Position.point cursor.index)) else none :=
  (cursor.certificate.row cursor.offset cursor.bound).2

theorem forms (cursor : Cursor run source target) : formCheck cursor.instruction cursor.next = true := by
  rw [cursor.targetShape,←cursor.sourceShape]
  exact row_form cursor.index cursor.indexBound

theorem sourcePure (cursor : Cursor run source target) : PureForms.check cursor.instruction = true := by
  rw [←cursor.sourceShape]
  exact InstructionRows.source_form cursor.index cursor.indexBound

theorem retained_candidate (cursor : Cursor run source target) (candidate : Instr) (member : candidate ∈ cursor.next.toList) :
    Position.kept cursor.index = true ∧ Position.target (Position.point cursor.index) = candidate := by
  rw [cursor.targetShape] at member
  cases retained : Position.kept cursor.index with
  | false => simp only [retained,Bool.false_eq_true,↓reduceIte,Option.toList_none,List.not_mem_nil] at member
  | true =>
    simp only [retained,↓reduceIte,Option.toList_some,List.mem_singleton] at member
    exact ⟨rfl,member.symm⟩

theorem targetPure (cursor : Cursor run source target) : ∀ candidate ∈ cursor.next.toList, PureForms.check candidate = true := by
  intro candidate member
  obtain ⟨retained,actual⟩ := cursor.retained_candidate candidate member
  rw [←actual]
  exact InstructionRows.target_form cursor.index cursor.indexBound retained

theorem sourceLinks (cursor : Cursor run source target) : ∀ load offset,
    cursor.instruction = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links := by
  intro load offset actual
  exact (LinkForms.source cursor.index load offset (cursor.sourceShape.trans actual)
    (cursor.certificate.links cursor.offset cursor.bound).2).2.2

theorem targetLinks (cursor : Cursor run source target) : ∀ candidate ∈ cursor.next.toList, ∀ load offset,
    candidate = .memory load .x 30 6 (.offset offset) → offset.toNat ∈ Links.proposal.links := by
  intro candidate member load offset actual
  obtain ⟨retained,targetEq⟩ := cursor.retained_candidate candidate member
  exact TargetLinkForms.target cursor.index load offset retained (targetEq.trans actual)
    (cursor.certificate.links cursor.offset cursor.bound).2

theorem symbolic_step (cursor : Cursor run source target) :
    ∃ result after, Symbolic.step cursor.index cursor.row.out cursor.instruction cursor.next
      (Tables.interpret cursor.before) = some result ∧ after = Tables.reify (Tables.keys cursor.block) result ∧
      tablePrefix cursor.block (cursor.offset+1) = some after := by
  obtain ⟨after,first,ran⟩ := next_prefix cursor.block cursor.offset cursor.bound cursor.before cursor.tableRun cursor.certificate.tables
  unfold TableFold.rowStep at first
  dsimp only at first
  cases symbolic : Symbolic.step cursor.index (cursor.block.afters[cursor.offset]?.getD []) cursor.instruction cursor.next (Tables.interpret cursor.before) with
  | none => simp only [symbolic,Bind.bind,Option.bind] at first; contradiction
  | some result =>
    simp only [symbolic,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at first
    refine ⟨result,after,?_,first.symm,ran⟩
    rw [cursor.certificate.sourceOut cursor.offset cursor.bound]
    exact symbolic

#print axioms symbolic_step
end Cursor
end SClean.Split.Memory.Cleanup
