import SShape.Split.Values.Chunks

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — compose actual value chunks over the arbitrary returning source trace.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

def Final (run : SShape.Run) (source target : FragmentV1Machine.State) : Prop :=
  LiveEq finalLive source.machine target.machine ∧ target.machine.x 30 = run.target.machine.x 30

 theorem at_host_empty (run : SShape.Run) (code : List Instr) (source : FragmentV1Machine.State)
    (entry : source.entry = (Reference.state run.a run.target).entry)
    (pc : source.machine.pc = run.target.machine.x 30) (located : Word.Located STune.tunedImage code source) : code = [] := by
  cases code with
  | nil => rfl
  | cons instruction rest =>
    obtain ⟨index,bound,_found,coordinate⟩ := located.1
    have bound : index < 4419 := by rw [←STune.DecodeFacts.instruction_count]; exact bound
    have base : source.entry.input.imageBase = run.a.imageBase := by rw [entry]; rfl
    rw [base,pc] at coordinate
    exact False.elim (host_outside run index (by omega) coordinate.symm)

 theorem trace_values (run : SShape.Run) (fuel : Nat) (code : List Instr)
    (source target : FragmentV1Machine.State) (index : Nat)
    (length : code.length ≤ fuel) (bound : index < 4419) (atBoundary : boundary index = true)
    (pair : MachinePair run index source target) (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (located : Word.Located STune.tunedImage code source) (safe : Word.Safe code source)
    (monitor : Monitor.Path run.a (run.target.machine.x 30) code source)
    (returned : (Word.execute code source).machine.pc = run.target.machine.x 30) :
    Final run (Word.execute code source) (Word.execute (project code source) target) := by
  induction fuel using Nat.strongRecOn generalizing code source target index with
  | ind fuel ih =>
    have consume (next : Nat) (left right : List Instr) (chunk : Chunk run next left right source target) :
        Final run (Word.execute code source) (Word.execute (project code source) target) := by
      have entry : source.entry.input.imageBase = run.a.imageBase := by rw [pair.sourceEntry]; rfl
      have outside (position : Nat) (inside : position < STune.tunedImage.intentions.length) :
          source.entry.input.imageBase+BitVec.ofNat 64 (4*position) ≠ run.target.machine.x 30 := by
        rw [entry]
        apply host_outside run position
        rw [STune.DecodeFacts.instruction_count] at inside
        omega
      obtain ⟨rest,split⟩ := returning_prefix STune.tunedImage (run.target.machine.x 30) left code source
        (by rw [STune.DecodeFacts.instruction_count]; decide) outside chunk.located located returned
      have decrease : rest.length < fuel := by
        have positive : 0 < left.length := List.length_pos_iff.mpr chunk.nonempty
        rw [split,List.length_append] at length
        omega
      have tailLocated := ((Word.located_append STune.tunedImage left rest source).mp (by rw [←split]; exact located)).2
      have tailSafe := ((Word.safe_append left rest source).mp (by rw [←split]; exact safe)).2
      have tailMonitor := ((Monitor.append run.a (run.target.machine.x 30) left rest source).mp
        (by rw [←split]; exact monitor)).2
      have tailReturned : (Word.execute rest (Word.execute left source)).machine.pc = run.target.machine.x 30 := by
        rw [←Word.execute_append,←split]
        exact returned
      have tail := ih rest.length decrease rest (Word.execute left source) (Word.execute right target) next
        (Nat.le_refl _) chunk.bound chunk.boundary chunk.pair chunk.live tailLocated tailSafe tailMonitor tailReturned
      rw [split,project_append,chunk.projection,Word.execute_append,Word.execute_append]
      exact tail
    by_cases ordinary : special index = false
    · cases code with
      | nil =>
        exact False.elim (host_outside run index (by omega) (pair.sourcePC.symm.trans returned))
      | cons instruction rest =>
        have actual := source_instruction run index source target pair bound instruction located.1
        subst instruction
        rcases regular_step run index source target pair bound ordinary atBoundary equal safe.1 ⟨monitor.1,monitor.2.1⟩ with next | root
        · obtain ⟨next,nextBound,nextBoundary,nextPair,nextLive⟩ := next
          apply consume next [Certificate.source index] [Checker.relocated index]
          refine ⟨by simp,⟨located.1,trivial⟩,?_,nextBound,nextBoundary,nextPair,nextLive⟩
          simp only [project,project,List.append_nil]
          rw [pair_source_index run index source target pair bound,((site_facts index bound).ordinary ordinary).2]
        · have empty := at_host_empty run rest (Word.exec (Certificate.source index) source) pair.sourceEntry root.1.2.1 located.2
          subst rest
          simp only [project,List.append_nil,Word.execute]
          rw [pair_source_index run index source target pair bound,((site_facts index bound).ordinary ordinary).2]
          exact ⟨root.2,root.1.2.2.2⟩
    · have changed : special index = true := by
        cases found : special index with
        | false => exact False.elim (ordinary found)
        | true => rfl
      obtain ⟨next,left,right,chunk⟩ := special_chunk run index source target pair bound atBoundary changed equal code located returned monitor
      exact consume next left right chunk

#print axioms trace_values
end SShape.Split.Values
