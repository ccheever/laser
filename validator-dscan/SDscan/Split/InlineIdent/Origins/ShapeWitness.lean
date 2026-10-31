import SDscan.Split.InlineIdent.Origins.Tuned
import SShape.Split.Control.Proof

/-! [inferred] Recover the real tuned antecedent of a shaped store prefix.
Pure multiword emissions are skipped as wholes and cannot contain stores.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — expose reached provenance without a new Run premise.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem skip_emission (emission rest head tail : List Instr) (instruction : Instr)
    (absent : instruction ∉ emission) (split : emission++rest = head++instruction::tail) :
    ∃ remaining, head = emission++remaining ∧ rest = remaining++instruction::tail := by
  induction emission generalizing head with
  | nil => exact ⟨head,rfl,split⟩
  | cons first pending ih =>
    cases head with
    | nil =>
      have same : first = instruction := (List.cons.inj split).1
      exact False.elim (absent (same ▸ List.mem_cons_self ..))
    | cons current head =>
      obtain ⟨equal,leftover⟩ := List.cons.inj split
      subst current
      obtain ⟨remaining,headEq,restEq⟩ := ih head (fun member => absent (List.mem_cons_of_mem first member)) leftover
      exact ⟨remaining,by rw [headEq]; rfl,restEq⟩

theorem special_emission_free (index : Nat)
    (atBoundary : SShape.Split.Control.boundary index = true)
    (ordinary : SShape.Split.Control.ordinary index = false) :
    ∀ instruction ∈ SShape.Certificate.emitted index, SShape.Split.Control.nonStoring instruction = true := by
  have cases := SShape.Split.Control.special_boundary index atBoundary ordinary
  have checked : [76,80,88,3362,3390,1844,3934].all
      (fun i => (SShape.Certificate.emitted i).all SShape.Split.Control.nonStoring) = true := by decide +kernel
  have member : index ∈ [76,80,88,3362,3390,1844,3934] := by
    rcases cases with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> decide
  exact List.all_eq_true.mp (List.all_eq_true.mp checked index member)

theorem relocated_store_source (index : Nat) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (equal : SShape.Checker.relocated index = .memory false size rt rn mode) :
    SShape.Certificate.source index = .memory false size rt rn mode := by
  unfold SShape.Checker.relocated at equal
  generalize actual : SShape.Certificate.source index = instruction at equal
  cases instruction with
  | branch link off => cases equal
  | branchCond cond off => cases equal
  | compareBranch width nonzero r off => cases equal
  | testBranch nonzero r bit off => cases equal
  | adr page destination off => cases page <;> cases equal
  | _ => exact equal

structure ShapeStoreWitness (run : SShape.Run) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (target : FragmentV1Machine.State) where
  index : Nat
  source : FragmentV1Machine.State
  rest : List Instr
  heap : SShape.Split.Control.Heap run source target
  normal : SShape.Split.Control.Normal run index source target
  ordinary : SShape.Split.Control.ordinary index = true
  history : SShape.Split.Control.History run (SShape.Certificate.source index::rest) source
  actual : SShape.Certificate.source index = .memory false size rt rn mode

