import S6.ScanLine.NumberPrefix
import Validator.Showcase.LexerCore.ScanDecimal.Stable
import Validator.Showcase.LexerCore.ScanQuotedColor.QuoteArm

/-!
[inferred] Actual pending IR stages retain their complete read-only effects.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic finite IR stage composition.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {a : EntryInput} {c t : Config}

theorem read_path_restrict (path : CoreRules.ReadPath lexerS3 a keep c t)
    (subset : ∀ n ∈ fewer, n ∈ keep) : CoreRules.ReadPath lexerS3 a fewer c t := by
  obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := path
  exact ⟨n,steps,safe,immutable,frame,callers,restrict_read effect subset⟩

theorem read_path_inputs (path : CoreRules.ReadPath lexerS3 a keep c t) (inputs : Inputs c env)
    (kept : ∀ nv ∈ env, nv.1 ∈ keep) : Inputs t env := by
  obtain ⟨_,_,_,_,frame,_,effect⟩ := path
  intro nv member
  rw [frame]
  have same : c.frame.read t.state nv.1 = c.frame.read c.state nv.1 := effect.1.2.2.2.2.2 nv.1 (kept nv member)
  exact same.trans (inputs nv member)

theorem read_path_shared (path : CoreRules.ReadPath lexerS3 a keep c t)
    (keeps : ∀ n ∈ Scan.scanReadonly, n ∈ keep)
    (shared : SharedStateAgree scanLineFn c.frame c.state context) :
    SharedStateAgree scanLineFn c.frame t.state context := by
  obtain ⟨_,_,_,_,_,_,effect⟩ := path
  exact shared_read_effect shared (restrict_read effect keeps)

theorem read_path_live (path : CoreRules.ReadPath lexerS3 a keep c t) (live : LiveFrame scanLineFn c) :
    LiveFrame scanLineFn t := by
  obtain ⟨_,_,_,_,frame,callers,effect⟩ := path
  exact ScanSplit.Quoted.read_live live frame callers effect

theorem read_path_source (path : CoreRules.ReadPath lexerS3 a keep c t) (source : Source a c) : Source a t := by
  obtain ⟨_,_,_,_,frame,_,effect⟩ := path
  exact Scan.source_of_read source frame effect

theorem finite_read_stage (live : LiveFrame scanLineFn c) (source : Source a c)
    (pending : c.todo = .stmt stmt::tail) (inputs : Inputs c env)
    (run : Hoare.Symbolic.execControl (Hoare.Symbolic.controlReadAtom scanLineFn.locals keep (Scan.sourceLengths a)
        (Hoare.Symbolic.byteFetch "b" a.source (a.n+64) c.state.mem)) scanLineFn.locals keep
        (Scan.sourceLengths a) env stmt = .ok (env',.normal)) :
    ∃ t, CoreRules.ReadPath lexerS3 a keep c t ∧ LiveFrame scanLineFn t ∧ Source a t ∧
      t.todo = tail ∧ Hoare.Symbolic.Agrees t.frame t.state env' := by
  let base := {c with todo := tail}
  obtain ⟨t,checked,frame,effect,agree⟩ := ScanDecimal.finite_checked a base stmt env env' keep
    (Split.live_todo live _) source inputs run
  have callers : t.callers = c.callers := by cases checked.segment <;> assumption
  have path : CoreRules.ReadPath lexerS3 a keep c t := by
    have path := CoreRules.Checked.readPath checked frame effect
    change CoreRules.ReadPath lexerS3 a keep {c with todo := .stmt stmt::tail} t at path
    rwa [Split.restore_todo pending] at path
  refine ⟨t,path,ScanSplit.Quoted.read_live live frame callers effect,Scan.source_of_read source frame effect,?_,agree⟩
  cases checked.segment <;> assumption

end S6.ScanLine
