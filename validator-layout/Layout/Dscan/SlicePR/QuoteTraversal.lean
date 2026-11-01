import Layout.Dscan.SlicePR.QuoteActions
import SDscan.Split.Quote.LoopBlock
import SDscan.Split.Quote.EntryFacts
import SDscan.Split.Quote.SourceExhaust

/-! [inferred] Instrument Quote's existing finite-source traversal. Both
physical exhaustion routes retain the complete refusal/recovery footprint;
the recursive branch consumes the same real sixteen-byte scalar segment.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compose footprints on the actual macro outcome.
-/
namespace Layout.Dscan.SlicePR.QuoteReads
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open SDscan.Split.Quote
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem entry_exhaust (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (future : Future run s)
    (boundary : ContextBoundary run 3669 s t) (facts : QuoteEntryFacts run s)
    (done : s.machine.x 9 ≤ s.machine.x 11) : ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
  have sourceInput : s.entry.input = run.a := by rw [future.entry run s]; rfl
  have targetInput : t.entry.input = run.a := by rw [boundary.targetEntry,run.entry.canonical]; rfl
  have sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by rw [sourceInput]; exact boundary.sourcePC
  have targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*3669) := by
    rw [targetInput,←boundary.registers.pc,boundary.sourcePC]
  have cursor := boundary.registers.registers.1 11 (Or.inl (by decide))
  have limit := boundary.registers.registers.1 9 (Or.inl (by decide))
  have targetDone : t.machine.x 9 ≤ t.machine.x 11 := by rw [←cursor,←limit]; exact done
  have path := entry_exhaust_path t boundary.runtime targetPC
  have pc := entry_exhaust_pc t targetPC targetDone
  have related : ExhaustInput run s.machine t.machine := by
    refine ⟨boundary.memory,boundary.registers.stack,?_,?_,future.frame run s,facts.openQuote⟩
    · intro r absent
      have eight : r.val ≠ 8 := by simp_all
      exact boundary.registers.registers.1 r (Or.inl eight)
    · intro r high
      exact boundary.registers.registers.2 r (Or.inl high)
  have located := source_exhaust_tail_located s sourcePC done facts.openQuote
    (by simpa only [sourceInput] using facts.savedReturn)
  apply exhaust_action run slots s t future related boundary.targetEntry boundary.runtime boundary.ghosts
    scalarGuard entryExhaust (by simpa only [scalarGuard] using scalar_guard_scratch) (by decide +kernel)
    _ path (entry_exhaust_policy run slots t) (by simpa only [targetInput] using pc) facts.savedReturn
  simpa only [List.append_assoc] using located


theorem exhaust_block (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (k : Nat) (endCursor : (s.machine.x 11).toNat+k = (s.machine.x 9).toNat)
    (ordinary : ∀ i, i < k → keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true)
    (right : List Arm64.Instr) (path : TargetPath right t) (scratch : right.all scratchCheck = true)
    (pc : (Word.execute right t).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3719))
    (holds : PolicyPath (ReadFootprint run.a slots) right t) :
    ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
  have sourceInput : s.entry.input = run.a := by rw [scan.future.entry run s]; rfl
  have candidate := source_exhaust_located s k scan.sourcePC endCursor ordinary scan.relation.openQuote
    (by simpa only [sourceInput] using scan.saved)
  have sourceScratch : (ordinaryRun k++scalarGuard).all scratchCheck = true := by
    rw [List.all_append,ordinaryRun_scratch]
    simpa only [scalarGuard,Bool.true_and] using scalar_guard_scratch
  apply exhaust_action run slots s t scan.future (scan.relation.exhaustInput run _ _)
    scan.targetEntry scan.runtime scan.ghosts (ordinaryRun k++scalarGuard) right sourceScratch scratch
    _ path holds pc scan.saved
  simpa only [List.append_assoc] using candidate


