import S6.LexSpans.RootPrefix

/-!+[inferred] Read-only root calls may allocate private cells while preserving
all caller State cells, the source heap, and the complete token/refusal prefixes.
-- @ref LLP 0002.003.001#8-the-s6-pilot — allocated root helper footprint.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000

theorem root_alloc_effect (live : LiveFrame lexSpansFn c) (frame : t.frame = c.frame)
    (callers : t.callers = c.callers) (effect : AllocReadEffect RootSplit.Structural.keep c.frame c.state t.state) :
    Effect lexSpansFn c t (fun _ => False) := by
  refine ⟨frame,callers,effect.grows,effect.fresh (fun b hb => (live.bounds b hb).1) live.fresh,
    (fun _ _ => ⟨congrFun effect.memory _,congrFun effect.initialized _⟩),?_,effect.outside,?_,?_⟩
  · intro addr initialized
    simpa only [effect.initialized] using initialized
  · intro name member _
    rw [frame]
    apply effect.params name
    simp [lexSpansFn,LaserFragment.fn_935,paramNames] at member
    rcases member with rfl | rfl <;> simp [RootSplit.Structural.keep]
  · obtain ⟨delta,trace,noWrites⟩ := effect.reads
    refine ⟨delta,trace,?_⟩
    intro e he hw j hj
    have zero := noWrites e he hw
    omega

theorem RootView.scalar_state_effect (view : RootView a c source state count)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (effect : Effect lexSpansFn c t (fun _ => False))
    (keeps : RootSplit.Structural.Keeps RootSplit.Snapshot.stateKeep c t) : RootView a t source state count := by
  have current := RootSplit.Snapshot.current_after_scalar view.ir effect immutable keeps
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    rw [keeps _ (by simp [RootSplit.Snapshot.stateKeep])]
    exact view.irConsumed _ (by simp)
  exact view.pure_ir current consumed
    (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).1)
    (funext fun addr => (effect.2.2.2.2.1 addr (by simp)).2)

theorem RootView.scalar_effect (view : RootView a c source state count)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (effect : Effect lexSpansFn c t (fun _ => False))
    (keeps : RootSplit.Structural.Keeps RootSplit.Structural.keep c t) : RootView a t source state count :=
  view.scalar_state_effect immutable effect (RootSplit.Snapshot.Keeps.state keeps)

theorem RootView.scalar_ir (view : RootView a c source state count)
    (checked : Checked lexerS3 a stmt c .normal [] t)
    (effect : Effect lexSpansFn c t (fun _ => False))
    (keeps : RootSplit.Structural.Keeps RootSplit.Structural.keep c t) : RootView a t source state count :=
  view.scalar_effect checked.immutable effect keeps

end S6.LexSpans
