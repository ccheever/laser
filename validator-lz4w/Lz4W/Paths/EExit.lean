import Lz4W.Paths.EState

/-! [inferred] Entry exits do not have LoopInv.limits: the size guards may fail.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — preserve the full frozen exit observation before setup.
-/
namespace Lz4W.Paths.E
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option linter.unusedSimpArgs false

/-- [observed] The two-word refusal accepts entry frames without assuming successful size guards. -/
theorem refusal_at (c : Context) (s : State) (location : s.pc = pc c 234)
    (image : Placed c.base s.mem) (frame : MemoryFrame c.args c.entry s)
    (abi : ABIFrame c.entry s) (answer : c.answer = none) :
    ∃ t, Exit c s t 2 ∧ t.x 0 = 0x00000000ffffffff := by
  let u := exec failMove s
  let t := exec (.branchReg 30 true) u
  have first : Segment c s u 1 :=
    segment_step_at c s image 234 failMove fail_word location (access_none rfl)
  have nextImage : Placed c.base u.mem :=
    placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint image first.frame
  have next : u.pc = pc c 235 := by
    change (exec failMove s).pc = _
    rw [fail_exec]
    change s.pc+4 = _
    rw [location]
    simp [pc,ptr,BitVec.add_assoc,← BitVec.ofNat_add]
  have second : Segment c u t 1 :=
    segment_step_at c u nextImage 235 (.branchReg 30 true) fail_ret_word next (access_none rfl)
  have both : Segment c s t 2 := segment_trans c s u t 1 1 first second
  have lr : u.x 30 = c.ret := by
    have hs : s.x 30 = c.ret := (abi.2.1 30 (by decide)).trans c.contract.returnAddress
    simpa [u,fail_exec,State.writeX] using hs
  have result : t.x 0 = 0xffffffff := by simp [t,u,fail_exec,State.writeX]
  refine ⟨t,⟨both.run,?_,?_,both.safe⟩,result⟩
  · refine ⟨by decide,?_,u,first.run,decode_at nextImage 235 _ fail_ret_word next,lr,rfl⟩
    change u.readX 30 = c.ret
    simpa [State.readX] using lr
  · rw [answer]
    refine ⟨?_,?_,?_,frame_trans frame both.frame,abi_trans abi both.abi⟩
    · simpa [resultWord] using result
    · simp [result]
    · intro out he; cases he

/-- [observed] Prepending an entry prefix retains the exact refusal word and real RET. -/
theorem refusal_after (c : Context) (s : State) (k : Nat)
    (seg : Segment c c.entry s k) (location : s.pc = pc c 234)
    (answer : c.answer = none) :
    ∃ t, Exit c c.entry t (k+2) ∧ t.x 0 = 0x00000000ffffffff := by
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed seg.frame
  obtain ⟨t,he,hresult⟩ := refusal_at c s location image seg.frame seg.abi answer
  exact ⟨t,exit_prepend c c.entry s t k 2 seg he,hresult⟩

/-- [observed] A final RET completes an entry prefix whose observation is already established. -/
theorem return_after (c : Context) (s : State) (k j : Nat)
    (seg : Segment c c.entry s k) (word : Image.instructions[j]? = some (.branchReg 30 true))
    (location : s.pc = pc c j) (observation : Observation c.args c.entry s c.answer) :
    ∃ t, Exit c c.entry t (k+1) := by
  let t := exec (.branchReg 30 true) s
  have image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint
    c.contract.placed seg.frame
  have last := segment_step_at c s image j (.branchReg 30 true) word location (access_none rfl)
  have both : Segment c c.entry t (k+1) := segment_trans c c.entry s t k 1 seg last
  have lr : s.x 30 = c.ret := (seg.abi.2.1 30 (by decide)).trans c.contract.returnAddress
  refine ⟨t,both.run,?_,?_,both.safe⟩
  · refine ⟨by omega,?_,s,?_,decode_at image j _ word location,lr,rfl⟩
    · change s.readX 30 = c.ret
      simpa [State.readX] using lr
    · simpa using seg.run
  · exact observation

#print axioms refusal_at
#print axioms refusal_after
#print axioms return_after
end Lz4W.Paths.E