theorem shape_store_prefix (run : SShape.Run) (instructions : List Instr)
    (source target : FragmentV1Machine.State)
    (history : SShape.Split.Control.History run instructions source)
    (related : SShape.Split.Control.Deferred (SShape.Split.Control.Boundary run) source target)
    (located : Word.Located STune.tunedImage instructions source) (safe : Word.Safe instructions source)
    (head tail : List Instr) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (split : SShape.project instructions source = head++.memory false size rt rn mode::tail) :
    Nonempty (ShapeStoreWitness run size rt rn mode (Word.execute head target)) := by
  induction instructions generalizing source target head with
  | nil =>
    simp only [SShape.project] at split
    cases head <;> cases split
  | cons instruction rest ih =>
    obtain ⟨todo,todoLocated,silent,atEnd⟩ := related
    cases todo with
    | nil =>
      change SShape.Split.Control.Boundary run source target at atEnd
      rcases atEnd.route with ⟨index,normal⟩ | finished
      · have actual := SShape.Split.Control.source_current run source atEnd.heap.sourceEntry index normal.bound
          normal.sourcePC instruction located.1
        subst instruction
        have base : source.entry.input.imageBase = run.a.imageBase := by rw [atEnd.heap.sourceEntry]; rfl
        have indexAt : SShape.sourceIndex source = index :=
          SShape.sourceIndex_of_pc source index normal.bound (by rw [base]; exact normal.sourcePC)
        have progress := SShape.Split.Control.progress run (SShape.Certificate.source index) rest source target
          atEnd history located safe
        rw [indexAt] at progress
        rw [SShape.project,indexAt] at split
        cases ordinary : SShape.Split.Control.ordinary index with
        | true =>
          have emission := (SShape.Split.Control.ordinary_facts index normal.bound ordinary).1
          rw [emission] at split
          simp only [List.singleton_append] at split
          cases head with
          | nil =>
            obtain ⟨equal,_remaining⟩ := List.cons.inj split
            exact ⟨⟨index,source,rest,atEnd.heap,normal,ordinary,history,
              relocated_store_source index size rt rn mode
                ((SShape.Split.Control.ordinary_facts index normal.bound ordinary).2.2.2.symm.trans equal)⟩⟩
          | cons first remaining =>
            obtain ⟨equal,remainingEq⟩ := List.cons.inj split
            subst first
            have found := ih (Word.exec (SShape.Certificate.source index) source)
              (Word.execute (SShape.Certificate.emitted index) target) history.next progress.2
              located.2 safe.2 remaining remainingEq
            simpa only [emission,Word.execute] using found
        | false =>
          have absent : Instr.memory false size rt rn mode ∉ SShape.Certificate.emitted index := by
            intro member
            have free := special_emission_free index normal.boundary ordinary _ member
            contradiction
          obtain ⟨remaining,headEq,restEq⟩ := skip_emission _ _ head tail _ absent split
          have found := ih (Word.exec (SShape.Certificate.source index) source)
            (Word.execute (SShape.Certificate.emitted index) target) history.next progress.2
            located.2 safe.2 remaining restEq
          simpa only [headEq,Word.execute_append] using found
      · exact False.elim (SShape.Split.Control.host_unlocated run source atEnd.heap.sourceEntry finished.1 instruction located.1)
    | cons next pending =>
      have same := SPromote.LinearUpgrade.instruction_unique STune.tunedImage source instruction next
        (by rw [STune.DecodeFacts.instruction_count]; decide) located.1 todoLocated.1
      subst next
      change SShape.Certificate.emitted (SShape.sourceIndex source)++SShape.project pending (Word.exec instruction source) = [] at silent
      have parts := List.append_eq_nil_iff.mp silent
      have following : SShape.Split.Control.Deferred (SShape.Split.Control.Boundary run) (Word.exec instruction source) target :=
        ⟨pending,todoLocated.2,parts.2,atEnd⟩
      have restEq : SShape.project rest (Word.exec instruction source) = head++.memory false size rt rn mode::tail := by
        simpa only [SShape.project,parts.1,List.nil_append] using split
      exact ih (Word.exec instruction source) target history.next following located.2 safe.2 head restEq

theorem shaped_store_witness (run : SShape.Run) (head tail : List Instr)
    (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (split : run.shaped = head++.memory false size rt rn mode::tail) :
    Nonempty (ShapeStoreWitness run size rt rn mode (Word.execute head run.target)) := by
  exact shape_store_prefix run run.instructions _ _ (SShape.Split.Control.initial_history run)
    (SShape.Split.Control.defer_ready _ _ _ (SShape.Split.Control.initial_boundary run))
    run.located run.safe head tail size rt rn mode split

#print axioms shaped_store_witness
end SDscan.Split.InlineIdent
