import Validator.Showcase.LexerCore.ScanQuotedColor.ScopedControl
import Validator.Showcase.LexerCore.ScanQuotedColor.Ready
import Validator.Showcase.FragmentV1Rules.SummaryCalls

/-!
[inferred] Both frozen color lookaheads execute through the allowed helper summary.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — allocated read-only calls in color acceptance.
-/
namespace Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
open Hoare.CoreRules Scan
set_option maxRecDepth 16384
set_option maxHeartbeats 5000000
set_option backward.isDefEq.respectTransparency false
variable {start : Nat}

noncomputable def colorSite (stmt : Stmt) : Option AtSite := by
  classical
  exact if stmt = lookaheadStatement .colorWord then some .colorWord else
    if stmt = lookaheadStatement .colorDash then some .colorDash else none

theorem color_site_shape (found : colorSite stmt = some which) : stmt = lookaheadStatement which := by
  classical
  unfold colorSite at found
  split at found
  · next eq => cases found; exact eq
  · split at found
    · next eq => cases found; exact eq
    · contradiction

noncomputable def colorAtAtom (a : EntryInput) (snapshot : Mem) (env : Symbolic.Env) (stmt : Stmt) :
    EvalM (Symbolic.Env × Symbolic.Flow) := do
  let which ← (colorSite stmt).toExcept "not a color lookahead"
  let value ← Symbolic.read env (lookaheadSite which).argument
  match value with
  | .bits .w64 index => pure (((lookaheadSite which).destination,
      u8 (if index.toNat < a.n+64 then byteAt a snapshot index.toNat else 0))::env,.normal)
  | _ => throw "color lookahead index type"

theorem invariant_alloc (inv : ScanInvariant a c initial current start finish cursor available)
    (frame : t.frame = c.frame) (effect : Hoare.AllocReadEffect routeKeep c.frame c.state t.state) :
    ScanInvariant a t initial current start finish cursor available := by
  rcases inv with ⟨src,tokens,pool,bounded,ordered,upper,bound,nref,line,base,seen,depth,ntok,
    reads,bad,prefixTokens,credit,room,tail⟩
  have stateReads : Inputs t (current.values "s@1319" ++ [("i@1393",u64 cursor)]) := by
    apply reads.congr frame
    intro name value hn
    rw [frame]
    apply effect.params name
    simp only [LexState.values,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false,Prod.mk.injEq] at hn
    rcases hn with (⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩ | ⟨rfl,_⟩) | ⟨rfl,_⟩
    all_goals simp [routeKeep,scanKeep,scanReadonly]
  obtain ⟨badCol,badRead,lo,hi⟩ := bad
  have afterBad : Inputs t [("bad_col@1360",u32 badCol)] := by
    intro nv hn
    simp only [List.mem_singleton] at hn
    subst nv
    rw [frame,effect.params "bad_col@1360" (by simp [routeKeep,scanKeep,scanReadonly])]
    exact badRead ("bad_col@1360",u32 badCol) (by simp)
  exact ⟨source_of_same_bytes src frame effect.memory effect.initialized,
    tokens_of_same_bytes tokens frame effect.memory effect.initialized,
    pool_of_same_bytes pool frame effect.memory effect.initialized,bounded,ordered,upper,bound,nref,line,base,seen,depth,ntok,
    stateReads,⟨badCol,afterBad,lo,hi⟩,tokenPrefix_of_same_bytes prefixTokens effect.memory effect.initialized,credit,room,tail⟩

structure AtInvariant (a : EntryInput) (before : Config) (initial current : LexState)
    (start finish cursor available : Nat) (f : Frame) (s : State) : Prop where
  frame : f = before.frame
  memory : s.mem = before.state.mem
  live : LiveFrame LaserFragment.fn_934 ⟨s,f,[],before.callers⟩
  scan : ScanInvariant a ⟨s,f,[],before.callers⟩ initial current start finish cursor available

theorem at_invariant_preserve (h : Hoare.AllocReadEffect routeKeep f s t)
    (inv : AtInvariant a before initial current start finish cursor available f s) :
    AtInvariant a before initial current start finish cursor available f t := by
  exact ⟨inv.frame,h.memory.trans inv.memory,
    inv.live.after rfl rfl h.grows (h.fresh (fun b hb => (inv.live.bounds b hb).1) inv.live.fresh),
    invariant_alloc inv.scan rfl h⟩

