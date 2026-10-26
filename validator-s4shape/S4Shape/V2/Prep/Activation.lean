import S4Shape.V2.Prep.ScopeInvariant

-- @ref LLP 0002.003#118-s4-the-route — freshness prevents a reachable current activation from also appearing among its suspended callers.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 2000000

noncomputable def activationCount (frame : Frame) (c : Config) : Nat := by
  classical
  exact (if c.frame = frame then 1 else 0) + c.callers.countP (fun saved => decide (saved.frame = frame))

theorem activationCount_next (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (next : step p c = .next d) : activationCount frame d ≤ activationCount frame c := by
  classical
  by_cases transfer : FrameTransfer c
  · cases Frames.sourceTransfer p c d transfer next with
    | call dst name args site rest todo prepared =>
      obtain ⟨_,_,_,fn,_,_,_,_,_,callers⟩ := Frames.prepareCall_preserves p _ d dst name args prepared
      have absent := old.not_prepared (c := {c with todo := rest}) bound prepared
      simp only [activationCount,callers,List.countP_cons,absent,ite_false,decide_eq_true_eq]
      omega
    | returned es values rest todo evaluated returned | implicit todo void returned =>
      all_goals obtain ⟨saved,older,scope,_,_,_,frameEq,todoEq,callersEq⟩ := Frames.returnValues_next _ d _ returned
      all_goals change c.callers = saved :: older at scope
      all_goals simp only [activationCount,frameEq,callersEq,scope,List.countP_cons,decide_eq_true_eq]
      all_goals omega
  · obtain ⟨frameEq,callersEq,_⟩ := Statements.preserves_frame transfer next
    simp only [activationCount,frameEq,callersEq,Nat.le_refl]

theorem activationCount_steps (old : OldActivation p frame limit) (bound : limit ≤ c.state.nextCell)
    (path : Steps p n c d) : activationCount frame d ≤ activationCount frame c := by
  induction path with
  | refl => exact Nat.le_refl _
  | cons first rest ih =>
    exact Nat.le_trans (ih (Nat.le_trans bound (step_nextCell_mono first)))
        (activationCount_next old bound first)

theorem current_callers_exclude {entry : Config} (old : OldActivation p entry.frame entry.state.nextCell)
    (exclude : ∀ saved ∈ entry.callers, saved.frame ≠ entry.frame)
    (path : Steps p n {entry with todo := todo} c) (same : c.frame = entry.frame) :
    ∀ saved ∈ c.callers, saved.frame ≠ entry.frame := by
  classical
  have initial : activationCount entry.frame {entry with todo := todo} = 1 := by
    have count : entry.callers.countP (fun saved => decide (saved.frame = entry.frame)) = 0 := by
      simpa only [List.countP_eq_zero,decide_eq_true_eq] using exclude
    simp only [activationCount,ite_true,count,Nat.add_zero]
  have upper := activationCount_steps (c := {entry with todo := todo}) old (Nat.le_refl _) path
  rw [initial] at upper
  simp only [activationCount,same,ite_true] at upper
  have zero : c.callers.countP (fun saved => decide (saved.frame = entry.frame)) = 0 := by omega
  simpa only [List.countP_eq_zero,decide_eq_true_eq] using zero

theorem return_next_frameAbsent
    (pending : c.todo = .stmt (.ret es) :: rest) (same : c.frame = frame)
    (exclude : ∀ saved ∈ c.callers, saved.frame ≠ frame)
    (next : step p c = .next d) : FrameAbsent frame d := by
  have transfer : FrameTransfer c := by simp only [FrameTransfer,pending]
  cases Frames.sourceTransfer p c d transfer next with
  | call dst name args site tail todo prepared => cases (List.cons.inj (pending.symm.trans todo)).1
  | implicit todo void returned => simp only [pending,List.cons_ne_nil] at todo
  | returned es' values tail todo evaluated returned =>
    obtain ⟨saved,older,scope,_,_,_,frameEq,_,callersEq⟩ := Frames.returnValues_next _ d values returned
    change c.callers = saved :: older at scope
    refine ⟨?_,?_⟩
    · rw [frameEq]
      exact exclude saved (by rw [scope]; simp)
    · intro caller member
      apply exclude caller
      rw [scope]
      rw [callersEq] at member
      exact List.mem_cons_of_mem _ member

end S4Shape.Callee
