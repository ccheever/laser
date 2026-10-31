import SDscan.Split.Quote.MoreStep
import SDscan.Split.Quote.HitAction
import SDscan.Split.Quote.ExhaustBlock
import SDscan.Split.Quote.ExhaustPath

/-! [inferred] Every scan block either finds a real hit, exhausts at the
logical end, or consumes sixteen ordinary scalar bytes and repeats. Cursor
arithmetic is bounded by the actual canonical input, including padding.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — cover every classification and exhaustion case.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem ScanState.exhaust_pc (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (code : List Arm64.Instr) (raw : (execList code t.machine).pc = t.machine.pc-2716) :
    (Word.execute code t).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3719) := by
  rw [Word.execute_machine,raw,scan.targetPC]
  have input : t.entry.input = run.a := by rw [scan.targetEntry,run.entry.canonical]; rfl
  rw [input]
  bv_omega

theorem scan_block (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    Nonempty (ScanOutcome run s t) ∨ Nonempty (MoreStep run s t scan) := by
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
      exact scan_exhaust_block run s t scan remaining endCursor ordinary _ path (by decide +kernel) pc
  · have spec := blockBoundary_spec (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16)
    generalize chosen : blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) = k at spec
    have short : k < 16 := by
      apply Classical.byContradiction
      intro no
      have equal : k = 16 := by omega
      have maskZero := (blockBoundary_zero (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16)).mpr (chosen.trans equal)
      exact zero (by rw [classify_mask t.machine scan.relation.quote scan.relation.escape scan.relation.lf,maskZero]; rfl)
    by_cases inside : (t.machine.x 11).toNat+k < (t.machine.x 9).toNat
    · exact Or.inl (scan_hit_action run s t scan.future scan.relation scan.targetEntry scan.runtime scan.ghosts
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
      exact scan_exhaust_block run s t scan remaining endCursor ordinary _ path (by decide +kernel) pc

#print axioms scan_block
end SDscan.Split.Quote
