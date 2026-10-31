import SDscan.Split.InlineIdent.ScalarHelper.Inactive

/-! [inferred] The scalar scan terminates at any proved least boundary below its limit.
-- @ref LLP 0002.003#34-producers — use a decreasing cursor distance and compose only checked local paths.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure ScalarLoopWitness (base : Addr) (s : FragmentV1Machine.State) (finish : Nat) where
  indices : List Nat
  checked : scalarScanPathCheck indices = true
  follows : Follows scalarGet base indices s.machine
  cursor : (Word.execute (indices.map scalarGet) s).machine.x 11 = BitVec.ofNat 64 finish
  pc : (Word.execute (indices.map scalarGet) s).machine.pc = base+7556
  gp : ∀ r : Fin 31, r.val ∉ scalarClobbers →
    (Word.execute (indices.map scalarGet) s).machine.x r = s.machine.x r

theorem scalar_path_check_append (left right : List Nat)
    (first : scalarScanPathCheck left = true) (last : scalarScanPathCheck right = true) :
    scalarScanPathCheck (left++right) = true := by
  simp only [scalarScanPathCheck,Bool.and_eq_true] at first last
  rcases first with ⟨⟨⟨a,b⟩,c⟩,d⟩
  rcases last with ⟨⟨⟨e,f⟩,g⟩,h⟩
  simp only [scalarScanPathCheck,List.map_append,List.all_append,Bool.and_eq_true]
  exact ⟨⟨⟨⟨a,e⟩,⟨b,f⟩⟩,⟨c,g⟩⟩,⟨d,h⟩⟩

theorem scalar_loop (fuel : Nat) (a : EntryInput) (memory : Mem) (base : Addr) (finish limit cursor : Nat)
    (s : FragmentV1Machine.State) (context : ScalarContext a memory limit s cursor)
    (distance : finish-cursor < fuel) (lower : cursor ≤ finish) (upper : finish ≤ limit)
    (yes : ∀ i, cursor ≤ i → i < finish → ScanSpec.identKeep memory a.source i = true)
    (stop : finish < limit → ScanSpec.identKeep memory a.source finish = false)
    (pc : s.machine.pc = base+7328) : Nonempty (ScalarLoopWitness base s finish) := by
  induction fuel generalizing cursor s with
  | zero => omega
  | succ fuel ih =>
    by_cases active : cursor < limit
    · by_cases progress : cursor < finish
      · have keep := yes cursor (Nat.le_refl _) progress
        have localStep := scalar_context_step a memory limit cursor base s context pc active
        rw [keep] at localStep
        obtain ⟨step⟩ := localStep
        let next := Word.execute (step.indices.map scalarGet) s
        have nextContext : ScalarContext a memory limit next (cursor+1) :=
          scalar_context_after a memory limit cursor base s context step
        have nextPC : next.machine.pc = base+7328 := step.pc
        obtain ⟨tail⟩ := ih (cursor+1) next nextContext (by omega) (by omega)
          (fun i lo hi => yes i (by omega) hi) nextPC
        refine ⟨⟨step.indices++tail.indices,scalar_path_check_append _ _ step.checked tail.checked,?_,?_,?_,?_⟩⟩
        · rw [follows_append]
          exact ⟨step.follows,by rw [←Word.execute_machine]; exact tail.follows⟩
        · simpa only [List.map_append,Word.execute_append,next] using tail.cursor
        · simpa only [List.map_append,Word.execute_append,next] using tail.pc
        · intro r absent
          simp only [List.map_append,Word.execute_append]
          exact (tail.gp r absent).trans (step.gp r absent)
      · have equal : cursor = finish := by omega
        have keep : ScanSpec.identKeep memory a.source cursor = false := by rw [equal]; exact stop (by omega)
        have localStep := scalar_context_step a memory limit cursor base s context pc active
        rw [keep] at localStep
        obtain ⟨step⟩ := localStep
        refine ⟨⟨step.indices,step.checked,step.follows,?_,?_,step.gp⟩⟩
        · have value := step.cursor
          change (Word.execute (step.indices.map scalarGet) s).machine.x 11 = s.machine.x 11 at value
          rw [value,context.position,equal]
        · exact step.pc
    · have equal : cursor = finish := by omega
      have same : cursor = limit := by omega
      have inactive : s.machine.x 10 ≤ s.machine.x 11 := by
        rw [context.position,context.bound,same]
        exact Nat.le_refl _
      exact ⟨⟨scalarInactiveIndices,scalar_inactive_checked,scalar_inactive_follows base s pc,
        (scalar_inactive_gp s 11 (by decide)).trans (context.position.trans (congrArg (BitVec.ofNat 64) equal)),
        scalar_inactive_continuation base s pc inactive,fun r absent => scalar_inactive_gp s r (by simp_all)⟩⟩

#print axioms scalar_loop
end SDscan.Split.InlineIdent.ScalarHelper
