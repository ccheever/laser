import Lz4W.Machine.Run

-- @ref LLP 0010.002#2-choices — reuse Image.decoded_eq without changing statements.

/-! [observed] Worked path: words 234–235, MOVN w0,#0 followed by RET x30.
The proof consumes the frozen invariant and supplies its complete exit record.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — a real word path exercises the shared helpers.
-/
namespace Lz4W.Machine
open Validator Arm64
open Split
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

def failMove : Instr := .moveWide .w32 .movn 0 0 0

theorem fail_word : Image.instructions[234]? = some failMove := by
  rw [Image.lookup_eq]
  rfl
theorem fail_ret_word : Image.instructions[235]? = some (.branchReg 30 true) := by
  rw [Image.lookup_eq]
  rfl

theorem fail_exec (s : State) : exec failMove s = {s.writeX 0 0xffffffff with pc := s.pc+4} := rfl

theorem refusal_exit_at (c : Context) (why : Refusal) (a : Abstract.State) (s : State)
    (h : LoopInv c (.refused why) a s) : ∃ t, Exit c s t 2 := by
  have hphase : a.phase = .refuse := by
    have hp := h.phase
    cases he : a.phase <;> simp_all [PhaseAt]
  have answer : c.answer = none := by
    rw [← h.answer]
    simp [Abstract.resume, Abstract.walk, hphase]
  let u := exec failMove s
  let t := exec (.branchReg 30 true) u
  have first : Segment c s u 1 :=
    segment_step_at c s h.image 234 failMove fail_word h.location (access_none rfl)
  have image : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image first.frame
  have next : u.pc = pc c 235 := by
    change (exec failMove s).pc = _
    rw [fail_exec]
    change s.pc+4 = _
    rw [show s.pc = pc c 234 from h.location]
    simp [pc, ptr, BitVec.add_assoc, ← BitVec.ofNat_add]
  have second : Segment c u t 1 :=
    segment_step_at c u image 235 (.branchReg 30 true) fail_ret_word next (access_none rfl)
  have both : Segment c s t 2 := segment_trans c s u t 1 1 first second
  have lr : u.x 30 = c.ret := by
    have hs : s.x 30 = c.ret := (h.abi.2.1 30 (by decide)).trans c.contract.returnAddress
    simpa [u, fail_exec, State.writeX] using hs
  have result : t.x 0 = 0xffffffff := by simp [t, u, fail_exec, State.writeX]
  refine ⟨t, both.run, ?_, ?_, both.safe⟩
  · refine ⟨by decide, ?_, u, first.run, decode_at image 235 _ fail_ret_word next, lr, rfl⟩
    change u.readX 30 = c.ret
    simpa [State.readX] using lr
  · rw [answer]
    refine ⟨?_, ?_, ?_, frame_trans h.frame both.frame, abi_trans h.abi both.abi⟩
    · simpa [resultWord] using result
    · simp [result]
    · intro out he; cases he

theorem route_refused_iff (c : Context) (cut : Cut) (a : Abstract.State) (s : State) (why : Refusal) :
    route c cut a s = .refused why ↔ cut = .refused why := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp, h16, h32, ho, hin]

/-- [observed] The worked path also discharges R's uniformly quantified refusal slice. -/
theorem refusal_exit (why : Refusal) : RefusalExit why := by
  intro c cut a s h hr
  have hc := (route_refused_iff c cut a s why).mp hr
  subst cut
  obtain ⟨t, ht⟩ := refusal_exit_at c why a s h
  exact Or.inr ⟨t, 2, by unfold credit cutWeight; omega, ht⟩

end Lz4W.Machine
