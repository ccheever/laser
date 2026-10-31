import SDscan.Split.Quote.Outcome
import SDscan.Split.Quote.CommonLoop
import SDscan.Split.Quote.SourceSkip
import SDscan.Split.Quote.ClassifierHit
import SDscan.Split.Quote.ScratchPaths

/-! [inferred] Assemble the positive-mask case into a contextual outcome.
The scalar snippet is located in the actual source future, and every target
instruction is fetched and safe on the same computed path.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — meet the frozen continuation at 3677.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scan_hit_action (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s)
    (related : ScanRelation run s.machine t.machine)
    (targetEntry : t.entry = run.target.entry)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) t)
    (ghosts : s.initialized = t.initialized)
    (sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (short : blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) < 16)
    (inside : (t.machine.x 11).toNat+blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) <
      (t.machine.x 9).toNat) : Nonempty (ScanOutcome run s t) := by
  generalize chosen : blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) = k at *
  have cursor := related.gp 11 (by decide)
  have limit := related.gp 9 (by decide)
  have bound : (t.machine.x 11).toNat ≤ run.a.n := by have := related.limit; omega
  have bytes := quote_bytes run s.machine t.machine related.memory related.pointer related.source cursor bound
  have ordinary : ∀ i, i < k → keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true := by
    intro i hi
    have spec := blockBoundary_spec (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16)
    rw [chosen] at spec
    have yes := spec.2.1 i hi
    rw [lane_load _ _ _ (by omega),←bytes i (by omega)] at yes
    exact yes
  have scalarInside : (s.machine.x 11).toNat+k < (s.machine.x 9).toNat := by rw [cursor,limit]; exact inside
  have located := source_hit_located s k sourcePC scalarInside ordinary
  have pc := source_hit_pc s k sourcePC scalarInside ordinary
  have regions : s.entry.regions = t.entry.regions := by rw [future.entry run s,targetEntry,run.entry.canonical]; rfl
  have available := available_pair run.a s t (future.available run s) regions ghosts
  have permission := SourceAvailable.qread run.a t available related.source bound
  have targetInside : t.machine.x 11+BitVec.ofNat 64 k < t.machine.x 9 := by
    rw [BitVec.lt_def,Lower.add_toNat _ _ (by have := (t.machine.x 9).isLt; omega)]
    exact inside
  have input : t.entry.input = run.a := by rw [targetEntry,run.entry.canonical]; rfl
  obtain ⟨certificate⟩ := probe_hit_path run.a t input runtime targetPC related.quote related.escape related.lf permission
    (by rw [chosen]; exact short) (by rw [chosen]; exact targetInside)
  have path := targetPath_of_checked probeHit t certificate.decoded certificate.safe certificate.inCode (by decide +kernel)
  have paired := common_hit run s.machine t.machine related.memory related.stack related.pc related.gp related.vectors
    related.pointer related.source bound related.quote related.escape related.lf (by rw [chosen]; exact short)
    (by rw [chosen]; exact inside)
  rw [chosen] at paired
  have sourceReadOnly : (ordinaryRun k++one).all readOnly = true := by
    rw [List.all_append,ordinaryRun_readOnly]
    decide +kernel
  have targetReadOnly : probeHit.all readOnly = true := by decide +kernel
  have finalGhosts := readonly_pair_ghosts (ordinaryRun k++one) probeHit s t sourceReadOnly targetReadOnly ghosts
  have sourceInput : s.entry.input = run.a := by rw [future.entry run s]; rfl
  refine ⟨⟨ordinaryRun k++one,probeHit,3677,Or.inl rfl,source_hit_nonempty k,located,path,?_⟩⟩
  refine ⟨by decide,?_,?_,?_,path.runtime _ _ runtime,?_,?_,finalGhosts⟩
  · simpa only [sourceInput] using pc
  · rw [Word.execute_entry]
    exact future.entry run s
  · rw [Word.execute_entry]
    exact targetEntry
  · rw [Dead.hit_dead]
    simpa only [Word.execute_machine,probeHit] using paired.1
  · simpa only [Word.execute_machine,probeHit] using paired.2

#print axioms scan_hit_action
end SDscan.Split.Quote
