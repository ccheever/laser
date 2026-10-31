import SDscan.Split.HelperIdent.ScalarLoopFacts

/-! [inferred] The actual scalar identifier helper reaches the first rejected
byte or its logical bound. The proof consumes one accepted byte per induction
step; it never asks the kernel to evaluate a complete computed input trace.
-- @ref LLP 0002.003#34-producers — identify both scan implementations with one least-boundary predicate.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase ScanSpec Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 2000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency true

theorem scalar_loop_bounded (fuel : Nat) (run : Run 0) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames)
    (descriptor : s.machine.mem.readLE (s.machine.x 6+(8424#64)) 8 = run.a.source)
    (capacity : s.machine.mem.readLE (s.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (bound : (s.machine.x 11).toNat ≤ run.a.n)
    (ordered : (s.machine.x 11).toNat ≤ (s.machine.x 10).toNat)
    (lf : byteAt s.machine.mem run.a.source run.a.n = 10)
    (pc : s.machine.pc = s.entry.input.imageBase+(7328#64))
    (budget : run.a.n-(s.machine.x 11).toNat < fuel) :
    ∃ code stop, ScalarLoopResult run s code stop := by
  induction fuel generalizing s with
  | zero => omega
  | succ fuel ih =>
    let p := (s.machine.x 11).toNat
    let keep := identKeep s.machine.mem run.a.source p
    have guard := scalar_guard_segment s pc
    by_cases outside : (s.machine.x 10).toNat ≤ (s.machine.x 11).toNat
    · refine ⟨scalarGuard,p,guard.located,guard.allowed,guard.base,guard.limit,?_,?_,?_,bound⟩
      · rw [guard.cursor]
      · simpa only [outside,↓reduceIte] using guard.pc
      · refine ⟨Nat.le_refl _,by omega,?_,?_⟩
        · intro i lower upper; omega
        · intro lower; omega
    · let guarded := Word.execute scalarGuard s
      have memory : guarded.machine.mem = s.machine.mem := by
        rw [Word.execute_machine]
        exact (scalar_guard_fields s.machine).2.2.1
      have guardPC : guarded.machine.pc = guarded.entry.input.imageBase+(7340#64) := by
        rw [Word.execute_entry]
        simpa only [outside,↓reduceIte] using guard.pc
      obtain ⟨decision,decided⟩ := scalar_decision run guarded (guard.base.trans base)
        (by rw [guard.base,memory]; exact descriptor) (by rw [guard.base,memory]; exact capacity)
        (by rw [guard.cursor]; exact bound) guardPC
      have predicate : identKeep guarded.machine.mem run.a.source (guarded.machine.x 11).toNat = keep := by
        rw [memory,guard.cursor]
      rw [predicate] at decided
      let front := scalarGuard++decision
      have joined : ScalarSegment s front (if keep then 1886 else 1889) :=
        ScalarSegment.append s scalarGuard decision _ _ guard decided
      by_cases continues : keep = true
      · have strictly : p < run.a.n := by
          by_cases equal : p = run.a.n
          · have stopped := lf_stops s.machine.mem run.a.source run.a.n lf
            change identKeep s.machine.mem run.a.source p = true at continues
            rw [equal,stopped] at continues
            contradiction
          · omega
        let hit := Word.execute front s
        have hitPC : hit.machine.pc = hit.entry.input.imageBase+(7544#64) := by
          rw [Word.execute_entry]
          simpa only [continues,↓reduceIte] using joined.pc
        have incrementLocated := scalar_increment_located hit hitPC
        let firstCode := front++scalarIncrement
        let next := Word.execute firstCode s
        have firstLocated : Word.Located SShape.shapedImage firstCode s :=
          (Word.located_append _ _ _ _).mpr ⟨joined.located,incrementLocated⟩
        have firstAllowed : firstCode.all scalarAllowed = true := by
          simp only [firstCode,List.all_append,joined.allowed,scalar_main_allowed.2.2.2.2.1,Bool.and_self]
        have inc := scalar_increment_fields hit.machine
        have nextBase : next.machine.x 6 = s.machine.x 6 := by
          dsimp only [next,firstCode]
          rw [Word.execute_append]
          exact (SClean.RegisterPath.execute scalarIncrement 6 hit (by decide +kernel)).trans joined.base
        have nextLimit : next.machine.x 10 = s.machine.x 10 := by
          dsimp only [next,firstCode]
          rw [Word.execute_append,Word.execute_machine]
          exact inc.2.1.trans joined.limit
        have nextNumber : (next.machine.x 11).toNat = p+1 := by
          dsimp only [next,firstCode]
          rw [Word.execute_append,Word.execute_machine,inc.1,joined.cursor]
          exact Lower.add_toNat (s.machine.x 11) 1 (by
            have small := input_small run.a run.memory run.contract
            change p+1 < 2^64
            omega)
        have nextPC : next.machine.pc = next.entry.input.imageBase+(7328#64) := by
          dsimp only [next,firstCode]
          rw [Word.execute_append,Word.execute_machine,inc.2.2.2,hitPC]
          simp only [Word.execute_entry]
          change (Word.execute front s).entry.input.imageBase+(7544#64)-(216#64) = s.entry.input.imageBase+(7328#64)
          rw [Word.execute_entry]
          bv_omega
        have input := scalar_code_input run s firstCode firstLocated firstAllowed base
        have protectedSource := scalar_code_slot run s firstCode firstLocated firstAllowed base 8424 (by simp)
        have protectedCapacity := scalar_code_slot run s firstCode firstLocated firstAllowed base 8432 (by simp)
        have nextDescriptor : next.machine.mem.readLE (next.machine.x 6+(8424#64)) 8 = run.a.source := by
          rw [nextBase]
          exact protectedSource.trans descriptor
        have nextCapacity : next.machine.mem.readLE (next.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64) := by
          rw [nextBase]
          exact protectedCapacity.trans capacity
        have nextLF : byteAt next.machine.mem run.a.source run.a.n = 10 := (input run.a.n (by omega)).trans lf
        obtain ⟨tail,stop,result⟩ := ih next (nextBase.trans base) nextDescriptor nextCapacity
          (by rw [nextNumber]; omega) (by rw [nextNumber,nextLimit]; change ¬ (s.machine.x 10).toNat ≤ p at outside; omega)
          nextLF nextPC (by rw [nextNumber]; change run.a.n-p < fuel+1 at budget; omega)
        have same : ∀ i, i ≤ run.a.n → identKeep next.machine.mem run.a.source i = identKeep s.machine.mem run.a.source i := by
          intro i ib
          unfold identKeep
          rw [input i (by omega),input (i+1) (by omega)]
        have rest := least_congr_bounded same result.bound result.least
        rw [nextNumber,nextLimit] at rest
        refine ⟨firstCode++tail,stop,?_,?_,?_,?_,?_,?_,least_one continues rest,result.bound⟩
        · exact (Word.located_append _ _ _ _).mpr ⟨firstLocated,result.located⟩
        · simp only [List.all_append,firstAllowed,result.allowed,Bool.and_self]
        · rw [Word.execute_append]; exact result.base.trans nextBase
        · rw [Word.execute_append]; exact result.limit.trans nextLimit
        · rw [Word.execute_append]; exact result.cursor
        · rw [Word.execute_append,result.pc,Word.execute_entry]
      · have stopped : keep = false := Bool.eq_false_iff.mpr continues
        refine ⟨front,p,joined.located,joined.allowed,joined.base,joined.limit,?_,?_,?_,bound⟩
        · rw [joined.cursor]
        · simpa only [stopped,Bool.false_eq_true,↓reduceIte] using joined.pc
        · refine ⟨Nat.le_refl _,by omega,?_,?_⟩
          · intro i lower upper; omega
          · intro _; exact stopped

theorem scalar_loop (run : Run 0) (s : FragmentV1Machine.State)
    (base : s.machine.x 6 = run.a.frames)
    (descriptor : s.machine.mem.readLE (s.machine.x 6+(8424#64)) 8 = run.a.source)
    (capacity : s.machine.mem.readLE (s.machine.x 6+(8432#64)) 8 = BitVec.ofNat 64 (run.a.n+64))
    (bound : (s.machine.x 11).toNat ≤ run.a.n)
    (ordered : (s.machine.x 11).toNat ≤ (s.machine.x 10).toNat)
    (lf : byteAt s.machine.mem run.a.source run.a.n = 10)
    (pc : s.machine.pc = s.entry.input.imageBase+(7328#64)) :
    ∃ code stop, ScalarLoopResult run s code stop :=
  scalar_loop_bounded (run.a.n+1) run s base descriptor capacity bound ordered lf pc (by omega)

#print axioms scalar_loop
end SDscan.Split.HelperIdent
