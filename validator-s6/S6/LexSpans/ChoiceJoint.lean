import S6.LexSpans.ManualJoint
import S6.LexSpans.FallbackJoint
import Validator.Showcase.LexerCore.RootSnapshot.Choice

/-!
[inferred] Declaration newline selection uses the actual nref/ntok predicate;
both arms return the real Scope together with the same root resource boundary.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired declaration newline choice.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic S6.Surface S6.Pilot S6.ScanLine
open RootSplit RootSplit.Snapshot RootSplit.Structural
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def choiceCondition : Surface.Expr := .binary .andThen
  (.binary .eq (.field "s" "nref") (.num .size 0)) (.binary .gt (.field "s" "ntok") (.num .size 0))

theorem choice_condition_source (view : RootView a c source s count) :
    ExprPath fullLayouts fullProgram choiceCondition source (.bool (choiceFlag s.nref s.ntok)) source := by
  have rb : s.nref < 2^64 := by have := view.ir.2.2.2.1.2.1; omega
  have cb : s.ntok < 2^64 := by have cap : a.tokenCapacity < 9007199254740992 := view.ir.1.1.1.2.2.1; have := view.ir.2.2.2.1.1; omega
  have refs := nat_eq (layouts := fullLayouts) (p := fullProgram)
    (ExprPath.field (state_read (field := "nref") view.fields (by rfl)))
    (ExprPath.num (k := .size) (n := 0) (by decide)) rb (by decide)
  have tokens := ExprPath.nat_binary (layouts := fullLayouts) (p := fullProgram) (op := .gt)
    (ExprPath.field (state_read (field := "ntok") view.fields (by rfl)))
    (ExprPath.num (k := .size) (n := 0) (by decide)) rfl rfl cb (by decide) rfl
  simpa only [choiceCondition,choiceFlag,Bool.decide_and,Bool.beq_eq_decide_eq,Val.nat,IntTy.width,
    Width.bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt cb,Nat.zero_mod] using ExprPath.andThen refs tokens

theorem choice_joint (a : EntryInput) (helpers : Joint.HelpersReady)
    (c : Config) (s : LexState) (count paid : Nat)
    (view : RootView a c source s count) (stack : IndentStack a c a.scratch count paid)
    (credit : Credit a s.ntok 1) :
    ∃ t final, Checked lexerS3 a newlineChoice c .normal [] t ∧
      Effect LaserFragment.fn_935 c t (rootWrites a) ∧ RootView a t final (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep c t ∧
      ScanLine.Prefix fullLayouts fullProgram [.branch choiceCondition manualSource fallbackSource] source .normal final ∧ RootRest source final := by
  have current := view.ir
  have refsBound : s.nref < 2^64 := by have := current.2.2.2.1.2.1; omega
  have countBound : s.ntok < 2^64 := by
    have cap : a.tokenCapacity < 9007199254740992 := current.1.1.1.2.2.1
    have := current.2.2.2.1.1
    omega
  have start : Inputs c (choiceEnv s.nref s.ntok) := by
    intro nv hm
    simp only [choiceEnv,List.mem_cons,List.not_mem_nil,or_false] at hm
    rcases hm with rfl | rfl
    all_goals exact current.2.2.2.2.1 _ (by simp [LexState.values])
  let d := {c with todo := .branch choiceCond manualNewline fallbackNewline :: c.todo}
  obtain ⟨m,hp,mlive,meffect,agree,mkeep⟩ := pure_checked a choicePrep d keep
    (Split.live_todo current.2.1 _) keep_params start (choice_exec s.nref s.ntok refsBound countBound)
  have test : evalBool m.frame m.state choiceCond = .ok (choiceFlag s.nref s.ntok) := by
    have read := agree _ _ (choice_reads s.nref s.ntok)
    change (m.frame.read m.state "$shortCircuitResult128" >>= Value.asBool) = _
    rw [read]
    rfl
  have sourceTest := choice_condition_source view
  have viewM := (view.with_todo (todo := d.todo)).scalar_ir hp meffect mkeep
  let next := {m with todo := c.todo}
  have cm := current_after_scalar current meffect hp.immutable (Keeps.state mkeep)
  have sm := stack_after_pure meffect stack
  have branch : ∃ t final, Checked lexerS3 a (if choiceFlag s.nref s.ntok then manualNewline else fallbackNewline) next .normal [] t ∧
      Effect LaserFragment.fn_935 next t (rootWrites a) ∧ RootView a t final (emitted s) count ∧
      IndentStack a t a.scratch count paid ∧ Keeps manualKeep next t ∧
      ScanLine.Prefix fullLayouts fullProgram [.branch choiceCondition manualSource fallbackSource] source .normal final ∧ RootRest source final := by
    cases flag : choiceFlag s.nref s.ntok with
    | true =>
      have selected : s.nref=0 ∧ 0<s.ntok := of_decide_eq_true flag
      obtain ⟨t,final,h,e,ct,st,k,sourcePath,roots⟩ := manual_joint (viewM.with_todo (todo := next.todo)) sm selected.2 credit
      exact ⟨t,final,by simpa only [flag,↓reduceIte] using h,
        e.weaken (fun _ h => token_writes_root credit.1 h),
        by simpa only [emitted,selected.1,↓reduceIte] using ct,st,k,ScanLine.Prefix.branch sourceTest (by simpa only [flag,ite_true,List.append_nil] using sourcePath),roots⟩
    | false =>
      obtain ⟨t,final,h,e,ct,st,k,sourcePath,roots⟩ := fallback_joint a helpers next s count paid (viewM.with_todo (todo := next.todo)) sm credit
      refine ⟨t,final,by simpa only [flag,Bool.false_eq_true,↓reduceIte] using h,e,ct,st,?_,
        ScanLine.Prefix.branch sourceTest (by simpa only [flag,Bool.false_eq_true,ite_false,List.append_nil] using sourcePath),roots⟩
      intro name member
      have parts := List.mem_filter.mp member
      exact k name parts.1 (by simpa using parts.2)
  obtain ⟨t,final,hb,eb,ct,st,kb,sourcePath,roots⟩ := branch
  refine ⟨t,final,?_,(meffect.weaken (fun _ h => False.elim h)).trans eb,ct,st,?_,sourcePath,roots⟩
  · rw [newline_choice_shape]
    exact checked_ite choiceCond hp test hb
  · intro name member
    exact (kb name member).trans (mkeep name (List.mem_filter.mp member).1)


#print axioms choice_joint
end S6.LexSpans
