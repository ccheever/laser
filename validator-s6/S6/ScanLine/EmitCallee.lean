import S6.ScanLine.EmitScope
import S6.ScanLine.CalleeSpec
import S6.Helpers.EmitFields

/-!
[inferred] The assumed emit_fields joint is enriched by S3's footprint at its
same pending return. The helper lane's existing actual-scope source certificate
identifies the copied record's representation by machine determinism. It never
changes the entry Scope or substitutes the canonical emit joint.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual-scope emit boundary and full State copy-out.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem emit_callee_joint (callees : Callees) (a : EntryInput) (c : Config) (entry : Scope)
    (state : LexState) (actual : List (String × Val)) (kind first last col available : Nat)
    (ready : FrameReady LaserFragment.fn_933 c)
    (tokens : Tokens a c) (bounded : state.Bounded a) (prefix_ : TokenPrefix a c state.ntok)
    (credit : Credit a state.ntok available) (kindBound : kind ≤ 41) (ordered : first ≤ last)
    (bound : last ≤ a.n) (lower : 1 ≤ col) (upper : col+(last-first) ≤ a.n+1)
    (space : state.nref = 0 → 1 ≤ available)
    (input : Inputs c ([("kind@937",u32 kind),("begin@948",u64 first),("end@961",u64 last),("col@972",u64 col)] ++ state.values "s@989"))
    (data : EmitFieldsData a entry state actual kind first last col)
    (heap : Joint.Entry.heap c entry) :
    ∃ t final,
      Checked lexerS3 a LaserFragment.fn_933.body c .returned [] {t with callers := c.callers} ∧
      t.frame = c.frame ∧ t.callers = stoppedCallers c.callers ∧
      Effect LaserFragment.fn_933 {c with callers := stoppedCallers c.callers} t
        (TokenRange a state.ntok (if state.nref = 0 then 1 else 0)) ["s@989.ntok"] ∧
      Inputs t (({state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} : LexState).values "s@989") ∧
      TokenPrefix a t (state.ntok+(if state.nref=0 then 1 else 0)) ∧
      BodyPath fullLayouts fullProgram emit.body entry .normal final ∧
      SharedStateAgree LaserFragment.fn_933 c.frame t.state final.context ∧
      final.context.read "s" = .ok (.record (if state.nref=0 then updatedFields actual "ntok" (Val.nat .size (state.ntok+1)) else actual)) ∧
      (∀ name, getField (.record (if state.nref=0 then updatedFields actual "ntok" (Val.nat .size (state.ntok+1)) else actual)) name =
        getField (.record (stateFields {state with ntok := state.ntok+(if state.nref=0 then 1 else 0)})) name) := by
  let guarded := {c with callers := stoppedCallers c.callers}
  have contract : Joint.Entry.emit_fields a guarded entry :=
    ⟨state,kind,first,last,col,available,tokens,bounded,prefix_,credit,kindBound,ordered,bound,lower,upper,space,input,
      data.tokens,⟨actual,data.stateRead,data.fieldsAgree⟩,data.kindRead,data.firstRead,data.lastRead,data.colRead,data.writable,heap⟩
  let post := fun (values : List Value) (t : Config) => values = [] ∧
    Effect LaserFragment.fn_933 guarded t (TokenRange a state.ntok (if state.nref=0 then 1 else 0)) ["s@989.ntok"] ∧
    Inputs t (({state with ntok := state.ntok+(if state.nref=0 then 1 else 0)} : LexState).values "s@989") ∧
    TokenPrefix a t (state.ntok+(if state.nref=0 then 1 else 0))
  have specification : ∃ values t, Checked lexerS3 a LaserFragment.fn_933.body guarded .returned values t ∧ post values t := by
    obtain ⟨mode,values,t,count,segment,result,safe,immutable⟩ :=
      (helper_summaries a).emit guarded state kind first last col available LaserFragment.fn_933 rfl guarded
        ⟨ready.1,⟨rfl,frame_ready_stopped ready⟩,tokens,bounded,prefix_,credit,kindBound,ordered,bound,lower,upper,space,input⟩
    cases mode <;> simp only [Posts.at,returns] at result
    exact ⟨values,t,⟨count,segment,safe,immutable⟩,result.1,result.2.1,result.2.2.1,result.2.2.2.1⟩
  obtain ⟨values,t,result,final,checked,frame,callers,body,unit,returns,shared,resultPost⟩ :=
    normal_with_spec callees.emit_joint.1 ready contract specification
  have resultEq := unit rfl
  subst result
  obtain ⟨rfl,effect,afterInput,afterPrefix⟩ := resultPost
  have source : BodyPath fullLayouts fullProgram emit.body entry .normal final := body
  have hn : a.n ≤ 16777214 := tokens.1.1.1
  have expected := emit_fields_scope_path data (by have := bounded.2.1; omega)
    (by have := credit.1; omega) (by intro zero; have := space zero; have := credit.1; have := credit.2; omega)
    (Simple.token_nowrap tokens) ((tokens.1.1.2.2.2.2.2.2.1 _ (Simple.tokenRegion_member a)).2.2)
    (by omega) (by omega) (by omega)
  have contextEq : final.context = (emitFieldsFinal entry a state actual kind first last col).context :=
    congrArg Machine.context (exec_deterministic source.exec expected.exec)
  exact ⟨t,final,checked,frame,callers,effect,afterInput,afterPrefix,source,shared,
    contextEq ▸ emit_fields_final_read data,emit_fields_final_agree data⟩

#print axioms emit_callee_joint
end S6.ScanLine
