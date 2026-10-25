import Validator.Showcase.LexerCore.RootSnapshot.SavedResources

/-! [inferred] Scalar setup protects the root state and physical-line coordinates.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — preserve root resources while initializing snapshot locals.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
open Hoare Structural
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

def stateKeep : List Name := ["n@4773","tok_cap@4807"] ++ LexState.names "s@5117" ++
  ["count@5214","pos@5780","end@5725","next@5638","tab@5805","consumed@5293"]

theorem state_keep_params : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ stateKeep := by
  simp [LaserFragment.fn_935,paramNames,stateKeep]

theorem state_keep_subset : ∀ name ∈ stateKeep, name ∈ keep := by
  simp [stateKeep,LexState.names,keep]

theorem Keeps.state (keeps : Keeps keep c t) : Keeps stateKeep c t :=
  fun name member => keeps name (state_keep_subset name member)

theorem current_after_scalar (current : Current a c s count)
    (effect : Effect LaserFragment.fn_935 c t (fun _ => False))
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem)
    (keeps : Keeps stateKeep c t) : Current a t s count := by
  rcases current with ⟨buffers,live,callers,bounded,inputs,tokPrefix,refPrefix⟩
  have mem : t.state.mem = c.state.mem := funext fun x => (effect.2.2.2.2.1 x (by simp)).1
  have init : t.state.initialized = c.state.initialized := funext fun x => (effect.2.2.2.2.1 x (by simp)).2
  refine ⟨root_buffers_after buffers effect.1 effect.2.2.2.2.2.1 immutable,
    Split.live_after live effect,effect.2.1.trans callers,bounded,?_,?_,?_⟩
  · intro nv hn
    rw [keeps nv.1 (by
      simp only [LexState.values,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at hn
      rcases hn with (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) | (rfl | rfl | rfl)
      all_goals simp [stateKeep,LexState.names])]
    exact inputs nv hn
  · simpa only [TokenPrefix,Initialized,mem,init] using tokPrefix
  · simpa only [RefusalPrefix,Initialized,mem,init] using refPrefix

theorem scalar_agree_checked (a : EntryInput) (stmt : Stmt) (c : Config) (readonly : List Name)
    (live : LiveFrame LaserFragment.fn_935 c)
    (subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (agree : Hoare.Symbolic.Agrees c.frame c.state env)
    (run : Hoare.Symbolic.exec LaserFragment.fn_935.locals readonly Hoare.Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ Effect LaserFragment.fn_935 c t (fun _ => False) ∧
      Hoare.Symbolic.Agrees t.frame t.state env' ∧ Keeps readonly c t := by
  obtain ⟨t,checked,frame,localEffect,agrees⟩ := Hoare.Symbolic.exec_sound lexerS3 a stmt c
    live.shape live.distinct agree (Hoare.Symbolic.noLengths_sound c.frame c.state) run
  have localEffect' : CoreRules.LocalEffect c.frame readonly c.state t.state := by
    simpa only [CoreRules.LocalEffect,Hoare.LocalEffect] using localEffect
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := effect_of_local live frame callers (effect_params_of_subset localEffect' subset)
  exact ⟨t,checked,live.local frame callers localEffect',effect,agrees,
    fun n hn => by rw [frame]; exact localEffect.2.2.2.2.2 n hn⟩

theorem snapshot_inputs (agree : Hoare.Symbolic.Agrees c.frame c.state env)
    (self : ∀ nv ∈ xs, Hoare.Symbolic.read env nv.1 = .ok nv.2) : Inputs c xs :=
  fun nv hn => agree nv.1 nv.2 (self nv hn)

#print axioms current_after_scalar
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Snapshot
