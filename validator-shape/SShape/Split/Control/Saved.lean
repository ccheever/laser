import SShape.Split.Control.MemoryOps

/-! [inferred] A saved-link load relates its actual eight-byte payloads. The
source's initialized first byte activates the pre-existing origin relation;
no target safety or value premise is used.
-- @ref LLP 0002.003#34-producers — interpret saved LR words in actual machine states.
-/
namespace SShape.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

 theorem saved_form (load : Bool) (size : Arm64.Size) (rn : Reg) (mode : Address)
    (form : STune.Split.Control.memoryForm (.memory load size 30 rn mode) = true) :
    size = .x ∧ rn = 6 ∧ ∃ off, mode = .offset off ∧ off.toNat%8 = 0 ∧ off.toNat+8 ≤ 25904 ∧
      off.toNat ∈ SPromote.Context.links := by
  simp [STune.Split.Control.memoryForm] at form
  refine ⟨form.2.1.1,form.2.1.2,?_⟩
  cases mode with
  | offset off =>
    have remaining := Bool.and_eq_true_iff.mp form.2.2
    have conditions := Bool.and_eq_true_iff.mp remaining.1
    have aligned : off.toNat%8 = 0 := of_decide_eq_true conditions.1
    have upper : off.toNat ≤ 25896 := of_decide_eq_true conditions.2
    exact ⟨off,rfl,aligned,by omega,of_decide_eq_true remaining.2⟩
  | reg rm extend amount => simp_all
  | pre off => simp_all
  | post off => simp_all

 theorem saved_load_value (state : Arm64.State) (frame : Addr) (base : state.x 6 = frame) (off : Addr) :
    (Arm64.exec (.memory true .x 30 6 (.offset off)) state).x 30 = state.mem.readLE (frame+off) 8 := by
  have value := load_register state .x (30 : Fin 31) (6 : Fin 31) (.offset off) trivial (by decide) (30 : Fin 31)
  change (Arm64.exec (.memory true .x (Recipe.reg (30 : Fin 31)) (Recipe.reg (6 : Fin 31)) (.offset off)) state).x 30 = _
  simpa [Arm64.address,Recipe.read_reg,base,Arm64.Size.bytes] using value

 theorem saved_load_origin (run : Run) (source target : FragmentV1Machine.State) (heap : Heap run source target)
    (off : Addr) (member : off.toNat ∈ SPromote.Context.links)
    (initialized : source.initialized (run.a.frames+off) = true) :
    ReturnOrigin run
      ((Word.exec (.memory true .x 30 6 (.offset off)) source).machine.x 30)
      ((Word.exec (.memory true .x 30 6 (.offset off)) target).machine.x 30) := by
  have encoded : BitVec.ofNat 64 off.toNat = off := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have words := heap.words off.toNat member (by rw [encoded]; exact initialized)
  rw [encoded] at words
  change ReturnOrigin run ((Arm64.exec (.memory true .x 30 6 (.offset off)) source.machine).x 30) ((Arm64.exec (.memory true .x 30 6 (.offset off)) target.machine).x 30)
  rw [saved_load_value source.machine run.a.frames heap.sourceBase off,
    saved_load_value target.machine run.a.frames heap.targetBase off]
  exact words

end SShape.Split.Control
