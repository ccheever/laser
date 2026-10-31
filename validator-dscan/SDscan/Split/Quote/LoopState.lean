import SDscan.Split.Quote.CommonLoop
import SDscan.Split.Quote.Future

/-! [inferred] The loop state carries actual source provenance, actual target
placement, common ghosts and the unchanged entry facts used at exhaustion.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — keep all loop obligations on the same pair of machine states.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

structure ScanState (run : Run 2) (s t : FragmentV1Machine.State) where
  future : Future run s
  relation : ScanRelation run s.machine t.machine
  targetEntry : t.entry = run.target.entry
  runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) t
  ghosts : s.initialized = t.initialized
  sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669)
  targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*4398)
  inside : s.machine.x 11 < s.machine.x 9
  saved : s.machine.mem.readLE (s.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738)

theorem input_small (run : Run 2) : run.a.n+64 < 2^64 := by
  have bound := run.contract.1
  change run.a.n ≤ 16777214 at bound
  omega

theorem ScanState.insideNat (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    (t.machine.x 11).toNat < (t.machine.x 9).toNat := by
  have inside := scan.inside
  rw [scan.relation.gp 11 (by decide),scan.relation.gp 9 (by decide),BitVec.lt_def] at inside
  exact inside

theorem ScanState.cursor_bound (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    (t.machine.x 11).toNat ≤ run.a.n := scan.relation.cursor_bound run _ _ scan.inside

theorem ScanState.permission (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    FragmentV1Machine.AccessAllowed t ⟨true,t.machine.x 1+t.machine.x 11,16⟩ := by
  have regions : s.entry.regions = t.entry.regions := by rw [scan.future.entry run s,scan.targetEntry,run.entry.canonical]; rfl
  exact SourceAvailable.qread run.a t (available_pair run.a s t (scan.future.available run s) regions scan.ghosts)
    scan.relation.source (scan.cursor_bound run s t)

theorem ScanState.leading (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t) :
    ∀ i, i < blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) →
      keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true := by
  intro i hi
  have spec := blockBoundary_spec (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16)
  have yes := spec.2.1 i hi
  rw [lane_load _ _ _ (by omega)] at yes
  have equal := quote_bytes run s.machine t.machine scan.relation.memory scan.relation.pointer scan.relation.source
    (scan.relation.gp 11 (by decide)) (scan.cursor_bound run s t) i (by omega)
  rw [equal]
  exact yes

theorem ScanState.zeroOrdinary (run : Run 2) (s t : FragmentV1Machine.State) (scan : ScanState run s t)
    (zero : (execList classify t.machine).x 0 = 0#64) :
    ∀ i, i < 16 → keepByte (s.machine.mem (sourcePointer s.machine+s.machine.x 11+BitVec.ofNat 64 i)) = true := by
  intro i hi
  rw [quote_bytes run s.machine t.machine scan.relation.memory scan.relation.pointer scan.relation.source
    (scan.relation.gp 11 (by decide)) (scan.cursor_bound run s t) i hi]
  exact classify_zero_ordinary t.machine scan.relation.quote scan.relation.escape scan.relation.lf zero i hi

#print axioms ScanState.permission
end SDscan.Split.Quote
