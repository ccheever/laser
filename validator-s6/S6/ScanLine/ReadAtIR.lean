import S6.ScanLine.ScalarIR
import Validator.Showcase.LexerCore.ScanQuotedColor.ScopedControl
import Validator.Showcase.LexerCore.Helpers
import Validator.Showcase.LexerCore.AtCall
import Validator.Showcase.LexerCore.ScanAtSites

/-!
[inferred] A reusable initialized-read/at-call evaluator handles finite control
prefixes. Its invariant retains the actual frame, caller stack and memory;
every successful fetch and call is discharged by the existing S3 rules.
-- @ref LLP 0002.003.001#8-the-s6-pilot — finite common-front composition without branch histories.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open CoreRules.Symbolic
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 10000000

noncomputable def readAtAtom (a : EntryInput) (snapshot : Mem) (keep : List Name) (env : Env) (stmt : Validator.Showcase.FragmentV1.Stmt) :
    Validator.Showcase.FragmentV1.EvalM (Env × CoreRules.Symbolic.Flow) := by
  classical
  exact match stmt with
  | .load .. => controlReadAtom scanLineFn.locals keep (Scan.sourceLengths a)
      (byteFetch "b" a.source (a.n+64) snapshot) env stmt
  | .call .. => if stmt = Scan.lookaheadStatement .comment then do
      let value ← CoreRules.Symbolic.read env (Scan.lookaheadSite .comment).argument
      match value with
      | .bits .w64 index => pure (((Scan.lookaheadSite .comment).destination,
          u8 (if index.toNat < a.n+64 then byteAt a snapshot index.toNat else 0))::env,.normal)
      | _ => throw "lookahead index type"
    else throw "unexpected lookahead"
  | _ => throw "not a read/at atom"

structure ReadAtInvariant (a : EntryInput) (before : Config) (f : Frame) (state : State) : Prop where
  memory : state.mem = before.state.mem
  initialized : state.initialized = before.state.initialized
  live : LiveFrame scanLineFn ⟨state,f,[],before.callers⟩
  source : Source a ⟨state,f,[],before.callers⟩

theorem read_at_preserve (effect : AllocReadEffect keep f state after_)
    (facts : ReadAtInvariant a before f state) : ReadAtInvariant a before f after_ :=
  ⟨effect.memory.trans facts.memory,effect.initialized.trans facts.initialized,
    facts.live.after rfl rfl effect.grows (effect.fresh (fun b hb => (facts.live.bounds b hb).1) facts.live.fresh),
    source_of_same_bytes facts.source rfl effect.memory effect.initialized⟩

