import Lz4W.Split.Statements

/-! [observed] Conditional composition of local paths using one decreasing
budget and one simulation relation. No word path is silently assumed proved.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — compose the priced word-proof slices.
-/
namespace Lz4W.Split
open Validator

theorem run_add (m n : Nat) (s : Arm64.State) :
    Arm64.run (m + n) s = (Arm64.run m s).bind (Arm64.run n) := by
  induction m generalizing s with
  | zero => simp [Arm64.run]
  | succ m ih =>
    simp only [Nat.succ_add, Arm64.run]
    cases Arm64.step s <;> simp only [bind, Option.bind]
    exact ih _

theorem safe_append (c : Context) (s t : Arm64.State) (m n : Nat)
    (hr : Arm64.run m s = some t)
    (ha : SafeRun c.args c.base c.ret s m) (hb : SafeRun c.args c.base c.ret t n) :
    SafeRun c.args c.base c.ret s (m + n) := by
  intro j hj u hu
  by_cases before : j < m
  · exact ha j before u hu
  · have hjn : j - m < n := by omega
    have eq : j = m + (j - m) := by omega
    rw [eq, run_add, hr] at hu
    exact hb (j - m) hjn u hu

theorem returns_prepend (ret : Addr) (s t u : Arm64.State) (m n : Nat)
    (hr : Arm64.run m s = some t) (he : Returns ret t u n) :
    Returns ret s u (m + n) := by
  obtain ⟨hn, hpc, v, hv, hd, hlr, hexec⟩ := he
  refine ⟨by omega, hpc, v, ?_, hd, hlr, hexec⟩
  have eq : m + n - 1 = m + (n - 1) := by omega
  rw [eq, run_add, hr]
  exact hv

theorem exit_prepend (c : Context) (s t u : Arm64.State) (m n : Nat)
    (hseg : Segment c s t m) (he : Exit c t u n) : Exit c s u (m + n) where
  run := by rw [run_add, hseg.run]; exact he.run
  returns := returns_prepend c.ret s t u m n hseg.run he.returns
  observation := he.observation
  safe := safe_append c s t m n hseg.run hseg.safe he.safe

theorem dispatch (h : Slices) (c : Context) (cut : Cut) (a : Abstract.State)
    (s : Arm64.State) (hi : LoopInv c cut a s) : PathResult c cut a s := by
  cases hr : route c cut a s with
  | token => exact h.token c cut a s hi hr
  | shortcut => exact h.shortcut c cut a s hi hr
  | literalExtension => exact h.literalExtension c cut a s hi hr
  | literalWild => exact h.literalWild c cut a s hi hr
  | literalTail => exact h.literalTail c cut a s hi hr
  | offset => exact h.offset c cut a s hi hr
  | matchExtension => exact h.matchExtension c cut a s hi hr
  | matchWide => exact h.matchWide c cut a s hi hr
  | matchSmall => exact h.matchSmall c cut a s hi hr
  | matchTail => exact h.matchTail c cut a s hi hr
  | endCheck => exact h.ending c cut a s hi hr
  | success => exact h.finalReturn c cut a s hi hr
  | refused why => exact h.refusal why c cut a s hi hr

/-- [observed] Every path reuses the inherited LoopInv; strong induction is on
the single common credit, not on a private history for each copy strategy. -/
theorem finish (h : Slices) (c : Context) (cut : Cut) (a : Abstract.State)
    (s : Arm64.State) (hi : LoopInv c cut a s) :
    ∃ t k, k ≤ credit c cut a ∧ Exit c s t k := by
  rcases dispatch h c cut a s hi with advance | done
  · obtain ⟨next, b, t, k, _hk, hs, hinv, _abstractSteps, less, budget⟩ := advance
    obtain ⟨u, n, hn, he⟩ := finish h c next b t hinv
    exact ⟨u, k + n, by omega, exit_prepend c s t u k n hs he⟩
  · exact done
termination_by credit c cut a

theorem steps_trans (src : ByteArray) (cap : Nat) (a b d : Abstract.State)
    (hab : Abstract.Steps src cap a b) (hbd : Abstract.Steps src cap b d) :
    Abstract.Steps src cap a d := by
  induction hab with
  | refl => exact hbd
  | cons s t u hs _ ih => exact .cons s t d hs (ih hbd)

theorem segment_refl (c : Context) (s : Arm64.State) : Segment c s s 0 where
  run := rfl
  safe := by intro j hj; omega
  frame := by intro p _; rfl
  abi := ⟨rfl, by intros; rfl, by intros; rfl⟩

