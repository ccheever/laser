import Validator.Showcase.LexerCore.RootStructural.AttributeCode
import Validator.Showcase.LexerCore.Rules.LoopSteps

/-! [inferred] Bridges between C1's execution certificates and the root split path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — complete root effects for finite checked segments.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
open Hoare
set_option maxRecDepth 8192
set_option backward.isDefEq.respectTransparency false

variable {a : EntryInput} {c t : Config} {fn : Function}

def Keeps (names : List Name) (c t : Config) : Prop :=
  ∀ name ∈ names, t.frame.read t.state name = c.frame.read c.state name

theorem Keeps.refl (names : List Name) (c : Config) : Keeps names c c := fun _ _ => rfl
theorem Keeps.trans (h : Keeps names c t) (k : Keeps names t u) : Keeps names c u :=
  fun n hn => (k n hn).trans (h n hn)

theorem root_buffers_after (buffers : RootBuffers a c) (frame : t.frame = c.frame)
    (initialized : ∀ addr, c.state.initialized addr = true → t.state.initialized addr = true)
    (immutable : ImmutablePreserved lexerS3 a c.state.mem t.state.mem) : RootBuffers a t :=
  ⟨context_of_immutable buffers.1 frame initialized immutable,frame ▸ buffers.2⟩

theorem effect_params_of_subset (h : CoreRules.LocalEffect c.frame readonly c.state t.state)
    (subset : ∀ name ∈ fn.params.flatMap paramNames, name ∈ readonly) :
    CoreRules.LocalEffect c.frame (fn.params.flatMap paramNames) c.state t.state :=
  ⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,fun n hn => h.2.2.2.2.2 n (subset n hn)⟩

theorem pure_checked (a : EntryInput) (stmt : Stmt) (c : Config) (readonly : List Name)
    (live : LiveFrame LaserFragment.fn_935 c)
    (subset : ∀ name ∈ LaserFragment.fn_935.params.flatMap paramNames, name ∈ readonly)
    (inputs : Inputs c env)
    (run : Symbolic.exec LaserFragment.fn_935.locals readonly Symbolic.noLengths env stmt = .ok (env',none)) :
    ∃ t, Checked lexerS3 a stmt c .normal [] t ∧
      LiveFrame LaserFragment.fn_935 t ∧ Effect LaserFragment.fn_935 c t (fun _ => False) ∧
      Symbolic.Agrees t.frame t.state env' ∧ Keeps readonly c t := by
  have agree : Symbolic.Agrees c.frame c.state env := by
    simpa only [Symbolic.Agrees,Symbolic.read,CoreRules.Symbolic.Agrees,CoreRules.Symbolic.read] using agrees_of_inputs inputs
  obtain ⟨t,checked,frame,localEffect,agrees⟩ := Symbolic.exec_sound lexerS3 a stmt c
    live.shape live.distinct agree (Symbolic.noLengths_sound c.frame c.state) run
  have localEffect' : CoreRules.LocalEffect c.frame readonly c.state t.state := by
    simpa only [CoreRules.LocalEffect,Hoare.LocalEffect] using localEffect
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have effect := effect_of_local live frame callers (effect_params_of_subset localEffect' subset)
  exact ⟨t,checked,live.local frame callers localEffect',effect,agrees,
    fun n hn => by rw [frame]; exact localEffect.2.2.2.2.2 n hn⟩

theorem path_of_checked (h : Checked lexerS3 a stmt c .normal [] t)
    (effect : Effect LaserFragment.fn_935 c t writes) :
    Split.Path a LaserFragment.fn_935 writes [] {c with todo := .stmt stmt :: c.todo} t :=
  ⟨h.count,h.segment.path,h.safe,h.immutable,effect⟩

theorem normal_todo (h : Checked p a stmt c .normal [] t) : t.todo = c.todo := by
  cases h.segment <;> assumption

#print axioms pure_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.Structural