theorem read_at_exec (a : EntryInput) (before : Config) (keep : List Name)
    (live : LiveFrame scanLineFn before) (src : Source a before)
    (notResult : (Scan.lookaheadSite .comment).destination ∉ keep)
    (inputs : Inputs before env)
    (run : execControl (readAtAtom a before.state.mem keep) scanLineFn.locals keep (Scan.sourceLengths a)
      env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt before flow.exit flow.values t ∧ t.frame = before.frame ∧
      AllocReadEffect keep before.frame before.state t.state ∧ CoreRules.Symbolic.Agrees t.frame t.state env' ∧
      CoreRules.Symbolic.ExitStack flow before t := by
  classical
  let Eff := AllocReadEffect keep
  let Inv := ReadAtInvariant a before
  apply CoreRules.Symbolic.quoted_scoped_sound lexerS3 a before.callers (readAtAtom a before.state.mem keep)
    Eff ⟨(fun h => AllocReadEffect.localUpdate (by simpa only [Hoare.LocalEffect,CoreRules.LocalEffect] using h)),fun h k => h.trans k⟩ Inv (fun h hi => read_at_preserve h hi) ?_ stmt before
    live.shape live.distinct (agrees_of_inputs inputs) ⟨rfl,rfl,Split.live_todo live [],src⟩ rfl (Scan.source_lengths src) run
  intro stmt env env' out c shape distinct agrees facts scope lengths executed
  have cLive : LiveFrame scanLineFn c := facts.live.after rfl scope (Nat.le_refl _) facts.live.fresh
  have cSource : Source a c := facts.source
  cases stmt with
  | load dst buffer index field check =>
    have atomRun : execControl (controlReadAtom scanLineFn.locals keep (Scan.sourceLengths a)
        (byteFetch "b" a.source (a.n+64) c.state.mem)) scanLineFn.locals keep (Scan.sourceLengths a) env
        (.load dst buffer index field check) = .ok (env',out) := by
      simpa only [readAtAtom,execControl,facts.memory] using executed
    obtain ⟨t,checked,frame,effect,agree,stack⟩ := execControlRead_sound lexerS3 a _ c shape distinct agrees lengths (Scan.source_fetch cSource) atomRun
    exact ⟨t,checked,frame,AllocReadEffect.of_read effect,agree,stack⟩
  | call dst name args site =>
    simp only [readAtAtom] at executed
    split at executed
    · rename_i same
      have callShape : Validator.Showcase.FragmentV1.Stmt.call dst name args site = Scan.lookaheadStatement .comment := same
      obtain ⟨value,valueRead,result⟩ := CoreRules.Symbolic.bind_ok.mp executed
      cases value with
      | bits width index =>
        cases width <;> try {simp [Pure.pure,Except.pure] at result}
        simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at result
        obtain ⟨rfl,rfl⟩ := result
        obtain ⟨target,binding,type⟩ := CoreRules.binding_of_decl shape (Scan.lookahead_destination_declared .comment)
        have currentRank : 0 < callRank c.frame.function := by rw [cLive.function]; decide
        have ranks : ∀ caller ∈ c.callers, 0 < callRank caller.frame.function := by
          intro caller member
          have rank := cLive.callers caller member
          change 3 < callRank caller.frame.function at rank
          omega
        obtain ⟨t,checked,frame,callers,result,mem,init,next,fresh,cells,trace⟩ :=
          at_call_checked a (helper_summaries a).at c (Scan.lookaheadSite .comment).destination (Scan.lookaheadSite .comment).argument
            (Scan.lookaheadSite .comment).site index binding (by rw [type]) (cLive.bounds target (CoreRules.binding_member binding)).1
            (agrees _ _ valueRead) cSource cLive.fresh currentRank ranks
        have reads : ∀ name, name ≠ (Scan.lookaheadSite .comment).destination → t.frame.read t.state name = c.frame.read c.state name := by
          intro name different
          exact read_preserved_except distinct (fun b hb => (cLive.bounds b hb).1) binding frame cells different
        have effect : AllocReadEffect keep c.frame c.state t.state := by
          refine ⟨by omega,mem,init,?_,?_,fun _ _ => fresh,?_⟩
          · intro cell bound outside
            exact cells cell bound ((outside target (CoreRules.binding_member binding)).symm)
          · intro name member
            simpa only [frame] using reads name (fun same => notResult (same ▸ member))
          · obtain ⟨delta,accesses,writes⟩ := trace
            refine ⟨delta,accesses,?_⟩
            intro e he wrote
            by_cases zero : e.bytes=0
            · exact zero
            · exact False.elim (writes e he wrote 0 (by omega))
        refine ⟨t,by simpa only [callShape,Scan.lookaheadStatement,CoreRules.Symbolic.Flow.exit,CoreRules.Symbolic.Flow.values] using checked,frame,effect,?_,trivial⟩
        intro name v read
        by_cases same : name = (Scan.lookaheadSite .comment).destination
        · subst name
          have eq : v = u8 (if index.toNat < a.n+64 then byteAt a before.state.mem index.toNat else 0) := by
            simpa [CoreRules.Symbolic.read,Option.toExcept] using read.symm
          subst v
          simpa only [facts.memory] using result
        · have old : CoreRules.Symbolic.read env name = .ok v := by
            simpa [CoreRules.Symbolic.read,List.find?,Option.toExcept,
              show ((Scan.lookaheadSite .comment).destination == name) = false from beq_eq_false_iff_ne.mpr (Ne.symm same)] using read
          rw [reads name same]
          exact agrees name v old
      | _ => simp [Pure.pure,Except.pure] at result
    · contradiction
  | _ => contradiction

#print axioms read_at_exec
end S6.ScanLine
