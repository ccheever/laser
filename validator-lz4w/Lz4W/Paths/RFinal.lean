import Lz4W.Machine
import Validator.Lower.Conditions

/-! [observed] R's successful return: exact logical length and a real RET x30.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — prove the frozen return words.
-/
namespace Lz4W.Paths.R
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def successSub : Instr := .addSub .x64 true false 0 2 (.shifted 4 .lsl 0)

theorem success_word : Image.instructions[243]? = some successSub := by decide
theorem success_ret_word : Image.instructions[244]? = some (.branchReg 30 true) := by decide

theorem success_exec (s : State) :
    exec successSub s = {s.writeX 0 (s.x 2 - s.x 4) with pc := s.pc + 4} := by
  simp [successSub, execAdd, operand, shift, State.read, State.write,
    Width.bits, State.readX, BitVec.shiftLeft_zero, Lower.sub_value]

/-- [observed] Cancellation needs no assumption about the base address. -/
theorem ptr_sub_base (base : Addr) (n : Nat) :
    ptr base n - base = BitVec.ofNat 64 n := by
  simp [ptr, BitVec.add_comm base, BitVec.add_sub_cancel]

theorem final_return_at (c : Context) (a : Abstract.State) (s : State)
    (h : LoopInv c .success a s) : ∃ t, Exit c s t 2 := by
  have hphase : a.phase = .accept := by
    have hp := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  have answer : c.answer = some a.out := by
    rw [← h.answer]
    simp [Abstract.resume, Abstract.walk, hphase, h.capacity]
  have scalar := h.scalars
  simp only [Cursors] at scalar
  let u := exec successSub s
  let t := exec (.branchReg 30 true) u
  have first : Segment c s u 1 :=
    segment_step_at c s h.image 243 successSub success_word h.location (access_none rfl)
  have image : Placed c.base u.mem := by simpa [u, success_exec, State.writeX] using h.image
  have next : u.pc = pc c 244 := by
    change (exec successSub s).pc = _
    rw [success_exec]
    change s.pc + 4 = _
    rw [show s.pc = pc c 243 from h.location]
    simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have second : Segment c u t 1 :=
    segment_step_at c u image 244 (.branchReg 30 true) success_ret_word next (access_none rfl)
  have both : Segment c s t 2 := segment_trans c s u t 1 1 first second
  have lr : u.x 30 = c.ret := by
    have hs : s.x 30 = c.ret := (h.abi.2.1 30 (by decide)).trans c.contract.returnAddress
    simpa [u, success_exec, State.writeX] using hs
  have result : t.x 0 = BitVec.ofNat 64 a.out.size := by
    simp [t, u, success_exec, State.writeX, scalar.2.2.1, scalar.2.2.2.2.1, ptr_sub_base]
  have bound : a.out.size < 2^32 := by
    have := h.limits.2
    have := h.capacity
    unfold Lz4Spec.maxBytes at *
    omega
  have enc : (BitVec.ofNat 32 a.out.size).setWidth 64 = BitVec.ofNat 64 a.out.size :=
    BitVec.setWidth_ofNat_of_le_of_lt (by decide) bound
  have notFail : BitVec.ofNat 32 a.out.size ≠ 0xffffffff#32 := by
    intro he
    have he := congrArg BitVec.toNat he
    have := h.limits.2
    have := h.capacity
    change a.out.size % 2^32 = 4294967295 at he
    rw [Nat.mod_eq_of_lt bound] at he
    unfold Lz4Spec.maxBytes at *
    omega
  refine ⟨t, both.run, ?_, ?_, both.safe⟩
  · refine ⟨by decide, ?_, u, first.run, decode_at image 244 _ success_ret_word next, lr, rfl⟩
    change u.readX 30 = c.ret
    simpa [State.readX] using lr
  · rw [answer]
    refine ⟨?_, ?_, ?_, frame_trans h.frame both.frame, abi_trans h.abi both.abi⟩
    · simpa [resultWord, result] using enc.symm
    · simpa [result] using notFail
    · intro out he
      cases he
      exact ⟨h.capacity, by simpa [t, u, success_exec, State.writeX, exec] using h.historyBytes⟩

theorem route_success_iff (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .success ↔ cut = .success := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp, h16, h32, ho, hin]

theorem finalReturn : FinalReturn := by
  intro c cut a s h hr
  have hc := (route_success_iff c cut a s).mp hr
  subst cut
  obtain ⟨t, ht⟩ := final_return_at c a s h
  exact Or.inr ⟨t, 2, by unfold credit cutWeight; omega, ht⟩

end Lz4W.Paths.R