theorem color_at_exec (a : EntryInput) (helpers : HelperSummaries a) (before : Config)
    (initial current : LexState) (start finish cursor available : Nat)
    (live : LiveFrame LaserFragment.fn_934 before)
    (inv : ScanInvariant a before initial current start finish cursor available)
    (input : Inputs before env)
    (run : Symbolic.execControl (colorAtAtom a before.state.mem) LaserFragment.fn_934.locals routeKeep
      Symbolic.noLengths env stmt = .ok (env',flow)) :
    ∃ t, Checked lexerS3 a stmt before flow.exit flow.values t ∧ t.frame = before.frame ∧
      Hoare.AllocReadEffect routeKeep before.frame before.state t.state ∧
      Symbolic.Agrees t.frame t.state env' := by
  classical
  let Eff := Hoare.AllocReadEffect routeKeep
  have effects : Symbolic.EffectSystem routeKeep Eff := ⟨fun h => Hoare.AllocReadEffect.localUpdate (by
    simpa only [Hoare.LocalEffect,LocalEffect] using h),fun h k => h.trans k⟩
  let Inv := AtInvariant a before initial current start finish cursor available
  obtain ⟨t,checked,frame,effect,agree,_⟩ := Symbolic.quoted_scoped_sound lexerS3 a before.callers
    (colorAtAtom a before.state.mem) Eff effects Inv (fun h hi => at_invariant_preserve h hi)
    (by
        intro stmt env env' out c shape distinct agrees facts scope lengths executed
        unfold colorAtAtom at executed
        obtain ⟨which,hwhich,readRun⟩ := Symbolic.bind_ok.mp executed
        have found : colorSite stmt = some which := by
          cases h : colorSite stmt <;> simp_all [Option.toExcept]
        have stmtShape := color_site_shape found
        subst stmt
        obtain ⟨value,hvalue,valueRun⟩ := Symbolic.bind_ok.mp readRun
        cases value with
        | bits w index =>
          cases w <;> try { simp [Pure.pure,Except.pure] at valueRun }
          simp only [Pure.pure,Except.pure,Except.ok.injEq,Prod.mk.injEq] at valueRun
          obtain ⟨rfl,rfl⟩ := valueRun
          have liveC : LiveFrame LaserFragment.fn_934 c :=
            facts.live.after rfl scope (Nat.le_refl _) facts.live.fresh
          have invC : ScanInvariant a c initial current start finish cursor available := facts.scan
          have arguments : Inputs c [((lookaheadSite which).argument,.bits .w64 index)] := by
            intro nv hn; simp only [List.mem_singleton] at hn; subst nv
            exact agrees _ _ hvalue
          obtain ⟨t,call,liveT,invT,effect,result,mem,init,other⟩ := lookahead_preserves_scan a helpers c initial current
            start finish cursor available which index liveC invC arguments
          have atomEffect : Eff c.frame c.state t.state := by
            refine ⟨effect.2.2.1,mem,init,effect.2.2.2.2.2.2.1,?_,fun _ _ => effect.2.2.2.1,?_⟩
            · intro name member
              have different : name ≠ (lookaheadSite which).destination := by
                have keptName : (lookaheadSite which).destination ∉ routeKeep := by cases which <;> decide
                intro eq; subst name; exact keptName member
              simpa only [effect.1] using other name different
            · obtain ⟨delta,trace,writes⟩ := effect.2.2.2.2.2.2.2.2
              refine ⟨delta,trace,?_⟩
              intro e he hw
              by_cases zero : e.bytes = 0
              · exact zero
              · exact False.elim (writes e he hw 0 (by omega))
          refine ⟨t,call,effect.1,atomEffect,?_,trivial⟩
          intro name v hv
          by_cases same : name = (lookaheadSite which).destination
          · subst name
            have eq : v = u8 (if index.toNat < a.n+64 then byteAt a before.state.mem index.toNat else 0) := by
              simpa [Symbolic.read,Option.toExcept] using hv.symm
            subst v
            have snapshotEq : c.state.mem = before.state.mem := facts.memory
            simpa only [snapshotEq] using result
          · have old : Symbolic.read env name = .ok v := by
              simpa [Symbolic.read,List.find?,Option.toExcept,show ((lookaheadSite which).destination == name) = false from beq_eq_false_iff_ne.mpr (Ne.symm same)] using hv
            rw [other name same]
            exact agrees name v old
        | _ => simp [Pure.pure,Except.pure] at valueRun
    ) stmt before live.shape live.distinct (agrees_of_inputs input)
    ⟨rfl,rfl,Split.live_todo live [],inv⟩ rfl (Symbolic.noLengths_sound _ _) run
  exact ⟨t,checked,frame,effect,agree⟩

theorem color_word_site : colorSite (lookaheadStatement .colorWord) = some .colorWord := by
  classical
  unfold colorSite
  rw [if_pos rfl]
theorem color_dash_site : colorSite (lookaheadStatement .colorDash) = some .colorDash := by
  classical
  unfold colorSite
  have ne : lookaheadStatement .colorDash ≠ lookaheadStatement .colorWord := by
    simp [lookaheadStatement,lookaheadSite]
  rw [if_neg ne,if_pos rfl]

theorem color_word_call (read : Symbolic.read env (lookaheadSite .colorWord).argument = .ok (u64 index))
    (bound : index < a.n+64) (small : index < 2^64) :
    Symbolic.execControl (colorAtAtom a snapshot) LaserFragment.fn_934.locals routeKeep Symbolic.noLengths env
      (lookaheadStatement .colorWord) =
        .ok (((lookaheadSite .colorWord).destination,u8 (byteAt a snapshot index))::env,.normal) := by
  change colorAtAtom a snapshot env (lookaheadStatement .colorWord) = _
  simp only [colorAtAtom,color_word_site,Option.toExcept,read,u64,Width.bits,
    Bind.bind,Except.bind,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,bound,↓reduceIte,Pure.pure,Except.pure]

theorem color_dash_call (read : Symbolic.read env (lookaheadSite .colorDash).argument = .ok (u64 index))
    (bound : index < a.n+64) (small : index < 2^64) :
    Symbolic.execControl (colorAtAtom a snapshot) LaserFragment.fn_934.locals routeKeep Symbolic.noLengths env
      (lookaheadStatement .colorDash) =
        .ok (((lookaheadSite .colorDash).destination,u8 (byteAt a snapshot index))::env,.normal) := by
  change colorAtAtom a snapshot env (lookaheadStatement .colorDash) = _
  simp only [colorAtAtom,color_dash_site,Option.toExcept,read,u64,Width.bits,
    Bind.bind,Except.bind,BitVec.toNat_ofNat,Nat.mod_eq_of_lt small,bound,↓reduceIte,Pure.pure,Except.pure]

#print axioms color_at_exec
end Validator.Showcase.FragmentV1.Lexer.ScanSplit.Quoted
