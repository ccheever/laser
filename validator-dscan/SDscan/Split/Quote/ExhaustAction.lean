import SDscan.Split.Quote.ExhaustInput
import SDscan.Split.Quote.Outcome
import SDscan.Split.Quote.RefusalPath
import SDscan.Split.Quote.Future

/-! [inferred] Both physical exhausted routes share this complete contextual
action. Source safety is extracted from the same returning source future;
frame accesses and ghosts transfer to one actual target continuation.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — meet word 761 after justifying every dead exhaustion value.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scan_exhaust_action (run : Run 2) (s t : FragmentV1Machine.State) (future : Future run s)
    (related : ExhaustInput run s.machine t.machine)
    (targetEntry : t.entry = run.target.entry)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 2) t) (ghosts : s.initialized = t.initialized)
    (left right : List Arm64.Instr) (sourceScratch : left.all scratchCheck = true) (targetScratch : right.all scratchCheck = true)
    (located : Word.Located sourceImage (left++(refusal++recovery)) s)
    (path : TargetPath right t)
    (targetPC : (Word.execute right t).machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*3719))
    (saved : s.machine.mem.readLE (s.machine.x 6+0x49f0) 8 = run.a.imageBase+BitVec.ofNat 64 (4*738)) :
    Nonempty (ScanOutcome run s t) := by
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
  refine ⟨⟨left++(refusal++recovery),right++(refusal++recovery),761,Or.inr rfl,nonempty,located,whole,?_⟩⟩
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

#print axioms scan_exhaust_action
end SDscan.Split.Quote
