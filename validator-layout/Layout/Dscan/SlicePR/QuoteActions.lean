import Layout.Dscan.SlicePR.QuoteHit
import SDscan.Split.Quote.Outcome
import SDscan.Split.Quote.SourceSkip
import SDscan.Split.Quote.ExhaustInput
import SDscan.Split.Quote.RefusalPath
import SDscan.Split.Quote.Future

/-! [inferred] The existing hit and exhaustion constructions, augmented with
footprints on the exact lists used by their contextual outcomes. Recovery
continues through the saved return and caller word 761.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — retain the whole local path, including refusal and recovery.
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

theorem hit_action (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (future : Future run s)
    (related : ScanRelation run s.machine t.machine)
    (targetEntry : t.entry = run.target.entry)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) t)
    (ghosts : s.initialized = t.initialized)
    (sourcePC : s.machine.pc = s.entry.input.imageBase+BitVec.ofNat 64 (4*3669))
    (targetPC : t.machine.pc = t.entry.input.imageBase+BitVec.ofNat 64 (4*4398))
    (short : blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) < 16)
    (inside : (t.machine.x 11).toNat+blockBoundary (t.machine.mem.readLE (t.machine.x 1+t.machine.x 11) 16) <
      (t.machine.x 9).toNat) : ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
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
  have witness : ∃ outcome : ScanOutcome run s t, outcome.targetCode = probeHit := by
    refine ⟨⟨ordinaryRun k++one,probeHit,3677,Or.inl rfl,source_hit_nonempty k,located,path,?_⟩,rfl⟩
    refine ⟨by decide,?_,?_,?_,path.runtime _ _ runtime,?_,?_,finalGhosts⟩
    · simpa only [sourceInput] using pc
    · rw [Word.execute_entry]
      exact future.entry run s
    · rw [Word.execute_entry]
      exact targetEntry
    · rw [Dead.hit_dead]
      simpa only [Word.execute_machine,probeHit] using paired.1
    · simpa only [Word.execute_machine,probeHit] using paired.2
  obtain ⟨outcome,code⟩ := witness
  refine ⟨outcome,?_⟩
  rw [code]
  exact probe_hit_policy run slots t related.source bound related.quote related.escape related.lf
    (by rw [chosen]; exact short)

