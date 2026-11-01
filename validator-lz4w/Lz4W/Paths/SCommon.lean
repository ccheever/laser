import Lz4W.Paths.SData

/-! [observed] Shared invariant restoration and credit for shortcut departures.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — restore the frozen shared invariant.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

@[simp] theorem input_size (c : Context) : c.input.size = c.args.n := by
  simp [Context.input]

theorem restore (c : Context) (cut next : Cut) (a b : Abstract.State) (s t : State) (k : Nat)
    (h : LoopInv c cut a s) (seg : Segment c s t k)
    (pos : b.pos ≤ c.args.n) (cap : b.out.size ≤ c.args.cap)
    (last : ∀ start, b.lastMatch = some start → 0 < start ∧ start ≤ b.out.size)
    (loc : AtCut c next t) (phase : PhaseAt next b.phase)
    (guard : CutFacts c next b t) (regs : Cursors c next b t)
    (live : PhaseRegs c b t) (history : bytes t.mem c.args.dst b.out.size = b.out)
    (answer : Abstract.resume c.input c.args.cap b = Abstract.resume c.input c.args.cap a) :
    LoopInv c next b t where
  limits := h.limits
  position := pos
  capacity := cap
  lastBound := last
  location := loc
  phase := phase
  guards := guard
  scalars := regs
  phaseRegs := live
  source := (source_of_frame c.contract.srcNoWrap c.contract.dataDisjoint seg.frame).trans h.source
  historyBytes := history
  image := placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint h.image seg.frame
  frame := frame_trans h.frame seg.frame
  abi := abi_trans h.abi seg.abi
  answer := answer.trans h.answer

theorem shortcut_credit (c : Context) (a b : Abstract.State) (next : Cut) (k : Nat)
    (ha : a.pos ≤ c.args.n) (hb : b.pos ≤ c.args.n)
    (hc : b.out.size ≤ c.args.cap) (hp : a.pos+2 ≤ b.pos)
    (ho : a.out.size ≤ b.out.size) (hk : k ≤ 26) :
    credit c next b < credit c .shortcut a ∧ k+credit c next b ≤ credit c .shortcut a := by
  cases next <;> simp only [credit, cutWeight] <;> omega

/-- [observed] Invalid offsets refuse even when match-length parsing is long,
truncated, or over capacity; no extension-path word theorem is assumed. -/
theorem invalid_match (src : ByteArray) (cap : Nat) (a : Abstract.State) (off nibble : Nat)
    (hp : a.phase = .matchLength off nibble) (hi : a.pos ≤ src.size)
    (invalid : off = 0 ∨ a.out.size < off) :
    ∃ b, Abstract.Steps src cap a b ∧ b.phase = .refuse ∧
      b.pos ≤ src.size ∧ a.pos ≤ b.pos ∧ b.out = a.out ∧ b.lastMatch = a.lastMatch ∧
      Abstract.resume src cap b = Abstract.resume src cap a := by
  have r0 := resume_phase_step src cap a (by simp [hp, phaseRank])
  cases hl : Lz4Spec.readLength src cap nibble 4 a.pos with
  | none =>
    let b : Abstract.State := {a with phase := .refuse}
    have he : Abstract.step src cap a = b := by simp [Abstract.step, hp, hl, b]
    refine ⟨b, ?_, rfl, hi, Nat.le_refl _, rfl, rfl, ?_⟩
    · exact .cons a b b he (.refl b)
    · simpa only [he] using r0
  | some pair =>
    obtain ⟨len,p⟩ := pair
    have bounds := Lz4Spec.readLength_bounds src cap nibble 4 a.pos len p hl
    let u : Abstract.State := {a with pos := p, phase := .matchCopy off len}
    let b : Abstract.State := {u with phase := .refuse}
    have he : Abstract.step src cap a = u := by simp [Abstract.step, hp, hl, u]
    have hf : Abstract.step src cap u = b := by
      have hinvalid : off = 0 ∨ off > u.out.size ∨ u.out.size+len > cap := by
        rcases invalid with hz | hb
        · exact Or.inl hz
        · exact Or.inr (Or.inl hb)
      simp [Abstract.step, u, b, hinvalid]
    have r1 := resume_phase_step src cap u (by simp [u, phaseRank])
    refine ⟨b, .cons a u b he (.cons u b b hf (.refl b)), rfl, ?_, bounds.2.2.1,
      rfl, rfl, ?_⟩
    · dsimp [b, u]; omega
    · rw [hf] at r1
      rw [he] at r0
      exact r1.trans r0

theorem route_shortcut_iff (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .shortcut ↔ cut = .shortcut := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp, h16, h32, ho, hin]

end Lz4W.Paths.S
