import Lz4W.Paths.RFinal

/-! [observed] The end-check transition retains the shared history and answer.
The actual input end is supplied by the frozen `CutFacts.endCheck` guard.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — actual-end semantics.
-/
namespace Lz4W.Paths.R
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def terminalState (a : Abstract.State) (ok : Bool) : Abstract.State :=
  {a with phase := if ok then .accept else .refuse}

def terminalCut (why : Refusal) (ok : Bool) : Cut :=
  if ok then .success else .refused why

theorem end_step (c : Context) (a : Abstract.State) (lit : Nat)
    (hp : a.phase = .endCheck lit) (pos : a.pos = c.args.n) :
    Abstract.step c.input c.args.cap a =
      terminalState a (Lz4Spec.ending a.lastMatch lit a.out.size) := by
  have size : c.input.size = c.args.n := bytes_size _ _ _
  simp [Abstract.step, hp, pos, size, terminalState]

theorem end_resume (c : Context) (a : Abstract.State) (lit : Nat)
    (hp : a.phase = .endCheck lit) (pos : a.pos = c.args.n) :
    Abstract.resume c.input c.args.cap a =
      Abstract.resume c.input c.args.cap
        (terminalState a (Lz4Spec.ending a.lastMatch lit a.out.size)) := by
  have size : c.input.size = c.args.n := bytes_size _ _ _
  cases he : Lz4Spec.ending a.lastMatch lit a.out.size <;>
    simp [Abstract.resume, Abstract.walk, Abstract.step, hp, pos, size, he, terminalState]

/-- [observed] Only x12 is scratch in the end-check path. All cursor values,
the entire memory, and the segment's ABI frame are enough to restore LoopInv. -/
theorem end_terminal_inv (c : Context) (a : Abstract.State) (s t : State)
    (lit : Nat) (ok : Bool) (why : Refusal) (k : Nat)
    (h : LoopInv c .endCheck a s) (hp : a.phase = .endCheck lit)
    (he : Lz4Spec.ending a.lastMatch lit a.out.size = ok)
    (seg : Segment c s t k) (hm : t.mem = s.mem)
    (hx : ∀ r : Fin 31, r ≠ 12 → t.x r = s.x r)
    (loc : AtCut c (terminalCut why ok) t) :
    LoopInv c (terminalCut why ok) (terminalState a ok) t where
  limits := h.limits
  position := h.position
  capacity := h.capacity
  lastBound := h.lastBound
  location := loc
  phase := by cases ok <;> simp [terminalCut, terminalState, PhaseAt]
  guards := by cases ok <;> trivial
  scalars := by
    cases ok with
    | false => trivial
    | true =>
      simpa only [terminalCut, terminalState, Bool.true_eq, ↓reduceIte, Cursors, hp,
        hx 0 (by decide), hx 1 (by decide), hx 2 (by decide), hx 3 (by decide),
        hx 4 (by decide), hx 5 (by decide), hx 16 (by decide), hx 17 (by decide)] using h.scalars
  phaseRegs := by cases ok <;> simp [terminalState, PhaseRegs]
  source := by simpa only [hm] using h.source
  historyBytes := by simpa only [terminalState, hm] using h.historyBytes
  image := by simpa only [hm] using h.image
  frame := frame_trans h.frame seg.frame
  abi := abi_trans h.abi seg.abi
  answer := by
    rw [← h.answer, ← he]
    exact (end_resume c a lit hp h.guards).symm

theorem end_terminal_result (c : Context) (a : Abstract.State) (s t : State)
    (lit : Nat) (ok : Bool) (why : Refusal) (k : Nat)
    (h : LoopInv c .endCheck a s) (hp : a.phase = .endCheck lit)
    (he : Lz4Spec.ending a.lastMatch lit a.out.size = ok)
    (hk : 0 < k ∧ k ≤ 32) (seg : Segment c s t k) (hm : t.mem = s.mem)
    (hx : ∀ r : Fin 31, r ≠ 12 → t.x r = s.x r)
    (loc : AtCut c (terminalCut why ok) t) : PathResult c .endCheck a s := by
  have hi := end_terminal_inv c a s t lit ok why k h hp he seg hm hx loc
  refine Or.inl ⟨terminalCut why ok, terminalState a ok, t, k, hk.1, seg, hi, ?_, ?_, ?_⟩
  · exact .cons a _ _ (by simpa only [he] using end_step c a lit hp h.guards) (.refl _)
  · cases ok <;> simp only [credit, terminalCut, terminalState, cutWeight, Bool.false_eq_true,
      ↓reduceIte] <;> omega
  · cases ok <;> simp only [credit, terminalCut, terminalState, cutWeight, Bool.false_eq_true,
      ↓reduceIte] <;> omega

end Lz4W.Paths.R