theorem block (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    (∃ outcome : ScanOutcome run s t, PolicyPath (ReadFootprint run.a slots) outcome.targetCode t) ∨
      Nonempty (MoreStep run s t scan) := by
  have cursor := scan.relation.gp 11 (by decide)
  have limit := scan.relation.gp 9 (by decide)
  have ordered := scan.insideNat run s t
  have bound := scan.cursor_bound run s t
  have small := input_small run
  by_cases zero : (execList classify t.machine).x 0 = 0#64
  · by_cases more : (t.machine.x 11).toNat+16 < (t.machine.x 9).toNat
    · exact Or.inr (more_step run s t scan zero more)
    · apply Or.inl
      let remaining := (t.machine.x 9).toNat-(t.machine.x 11).toNat
      have endCursor : (s.machine.x 11).toNat+remaining = (s.machine.x 9).toNat := by
        rw [cursor,limit]
        dsimp only [remaining]
        omega
      have ordinary : ∀ i, i < remaining → keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true := by
        intro i hi
        apply scan.zeroOrdinary run s t zero i
        dsimp only [remaining] at hi
        omega
      have nowrap : (t.machine.x 11).toNat+16 < 2^64 := by omega
      have done : t.machine.x 9 ≤ t.machine.x 11+16 := by
        rw [BitVec.le_def,show (t.machine.x 11+16).toNat = (t.machine.x 11).toNat+16 from Lower.add_toNat _ 16 nowrap]
        omega
      have path := zero_exhaust_path t scan.runtime scan.targetPC (scan.permission run s t) zero done
      have pc := scan.exhaust_pc run s t _ (zero_exhausted_pc t.machine zero done)
      exact exhaust_block run slots s t scan remaining endCursor ordinary _ path (by decide +kernel) pc
        (zero_exhaust_policy run slots t scan.relation.source bound)
  · have spec := blockBoundary_spec (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16)
    generalize chosen : blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) = k at spec
    have short : k < 16 := by
      apply Classical.byContradiction
      intro no
      have equal : k = 16 := by omega
      have maskZero := (blockBoundary_zero (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16)).mpr (chosen.trans equal)
      exact zero (by rw [classify_mask t.machine scan.relation.quote scan.relation.escape scan.relation.lf,maskZero]; rfl)
    by_cases inside : (t.machine.x 11).toNat+k < (t.machine.x 9).toNat
    · exact Or.inl (hit_action run slots s t scan.future scan.relation scan.targetEntry scan.runtime scan.ghosts
        scan.sourcePC scan.targetPC (by rw [chosen]; exact short) (by rw [chosen]; exact inside))
    · apply Or.inl
      let remaining := (t.machine.x 9).toNat-(t.machine.x 11).toNat
      have endCursor : (s.machine.x 11).toNat+remaining = (s.machine.x 9).toNat := by
        rw [cursor,limit]
        dsimp only [remaining]
        omega
      have ordinary : ∀ i, i < remaining → keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true := by
        intro i hi
        apply scan.leading run s t i
        rw [chosen]
        dsimp only [remaining] at hi
        omega
      have nowrap : (t.machine.x 11).toNat+k < 2^64 := by omega
      have done : t.machine.x 9 ≤ t.machine.x 11+BitVec.ofNat 64 k := by
        rw [BitVec.le_def,Lower.add_toNat _ k nowrap]
        omega
      have path := nonzero_exhaust_path t scan.runtime scan.targetPC (scan.permission run s t) zero
      have raw := nonzero_exhausted_pc t.machine scan.relation.quote scan.relation.escape scan.relation.lf zero
        (by rw [chosen]; exact done)
      have pc := scan.exhaust_pc run s t _ raw
      exact exhaust_block run slots s t scan remaining endCursor ordinary _ path (by decide +kernel) pc
        (nonzero_exhaust_policy run slots t scan.relation.source bound)


theorem compose (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (step : MoreStep run s t scan) (rest : ScanOutcome run step.source step.target)
    (holds : PolicyPath (ReadFootprint run.a slots) rest.targetCode step.target) :
    ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
  have later : Word.Located sourceImage rest.sourceCode (Word.execute (ordinaryRun 16) s) := by
    rw [←step.sourceExecuted]
    exact rest.located
  have laterPath : TargetPath rest.targetCode (Word.execute (classify++advance) t) := by
    rw [←step.targetExecuted]
    exact rest.path
  have sourceFinal : Word.execute (ordinaryRun 16++rest.sourceCode) s = Word.execute rest.sourceCode step.source := by
    rw [Word.execute_append,←step.sourceExecuted]
  have targetFinal : Word.execute ((classify++advance)++rest.targetCode) t = Word.execute rest.targetCode step.target := by
    rw [Word.execute_append,←step.targetExecuted]
  refine ⟨⟨ordinaryRun 16++rest.sourceCode,(classify++advance)++rest.targetCode,rest.join,rest.cases,?_,
    (Word.located_append sourceImage _ _ s).mpr ⟨step.located,later⟩,
    step.path.append _ _ t laterPath,?_⟩,?_⟩
  · intro empty
    have length := congrArg List.length empty
    rw [List.length_append,ordinaryRun_length,List.length_nil] at length
    omega
  · rw [sourceFinal,targetFinal]
    exact rest.boundary

  · rw [policyPath_append]
    refine ⟨advance_policy run slots t scan.relation.source (scan.cursor_bound run s t),?_⟩
    rw [←step.targetExecuted]
    exact holds


theorem loop (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
  have solve : ∀ n, ∀ (s t : FragmentV1Machine.State) (scan : ScanState run s t),
      scan.future.code.length = n → ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
    intro n
    induction n using Nat.strongRecOn with
    | ind n ih =>
      intro s t scan length
      rcases block run slots s t scan with terminal | more
      · exact terminal
      · obtain ⟨step⟩ := more
        have less : step.next.future.code.length < n := by rw [←length]; exact step.decreases run s t scan
        obtain ⟨rest,holds⟩ := ih step.next.future.code.length less step.source step.target step.next rfl
        exact compose run slots s t scan step rest holds
  exact solve scan.future.code.length s t scan rfl


end Layout.Dscan.SlicePR.QuoteReads