theorem segment_trans (c : Context) (s t u : Arm64.State) (m n : Nat)
    (a : Segment c s t m) (b : Segment c t u n) : Segment c s u (m + n) where
  run := by rw [run_add, a.run]; exact b.run
  safe := safe_append c s t m n a.run a.safe b.safe
  frame := by intro p hp; exact (b.frame p hp).trans (a.frame p hp)
  abi := ⟨b.abi.1.trans a.abi.1,
    fun r hr => (b.abi.2.1 r hr).trans (a.abi.2.1 r hr),
    fun r hr hl => (b.abi.2.2 r hr hl).trans (a.abi.2.2 r hr hl)⟩

/-- [observed] The shared suffix composer stops at the next head. No slice
needs a second proof of the token/extension/copy prefix that reached its cut. -/
theorem seek_head (h : Slices) (c : Context) (cut : Cut) (a : Abstract.State)
    (s : Arm64.State) (hi : LoopInv c cut a s) :
    (∃ b t k, Segment c s t k ∧ HeadInv c b t ∧
      Abstract.Steps c.input c.args.cap a b ∧
      k + credit c .token b ≤ credit c cut a) ∨
    (∃ t k, k ≤ credit c cut a ∧ Exit c s t k) := by
  by_cases head : cut = .token
  · subst cut
    exact Or.inl ⟨a, s, 0, segment_refl c s, hi, .refl a, by omega⟩
  · rcases dispatch h c cut a s hi with advance | done
    · obtain ⟨next, b, t, k, _hk, hs, hinv, hab, less, budget⟩ := advance
      rcases seek_head h c next b t hinv with found | done
      · obtain ⟨d, u, n, ht, hd, hbd, hn⟩ := found
        exact Or.inl ⟨d, u, k + n, segment_trans c s t u k n hs ht, hd,
          steps_trans c.input c.args.cap a b d hab hbd, by omega⟩
      · obtain ⟨u, n, hn, he⟩ := done
        exact Or.inr ⟨u, k + n, by omega, exit_prepend c s t u k n hs he⟩
    · exact Or.inr done
termination_by credit c cut a

/-- [observed] Every full parse-loop iteration consumes and re-establishes
HeadInv, or proves the exit theorem, through the local path hypotheses. -/
theorem head_to_head (h : Slices) (c : Context) (a : Abstract.State)
    (s : Arm64.State) (hi : HeadInv c a s) : HeadResult c a s := by
  rcases dispatch h c .token a s hi with advance | done
  · obtain ⟨next, b, t, k, hk, hs, hinv, hab, less, budget⟩ := advance
    rcases seek_head h c next b t hinv with found | done
    · obtain ⟨d, u, n, ht, hd, hbd, hn⟩ := found
      exact Or.inl ⟨d, u, k + n, by omega, segment_trans c s t u k n hs ht, hd,
        steps_trans c.input c.args.cap a b d hab hbd, by omega⟩
    · obtain ⟨u, n, hn, he⟩ := done
      exact Or.inr ⟨u, k + n, by omega, exit_prepend c s t u k n hs he⟩
  · exact Or.inr done

theorem headline_of_slices (words : Slices) (abstract : AbstractCorrect) : Headline := by
  intro readable writable args base ret s entry
  let c : Context := ⟨readable, writable, args, base, ret, s, entry⟩
  have completed : ∃ t k, k ≤ stepBound c.args ∧ Exit c c.entry t k := by
    rcases words.entry c with initialized | done
    · obtain ⟨cut, a, t, k, hs, hi, budget⟩ := initialized
      obtain ⟨u, n, hn, he⟩ := finish words c cut a t hi
      exact ⟨u, k + n, by omega, exit_prepend c c.entry t u k n hs he⟩
    · exact done
  obtain ⟨t, k, hk, he⟩ := completed
  refine ⟨k, t, hk, he.run, he.returns, ?_, he.safe⟩
  change Observation c.args c.entry t (Lz4Spec.decode c.input c.args.cap)
  rw [← abstract c.input c.args.cap]
  exact he.observation

/-- [observed] The grammar/model slice is discharged. Every word slice remains
an explicit argument, so this is not the unconditional word theorem. -/
theorem headline_given_word_slices (words : Slices) : Headline :=
  headline_of_slices words Abstract.run_eq_decode

#print axioms run_add
#print axioms finish
#print axioms head_to_head
#print axioms headline_of_slices
#print axioms headline_given_word_slices
end Lz4W.Split
