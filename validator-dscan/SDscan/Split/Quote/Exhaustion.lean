import SDscan.Split.Quote.LocalHit
import SDscan.Split.Quote.Recovery

/-! [inferred] Exhaustion admits unequal cursor, byte temporaries, scratch
registers and flags at 3719. The actual refusal and recovery instructions
restore the stronger agreement needed at 761.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — justify dead cursors through their real continuation.
-/
namespace SDscan.Split.Quote
open Validator Showcase Lower
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure ExhaustAgree (s t : Arm64.State) : Prop where
  memory : s.mem = t.mem
  stack : s.sp = t.sp
  gp : ∀ r : Fin 31, r.val ∉ [0,1,4,8,11,22] → s.x r = t.x r
  vectors : ∀ r : Fin 32, 6 ≤ r.val → s.v r = t.v r

theorem refusal_frame (s : Arm64.State) (openQuote : s.x 21 = 0#64) :
    (execList refusal s).sp = s.sp ∧ (execList refusal s).v = s.v ∧
    (∀ r : Fin 31, r.val ∉ [0,1,30] → (execList refusal s).x r = s.x r) := by
  refine ⟨rfl,rfl,?_⟩
  intro r absent
  have h0 : r.val ≠ 0 := by simp_all
  have h1 : r.val ≠ 1 := by simp_all
  have h30 : r.val ≠ 30 := by simp_all
  have rz : r ≠ 0 := fun h => h0 (congrArg Fin.val h)
  have ro : r ≠ 1 := fun h => h1 (congrArg Fin.val h)
  simp +instances [refusal,execList,exec_cb,Arm64.execMoveWide,Arm64.execLogical,openQuote,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes,
    Arm64.State.write,Arm64.State.writeX,Arm64.State.read,Arm64.State.readX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,h0,h1,h30,rz,ro]

theorem refusal_status_slot (s : Arm64.State) (openQuote : s.x 21 = 0#64) :
    ((execList refusal s).mem).readLE ((execList refusal s).x 6+0x47e8) 8 = 5#64 := by
  rw [(refusal_status s openQuote).2.2,(refusal_frame s openQuote).2.2 6 (by decide)]
  exact Lower.FragmentV1.readLE_writeLE _ _ 8 _ (by decide)

theorem exhaustion_recovery (s t : Arm64.State) (related : ExhaustAgree s t)
    (openQuote : s.x 21 = 0#64) :
    HitAgree (execList (refusal++recovery) s) (execList (refusal++recovery) t) := by
  have frame := related.gp 6 (by decide)
  have otherOpen : t.x 21 = 0#64 := (related.gp 21 (by decide)).symm.trans openQuote
  have refused := refusal_cursor_dead s t openQuote otherOpen frame related.memory
  have sf := refusal_frame s openQuote
  have tf := refusal_frame t otherOpen
  have shared : ∀ r : Fin 31, r.val ∉ [4,8,11,22] →
      (execList refusal s).x r = (execList refusal t).x r := by
    intro r absent
    by_cases zero : r.val = 0
    · have eq : r = 0 := Fin.ext zero
      subst r
      exact refused.2.1
    by_cases one : r.val = 1
    · have eq : r = 1 := Fin.ext one
      subst r
      exact refused.2.2.1
    by_cases lr : r.val = 30
    · have eq : r = 30 := Fin.ext lr
      subst r
      exact refused.2.2.2.1
    rw [sf.2.2 r (by simp_all),tf.2.2 r (by simp_all)]
    exact related.gp r (by simp_all)
  have recovered := recovery_congr (execList refusal s) (execList refusal t)
    refused.1 (sf.1.trans (related.stack.trans tf.1.symm)) refused.2.2.2.2 shared
      (refusal_status_slot s openQuote)
  rw [execList_append,execList_append]
  refine ⟨recovered.1,recovered.2.1,recovered.2.2.1,recovered.2.2.2.1,recovered.2.2.2.2,?_⟩
  intro r high
  change (execList refusal s).v r = (execList refusal t).v r
  rw [sf.2.1,tf.2.1]
  exact related.vectors r high

#print axioms exhaustion_recovery
end SDscan.Split.Quote
