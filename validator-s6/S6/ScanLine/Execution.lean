import S6.ScanLine.AllocIR

/-!
[inferred] Footprint-free finite safe paths compose structured arms whose
specific scalarized State fields change. Checked boundaries still retain exact
caller stacks, pending returns, access safety and immutable source bytes.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic whole-arm execution composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false

def SafePath (a : EntryInput) (c t : Config) : Prop := ∃ n,
  Steps lexerS3 n c t ∧ AccessSafe lexerS3 a n c ∧ ImmutablePreserved lexerS3 a c.state.mem t.state.mem

namespace SafePath

theorem todoStep (next : step lexerS3 c = .next {c with todo}) : SafePath a c {c with todo} :=
  ⟨1,.single next,(by simp only [AccessSafe,next]; exact ⟨Or.inl rfl,trivial⟩),immutable_refl _ _ _⟩

theorem of_alloc (path : AllocReadPath lexerS3 a keep c t) : SafePath a c t := by
  obtain ⟨n,steps,safe,immutable,_⟩ := path
  exact ⟨n,steps,safe,immutable⟩

theorem of_checked (checked : Checked lexerS3 a stmt c exit_ values t) :
    SafePath a {c with todo := .stmt stmt::c.todo} t :=
  ⟨checked.count,checked.segment.path,checked.safe,checked.immutable⟩

theorem trans (first : SafePath a c middle) (last : SafePath a middle t) : SafePath a c t := by
  obtain ⟨n,steps,safe,immutable⟩ := first
  obtain ⟨m,steps',safe',immutable'⟩ := last
  exact ⟨n+m,steps.trans steps',access_safe_append steps safe safe',immutable_trans immutable immutable'⟩

theorem normal (path : SafePath a {c with todo := .stmt stmt::c.todo} t)
    (todo : t.todo = c.todo) (callers : t.callers = c.callers) : Checked lexerS3 a stmt c .normal [] t := by
  obtain ⟨n,steps,safe,immutable⟩ := path
  exact ⟨n,.normal steps todo callers,safe,immutable⟩

theorem returned (path : SafePath a {c with todo := .stmt stmt::c.todo} t)
    (pending : t.todo = .stmt (.ret exprs)::tail) (values : evalList t.frame t.state exprs = .ok result)
    (callers : t.callers = c.callers) : Checked lexerS3 a stmt c .returned result t := by
  obtain ⟨n,steps,safe,immutable⟩ := path
  exact ⟨n,.returned steps pending callers values,safe,immutable⟩

end SafePath
end S6.ScanLine
