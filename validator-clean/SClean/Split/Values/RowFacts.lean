import SClean.Split.Values.Cursor
import SClean.Split.Values.PositionFacts

/-!
[inferred] Expose row-side conditions from the actual block certificate,
including finite reification domains and independently checked target demand.
-- @ref LLP 0002.003#34-producers — discharge scalar interpretation's local checker premises.
-/
namespace SClean.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] BlockData.blocks TargetDemand.proposal Position.source Position.target Position.kept Position.point

theorem target_out (source : Demand.Row) (next : List Nat) (row : TargetDemand.Row) (instruction : Option Instr)
    (checked : TargetDemand.rowCheck source next row instruction = true) : row.out = next := by
  unfold TargetDemand.rowCheck at checked
  simp only [Bool.and_eq_true] at checked
  exact of_decide_eq_true checked.1.1.1

variable {number : Nat} {block : BlockData.Block} {rows : Array TargetDemand.Row}

theorem Certified.form (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    formCheck block.source[offset] (block.target[offset]?.getD none) = true := by
  have checked := row_form (block.start+offset) (facts.bounds offset bound).2.2
  rw [←(facts.row offset bound).1,←(facts.row offset bound).2] at checked
  exact checked

theorem Certified.pure (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    PureForms.check block.source[offset] = true ∧
      ∀ candidate ∈ (block.target[offset]?.getD none).toList, PureForms.check candidate = true := by
  have source := InstructionRows.source_form (block.start+offset) (facts.bounds offset bound).2.2
  rw [←(facts.row offset bound).1] at source
  refine ⟨source,?_⟩
  intro candidate member
  rw [(facts.row offset bound).2] at member
  cases retained : Position.kept (block.start+offset) with
  | false => simp only [retained,Bool.false_eq_true,↓reduceIte,Option.toList_none,List.not_mem_nil] at member
  | true =>
    simp only [retained,↓reduceIte,Option.toList_some,List.mem_singleton] at member
    subst candidate
    exact InstructionRows.target_form (block.start+offset) (facts.bounds offset bound).2.2 retained

theorem Certified.linkCopies (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    (∀ load address, block.source[offset] = .memory load .x 30 6 (.offset address) → address.toNat ∈ Links.proposal.links) ∧
    (∀ candidate ∈ (block.target[offset]?.getD none).toList, ∀ load address,
      candidate = .memory load .x 30 6 (.offset address) → address.toNat ∈ Links.proposal.links) := by
  have forms := (facts.links offset bound).2
  refine ⟨?_,?_⟩
  · intro load address actual
    exact (LinkForms.source (block.start+offset) load address ((facts.row offset bound).1.symm.trans actual) forms).2.2
  · intro candidate member load address actual
    rw [(facts.row offset bound).2] at member
    cases retained : Position.kept (block.start+offset) with
    | false => simp only [retained,Bool.false_eq_true,↓reduceIte,Option.toList_none,List.not_mem_nil] at member
    | true =>
      simp only [retained,↓reduceIte,Option.toList_some,List.mem_singleton] at member
      exact TargetLinkForms.target (block.start+offset) load address retained (member.symm.trans actual) forms

theorem Certified.outKeys (facts : Certified number block rows) (offset : Nat) (bound : offset < block.source.size) :
    (∀ q ∈ (Demand.rowAt block.context (block.start+offset)).out, q ∈ Tables.keys block) ∧
      (∀ q ∈ (rows[offset]?.getD default).out, q ∈ Tables.keys block) := by
  refine ⟨?_,?_⟩
  · intro q member
    have within : offset < block.afters.size := by rw [facts.sizes.2.2.1]; exact bound
    have found : block.afters[offset]?.getD [] = block.afters[offset] := by simp only [Array.getElem?_eq_getElem within,Option.getD_some]
    rw [facts.sourceOut offset bound,found] at member
    exact TableDomain.after block block.afters[offset] (Array.getElem_mem within) q member
  · intro q member
    exact List.contains_iff_mem.mp (List.all_eq_true.mp (facts.targetRow offset bound).2.1 q member)

theorem row_result (block : BlockData.Block) (offset : Nat) (instruction : Instr) (before after : Tables.State)
    (out : List Nat) (outEq : out = block.afters[offset]?.getD [])
    (checked : TableFold.rowStep block before (instruction,offset) = some after) :
    ∃ result, Symbolic.step (block.start+offset) out instruction (block.target[offset]?.getD none) (Tables.interpret before) = some result ∧
      after = Tables.reify (Tables.keys block) result := by
  unfold TableFold.rowStep at checked
  cases ran : Symbolic.step (block.start+offset) (block.afters[offset]?.getD []) instruction (block.target[offset]?.getD none) (Tables.interpret before) with
  | none => simp only [ran,Bind.bind,Option.bind] at checked; contradiction
  | some result =>
    simp only [ran,Bind.bind,Option.bind,Pure.pure,Option.some.injEq] at checked
    exact ⟨result,by rw [outEq]; exact ran,checked.symm⟩

#print axioms Certified.form
#print axioms row_result
end SClean.Split.Values
