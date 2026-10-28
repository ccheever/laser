import S6.LexSpans.EofBodyJoint
import S6.LexSpans.RangeJoint
import Validator.Showcase.LexerCore.RootIndentScan.ScalarPath

/-!
[inferred] The final 1..count range spends exactly count-1 existing dedent
credits. Its invariant retains the real State order and complete source heap.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired EOF range invariant and body.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def eofRange : RootRangeCode where
  cursor := "$rangeCursor326"
  start := "$rangeStart324"
  finish := "$rangeEnd325"
  index := "j@8779"
  ann := Eof.loopAnn
  body := Eof.loopBody
  invariantSite := match Eof.loopAnn.invariants with | first::_ => first.site | [] => ⟨"",0,0,[]⟩
  invariants := rfl
  rank := rfl
  iteration := rfl
  checks := rfl
  extra := rfl
  indexDecl := rfl
  cursorDecl := rfl

def eofProtected : List Name := RootSplit.Structural.keep ++ ["$rangeCursor326","$rangeStart324","$rangeEnd325"]
def eofAt (state : LexState) (i : Nat) : LexState := Eof.emitted state (i-1)

theorem eofAt_one (state : LexState) : eofAt state 1=state := by cases state; simp [eofAt,Eof.emitted]
theorem eofAt_succ (state : LexState) (positive : 1≤i) : Eof.emitted (eofAt state i) 1=eofAt state (i+1) := by
  have arithmetic : state.ntok+(i-1)+1=state.ntok+i := by omega
  simp only [eofAt,Eof.emitted,Nat.add_sub_cancel,arithmetic]

structure EofPair (a : EntryInput) (state : LexState) (count : Nat) (c : Config) (scope : Scope) (i : Nat) : Prop where
  ready : Eof.Ready a c (eofAt state i) count a.n (count-i+1)
  view : RootView a c scope (eofAt state i) count
  inputs : Inputs c (Eof.loopEnv a (eofAt state i) count a.n i)
  positive : 1≤i

theorem eof_pair_local (pair : EofPair a state count c scope i) (path : Path a c t)
    (effect : Hoare.CoreRules.LocalEffect c.frame eofProtected c.state t.state) : EofPair a state count t scope i := by
  have reads : Inputs t (Eof.inputs a (eofAt state i) count a.n) :=
    IndentScan.local_inputs effect path.effect.1 pair.ready.reads (by simp [Eof.inputs,eofProtected,RootSplit.Structural.keep,LexState.values])
  exact ⟨pair.ready.local path.effect.1 path.effect.2.1 effect rfl rfl pair.ready.bounded pair.ready.credit reads,
    pair.view.read path.effect.1 path.effect.2.1 (RootPhysical.restrict_read_effect (ReadEffect.localUpdate effect)
      (by simp [RootPhysical.keep,eofProtected,RootSplit.Structural.keep,LexState.names])),
    IndentScan.local_inputs effect path.effect.1 pair.inputs
      (by simp [Eof.loopEnv,Eof.inputs,eofProtected,RootSplit.Structural.keep,LexState.values]),pair.positive⟩

theorem eof_pair_body {rank : Nat} (helpers : Joint.HelpersReady) (pair : EofPair a state count c scope i)
    (enabled : state.nref=0) (inside : i<count)
    (todo : c.todo=.stmt eofRange.body::.loopNext eofRange.prep eofRange.cond eofRange.ann eofRange.body [rank]::rest) :
    ∃ t final, Path a c t ∧ t.todo=.loopNext eofRange.prep eofRange.cond eofRange.ann eofRange.body [rank]::rest ∧
      EofPair a state count t final (i+1) ∧
      BodyPath fullLayouts fullProgram [eofEmitSource 8] (put scope "j" (Val.nat .size i)) .normal final := by
  let base := {c with todo := .loopNext eofRange.prep eofRange.cond eofRange.ann eofRange.body [rank]::rest}
  obtain ⟨t,final,checked,ready,effect,inputs,view,sourceBody⟩ := eof_body_source_joint helpers
    (pair.ready.todo base.todo) (pair.view.with_todo (todo := base.todo)) pair.inputs enabled pair.positive inside
  have path : Path a c t := by
    have same : {c with todo := .stmt Eof.loopBody::base.todo}=c := Split.restore_todo todo
    simpa only [same] using Eof.checked_path checked effect
  have pending : t.todo=base.todo := by cases checked.segment <;> assumption
  have stateEq := eofAt_succ state pair.positive
  have availableEq : count-i=count-(i+1)+1 := by omega
  have afterPair : EofPair a state count t final (i+1) := by
    refine ⟨?_,?_,?_,by omega⟩
    · simpa only [stateEq,availableEq] using ready
    · simpa only [stateEq] using view
    · simpa only [stateEq] using inputs
  exact ⟨t,final,path,pending,afterPair,sourceBody⟩

#print axioms eof_pair_body
end S6.LexSpans
