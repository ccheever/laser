import Lz4W.Paths.XLoop
import Lz4W.Paths.XSetup
import Lz4W.Paths.XAbstract

/-! [observed] Shared invariant restoration and complete refusal exits for X.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — compose within the frozen shared invariant.
-/
namespace Lz4W.Paths.X
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000

theorem stable_reg {s t : State} (h : ExtStable s t) (r : Fin 31)
    (hr : r.val ∈ [1,2,3,4,5,6,8,9,16,17]) : t.x r = s.x r := by
  simp only [List.mem_cons, List.not_mem_nil, or_false] at hr
  exact h.2 r (by omega) (by omega) (by omega) (by omega) (by omega)

theorem pc_136_ne_152 (c : Context) : pc c 136 ≠ pc c 152 := by
  intro he
  have hn := ptr_injective c.base (i := 544) (j := 608) (by decide) (by decide) he
  omega

theorem refused_inv (c : Context) (cut : Cut) (why : Refusal) (a b : Abstract.State)
    (s t : State) (k : Nat) (h : LoopInv c cut a s) (hseg : Segment c s t k)
    (hs : ExtStable s t) (ha : RefusedAdvance c.input c.args.cap a b)
    (hpc : t.pc = pc c 234) : LoopInv c (.refused why) b t where
  limits := h.limits
  position := by simpa using ha.position
  capacity := by rw [ha.out]; exact h.capacity
  lastBound := by intro start he; rw [ha.last] at he; rw [ha.out]; exact h.lastBound start he
  location := hpc
  phase := by simp [PhaseAt, ha.phase]
  guards := trivial
  scalars := trivial
  phaseRegs := by simp [PhaseRegs, ha.phase]
  source := by rw [hs.1]; exact h.source
  historyBytes := by rw [ha.out, hs.1]; exact h.historyBytes
  image := by rw [hs.1]; exact h.image
  frame := frame_trans h.frame hseg.frame
  abi := abi_trans h.abi hseg.abi
  answer := ha.answer.trans h.answer

theorem finish_refused (c : Context) (cut : Cut) (why : Refusal) (a b : Abstract.State)
    (s t : State) (k : Nat) (h : LoopInv c cut a s) (hseg : Segment c s t k)
    (hs : ExtStable s t) (ha : RefusedAdvance c.input c.args.cap a b)
    (hpc : t.pc = pc c 234) (hbudget : k+2 ≤ credit c cut a) : PathResult c cut a s := by
  obtain ⟨u, he⟩ := refusal_exit_at c why b t (refused_inv c cut why a b s t k h hseg hs ha hpc)
  exact Or.inr ⟨u, k+2, hbudget, exit_prepend c s t u k 2 hseg he⟩

theorem route_literalExtension (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .literalExtension ↔ cut = .literalLength := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp, h16, h32, ho, hin]

theorem route_matchExtension (c : Context) (cut : Cut) (a : Abstract.State) (s : State) :
    route c cut a s = .matchExtension ↔ cut = .matchLength := by
  cases cut <;> simp [route]
  all_goals cases he : a.phase <;> simp
  all_goals rename_i off len
  all_goals
    by_cases hp : s.pc = pc c 152 <;>
      by_cases h16 : a.out.size + len + 16 ≤ c.args.cap <;>
        by_cases h32 : a.out.size + len + 32 ≤ c.args.cap <;>
          by_cases ho : 16 ≤ off <;>
            by_cases hin : a.pos + len + 32 ≤ c.args.n <;> simp [hp, h16, h32, ho, hin]

end Lz4W.Paths.X