theorem exhaust_action (run : Run 2) (slots : List Nat) (s t : FragmentV1Machine.State) (future : Future run s)
    (related : ExhaustInput run s.machine t.machine)
    (targetEntry : t.entry = run.target.entry)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) t) (ghosts : s.initialized = t.initialized)
    (left right : List Arm64.Instr) (sourceScratch : left.all scratchCheck = true) (targetScratch : right.all scratchCheck = true)
    (located : Word.Located sourceImage (left++(refusal++recovery)) s)
    (path : TargetPath right t) (holds : PolicyPath (ReadFootprint run.a slots) right t)
    (targetPC : (Word.execute right t).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3719))
    (saved : s.machine.mem.readLE (s.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738)) :
    ∃ outcome : ScanOutcome run s t,
      PolicyPath (ReadFootprint run.a slots) outcome.targetCode t := by
  let p := Word.execute left s
  let q := Word.execute right t
  have pMachine : p.machine = execList left s.machine := Word.execute_machine _ _
  have qMachine : q.machine = execList right t.machine := Word.execute_machine _ _
  have after : ExhaustInput run p.machine q.machine := by
    rw [pMachine,qMachine]
    exact related.afterScratch run s.machine t.machine left right sourceScratch targetScratch
  have sf := scratch_execute left sourceScratch s.machine
  have savedP : p.machine.mem.readLE (p.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738) := by
    rw [pMachine,←sf.memory,←sf.gp 6 (by decide)]
    exact saved
  have qFrame : q.machine.x 6 = run.a.frames := (after.gp 6 (by decide)).symm.trans after.frame
  have qOpen : q.machine.x 21 = 0#64 := (after.gp 21 (by decide)).symm.trans after.openQuote
  have savedQ : q.machine.mem.readLE (q.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738) := by
    have equal := frame_word_common run p.machine.mem q.machine.mem after.memory 0x49f0 (by decide)
    change p.machine.mem.readLE (run.a.frames+(0x49f0 : Addr)) 8 = q.machine.mem.readLE (run.a.frames+(0x49f0 : Addr)) 8 at equal
    rw [qFrame,←equal,←after.frame]
    exact savedP
  have fullSafe := (safe_source_candidate run s (future.entry run s) (left++(refusal++recovery)) future.code
    located future.located future.safe future.returned).1
  rw [Word.safe_append] at fullSafe
  have frameChecked : (refusal++recovery).all frameOnly = true := by decide +kernel
  have reserved : ∀ instruction ∈ refusal++recovery, ReservedInstruction instruction := by
    have checked : (refusal++recovery).all reservedCheck = true := by decide +kernel
    intro instruction member
    exact reservedCheck_sound instruction (List.all_eq_true.mp checked instruction member)
  have regions : p.entry.regions = q.entry.regions := by
    rw [show p.entry = s.entry from Word.execute_entry _ _,show q.entry = t.entry from Word.execute_entry _ _,
      future.entry run s,targetEntry,run.entry.canonical]
    rfl
  have postGhosts := readonly_pair_ghosts left right s t (scratch_code_readOnly left sourceScratch)
    (scratch_code_readOnly right targetScratch) ghosts
  have transferred := safe_frame_path (refusal++recovery) frameChecked reserved p q
    (after.gp 6 (by decide)) regions postGhosts fullSafe.2
  have targetInput : q.entry.input = run.a := by rw [Word.execute_entry,targetEntry,run.entry.canonical]; rfl
  have continuation := refusal_recovery_path q (path.runtime _ _ runtime)
    (by simpa only [targetInput] using targetPC) qOpen (by simpa only [targetInput] using savedQ) transferred.1
  have whole := path.append right (refusal++recovery) t continuation
  have paired := common_exhaustion run p.machine q.machine after.memory after.stack after.frame after.gp after.vectors after.openQuote
  let r := Word.execute refusal p
  have sourceInput : r.entry.input = run.a := by rw [Word.execute_entry,Word.execute_entry,future.entry run s]; rfl
  have rPC : r.machine.pc = r.entry.input.imageBase+BitVec.ofNat 64 (4*738) := by
    rw [show r.machine = execList refusal p.machine from Word.execute_machine _ _,refusal_saved_lr p.machine after.openQuote,sourceInput]
    exact savedP
  have status : r.machine.mem.readLE (r.machine.x 6+0x47e8) 8 = 5#64 := by
    rw [show r.machine = execList refusal p.machine from Word.execute_machine _ _]
    exact refusal_status_slot p.machine after.openQuote
  have endPC := recovery_finished r rPC status
  have nonempty : left++(refusal++recovery) ≠ [] := by
    intro empty
    have length := congrArg List.length empty
    rw [List.length_append] at length
    change left.length+31 = 0 at length
    omega
  have witness : ∃ outcome : ScanOutcome run s t,
      outcome.targetCode = right++(refusal++recovery) := by
    refine ⟨⟨left++(refusal++recovery),right++(refusal++recovery),761,Or.inr rfl,nonempty,located,whole,?_⟩,rfl⟩
    refine ⟨by decide,?_,?_,?_,whole.runtime _ _ runtime,?_,?_,?_⟩
    · simpa only [Word.execute_append,sourceInput] using endPC
    · rw [Word.execute_entry]
      exact future.entry run s
    · rw [Word.execute_entry]
      exact targetEntry
    · rw [Dead.refusal_dead]
      simpa only [p,q,Word.execute_machine,execList_append] using paired.1
    · simpa only [p,q,Word.execute_machine,execList_append] using paired.2
    · simpa only [p,q,Word.execute_append] using transferred.2
  obtain ⟨outcome,code⟩ := witness
  refine ⟨outcome,?_⟩
  rw [code,policyPath_append]
  exact ⟨holds,recovery_policy run slots q qFrame⟩

end Layout.Dscan.SlicePR.QuoteReads
