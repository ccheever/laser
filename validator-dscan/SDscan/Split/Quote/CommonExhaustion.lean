import SDscan.Split.Quote.CommonRecovery
import SDscan.Split.Quote.Exhaustion

/-! [inferred] Exhaustion and recovery are paired on different immutable
images. Equal frame words suffice; the overshooting cursor and quote byte
temporaries remain unconstrained until the caller restores them.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — recover contextual agreement without equating image bytes.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem readOnly_raw_memory (code : List Arm64.Instr) (yes : code.all readOnly = true) (s : Arm64.State) :
    (execList code s).mem = s.mem := by
  induction code generalizing s with
  | nil => rfl
  | cons instruction rest ih =>
    have checks := Bool.and_eq_true_iff.mp yes
    exact (ih checks.2 (Arm64.exec instruction s)).trans (readOnly_memory instruction checks.1 s)

theorem refusal_lr (s : Arm64.State) (openQuote : s.x 21 = 0#64) :
    (execList refusal s).x 30 = (execList refusal s).mem.readLE (s.x 6+0x49f0) 8 ∧
    (execList refusal s).pc = (execList refusal s).x 30 := by
  simp +instances [refusal,execList,exec_cb,Arm64.execMoveWide,Arm64.execLogical,openQuote,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,show (30 : Fin 31).val = 30 from rfl]

theorem common_exhaustion (run : Run 2) (s t : Arm64.State)
    (heap : CommonMemory run.a s.mem t.mem) (stack : s.sp = t.sp)
    (frame : s.x 6 = run.a.frames)
    (shared : ∀ r : Fin 31, r.val ∉ [0,1,4,8,11,22] → s.x r = t.x r)
    (vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r)
    (openQuote : s.x 21 = 0#64) :
    RegisterAgree 0 (execList (refusal++recovery) s) (execList (refusal++recovery) t) ∧
    CommonMemory run.a (execList (refusal++recovery) s).mem (execList (refusal++recovery) t).mem := by
  have equalBase := shared 6 (by decide)
  have targetFrame : t.x 6 = run.a.frames := equalBase.symm.trans frame
  have otherOpen : t.x 21 = 0#64 := (shared 21 (by decide)).symm.trans openQuote
  have sf := refusal_frame s openQuote
  have tf := refusal_frame t otherOpen
  have ss := refusal_status s openQuote
  have ts := refusal_status t otherOpen
  have refusedHeap : CommonMemory run.a (execList refusal s).mem (execList refusal t).mem := by
    rw [ss.2.2,ts.2.2,←equalBase]
    exact common_store run.a s.mem t.mem heap _ _ _
  have sourceBase : (execList refusal s).x 6 = run.a.frames := (sf.2.2 6 (by decide)).trans frame
  have targetBase : (execList refusal t).x 6 = run.a.frames := (tf.2.2 6 (by decide)).trans targetFrame
  have homes : ∀ off, off+8 ≤ 25904 →
      (execList refusal s).mem.readLE ((execList refusal s).x 6+BitVec.ofNat 64 off) 8 =
      (execList refusal t).mem.readLE ((execList refusal t).x 6+BitVec.ofNat 64 off) 8 := by
    intro off bound
    rw [sourceBase,targetBase]
    exact frame_word_common run _ _ refusedHeap off bound
  have link : (execList refusal s).x 30 = (execList refusal t).x 30 := by
    rw [(refusal_lr s openQuote).1,(refusal_lr t otherOpen).1,frame,targetFrame]
    exact frame_word_common run _ _ refusedHeap 0x49f0 (by decide)
  have pc : (execList refusal s).pc = (execList refusal t).pc := by
    rw [(refusal_lr s openQuote).2,(refusal_lr t otherOpen).2,link]
  have gp : ∀ r : Fin 31, r.val ∉ [4,8,11,22] → (execList refusal s).x r = (execList refusal t).x r := by
    intro r absent
    by_cases zero : r.val = 0
    · have eq : r = 0 := Fin.ext zero
      subst r
      exact ss.1.trans ts.1.symm
    by_cases one : r.val = 1
    · have eq : r = 1 := Fin.ext one
      subst r
      exact ss.2.1.trans ts.2.1.symm
    by_cases lr : r.val = 30
    · have eq : r = 30 := Fin.ext lr
      subst r
      exact link
    rw [sf.2.2 r (by simp_all),tf.2.2 r (by simp_all)]
    exact shared r (by simp_all)
  have v : ∀ r : Fin 32, 6 ≤ r.val → (execList refusal s).v r = (execList refusal t).v r := by
    intro r high
    rw [sf.2.1,tf.2.1]
    exact vectors r high
  have paired := recovery_registers _ _ (sf.1.trans (stack.trans tf.1.symm)) pc gp homes
    (refusal_status_slot s openQuote) v
  have ro : recovery.all readOnly = true := by decide +kernel
  rw [execList_append,execList_append]
  exact ⟨paired,by rw [readOnly_raw_memory recovery ro,readOnly_raw_memory recovery ro]; exact refusedHeap⟩

theorem refusal_ghosts (s t : FragmentV1Machine.State)
    (frame : s.machine.x 6 = t.machine.x 6) (ghosts : s.initialized = t.initialized) :
    (Word.execute refusal s).initialized = (Word.execute refusal t).initialized := by
  funext address
  simp +instances [refusal,Word.execute,Word.exec,FragmentV1Machine.written,Arm64.Conformance.stores,
    Arm64.execMemory,Arm64.execMoveWide,Arm64.execLogical,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,frame,ghosts]

theorem exhaustion_ghosts (s t : FragmentV1Machine.State)
    (frame : s.machine.x 6 = t.machine.x 6) (ghosts : s.initialized = t.initialized) :
    (Word.execute (refusal++recovery) s).initialized = (Word.execute (refusal++recovery) t).initialized := by
  have ro : ∀ instruction ∈ recovery, readOnly instruction = true := by
    have check : recovery.all readOnly = true := by decide +kernel
    exact List.all_eq_true.mp check
  rw [Word.execute_append,Word.execute_append,
    (readOnly_execute recovery ro _).2,(readOnly_execute recovery ro _).2]
  exact refusal_ghosts s t frame ghosts

#print axioms common_exhaustion
#print axioms exhaustion_ghosts
end SDscan.Split.Quote
