import SDscan.Split.Quote.EntryPath
import SDscan.Split.Quote.EntryFacts
import SDscan.Split.Quote.ContextBoundary
import SDscan.Split.Quote.CommonLoop
import SDscan.Split.Quote.Descriptor

/-! [inferred] Prepare the real target vector loop from an actual source
quote entry. The source supplies its descriptor permission; common frame
bytes supply the canonical pointer value in the target setup.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — derive the vector entry contract without a target-run premise.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure PreparedScan (run : Run 2) (s t : FragmentV1Machine.State) where
  path : TargetPath entryReady t
  relation : ScanRelation run s.machine (Word.execute entryReady t).machine
  ghosts : s.initialized = (Word.execute entryReady t).initialized
  pc : (Word.execute entryReady t).machine.pc =
    (Word.execute entryReady t).entry.input.imageBase+BitVec.ofNat 64 (4*4398)

theorem prepare_scan (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s)
    (boundary : ContextBoundary run 3669 s t) (facts : QuoteEntryFacts run s)
    (inside : s.machine.x 11 < s.machine.x 9) : Nonempty (PreparedScan run s t) := by
  have sourceInput : s.entry.input = run.a := by rw [future.entry run s]; rfl
  have sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by rw [sourceInput]; exact boundary.sourcePC
  have targetInput : t.entry.input = run.a := by rw [boundary.targetEntry,run.entry.canonical]; rfl
  have targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
    rw [targetInput,←boundary.registers.pc,boundary.sourcePC]
  have base := boundary.registers.registers.1 6 (Or.inl (by decide))
  have sourceFrame := future.frame run s
  have targetFrame : t.machine.x 6 = run.a.frames := base.symm.trans sourceFrame
  have pointer : sourcePointer s.machine = sourcePointer t.machine := by
    unfold sourcePointer
    rw [sourceFrame,targetFrame]
    exact frame_word_common run _ _ boundary.memory 0x47c8 (by decide)
  have targetPointer : sourcePointer t.machine = run.a.source := pointer.symm.trans facts.source
  have permission := source_descriptor run s future sourcePC inside
  have regions : s.entry.regions = t.entry.regions := by rw [future.entry run s,boundary.targetEntry,run.entry.canonical]; rfl
  have targetPermission : FragmentV1Machine.AccessAllowed t ⟨true,t.machine.x 6+0x47c8,8⟩ := by
    rw [←base]
    exact (allowed_congr s t regions boundary.ghosts _).mp permission
  have cursor := boundary.registers.registers.1 11 (Or.inl (by decide))
  have limit := boundary.registers.registers.1 9 (Or.inl (by decide))
  have targetInside : t.machine.x 11 < t.machine.x 9 := by rw [←cursor,←limit]; exact inside
  have path := entry_ready_path t boundary.runtime targetPC targetInside targetPermission
  let b : Arm64.State := {t.machine with pc := t.machine.pc+2892}
  have machine : (Word.execute entryReady t).machine = execList ready b := by
    rw [Word.execute_machine]
    rfl
  have fields := ready_frame b targetInside
  have constants := ready_constants b targetInside
  have relation : ScanRelation run s.machine (Word.execute entryReady t).machine := by
    rw [machine]
    refine ⟨?_,boundary.registers.stack.trans fields.2.1.symm,?_,?_,?_,?_,?_,?_,sourceFrame,facts.openQuote,
      constants.1,constants.2.1,constants.2.2⟩
    · rw [fields.1]
      exact boundary.memory
    · rw [fields.2.2.1]
      change t.machine.pc+2892+24 = s.machine.pc+2916
      rw [←boundary.registers.pc]
      bv_omega
    · intro r absent
      have one : r.val ≠ 1 := by simp_all
      have eight : r.val ≠ 8 := by simp_all
      exact (boundary.registers.registers.1 r (Or.inl eight)).trans (fields.2.2.2.2.1 r one).symm
    · intro r high
      have excluded : r.val ∉ [1,2,3] := by simp; omega
      exact (boundary.registers.registers.2 r (Or.inl high)).trans (fields.2.2.2.2.2 r excluded).symm
    · exact pointer.trans fields.2.2.2.1.symm
    · exact fields.2.2.2.1.trans targetPointer
    · rw [fields.2.2.2.2.1 9 (by decide)]
      change (t.machine.x 9).toNat ≤ run.a.n
      rw [←limit]
      exact facts.limit
  have ro : entryReady.all readOnly = true := by decide +kernel
  have ghosts : s.initialized = (Word.execute entryReady t).initialized := by
    rw [(readOnly_execute entryReady (List.all_eq_true.mp ro) t).2]
    exact boundary.ghosts
  have pc : (Word.execute entryReady t).machine.pc =
      (Word.execute entryReady t).entry.input.imageBase+BitVec.ofNat 64 (4*4398) := by
    rw [Word.execute_entry,targetInput,machine,fields.2.2.1]
    change t.machine.pc+2892+24 = run.a.imageBase+BitVec.ofNat 64 (4*4398)
    rw [←boundary.registers.pc,boundary.sourcePC]
    bv_omega
  exact ⟨⟨path,relation,ghosts,pc⟩⟩

#print axioms prepare_scan
end SDscan.Split.Quote
