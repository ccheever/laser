import Validator.Showcase.LexerLeaf.Simple.DeclarationLoop

/-!+[inferred] A proof-side atomic extension for the already proved frozen loop.
The callback checks the exact loop and initialized arguments. Its success is
justified below by real checked execution and maximal-prefix uniqueness.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — loop summary composition.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Simple
open Hoare Hoare.Symbolic
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
variable {a : EntryInput} {start limit finish : Nat}

noncomputable def declarationAtom (a : EntryInput) (m : Mem) (start limit finish : Nat)
    (env : Env) (stmt : Stmt) : EvalM (Env × Flow) := by
  classical
  exact if stmt = declarationLoopCode then
    if Symbolic.read env "start@2849" = .ok (u64 start) ∧
        Symbolic.read env "limit@2862" = .ok (u64 limit) ∧
        Symbolic.read env "end@2895" = .ok (u64 start) then
      .ok (declarationEnv start limit finish,.normal)
    else .error "symbolic declaration loop arguments"
  else declarationReadAtom a m env stmt

theorem declaration_program_sound (before : Config) (source : Source a before)
    (shape : before.frame.bindings.map (·.decl) = LaserFragment.fn_948.locals)
    (distinct : CellDistinct before.frame) (agree : Agrees before.frame before.state env)
    (hstart : start ≤ limit) (hlimit : limit ≤ a.n)
    (candidate : MaximalAlpha a before.state.mem start limit finish)
    (run : execControl (declarationAtom a before.state.mem start limit finish) LaserFragment.fn_948.locals
      ["start@2849","limit@2862"] (sourceLengths a) env stmt = .ok (env',out)) :
    ∃ t, Checked lexerS3 a stmt before out.exit out.values t ∧ t.frame = before.frame ∧
      ReadEffect ["start@2849","limit@2862"] before.frame before.state t.state ∧
      Agrees t.frame t.state env' ∧ ExitStack out before t := by
  classical
  apply execControl_sound lexerS3 a _ (ReadEffect ["start@2849","limit@2862"])
    (readEffectSystem _) (fun f s => f = before.frame ∧ s.mem = before.state.mem ∧ s.initialized = before.state.initialized)
    (fun he hi => ⟨hi.1,he.1.2.1.trans hi.2.1,he.1.2.2.1.trans hi.2.2⟩)
    ?_ stmt before shape distinct agree ⟨rfl,rfl,rfl⟩ (source_lengths source) run
  intro stmt env env' out c shape distinct agree inv lens run
  have sourceC : Source a c := by
    have hf : c.frame = before.frame := inv.1
    have hm : c.state.mem = before.state.mem := inv.2.1
    have hi : c.state.initialized = before.state.initialized := inv.2.2
    simpa only [Source,Context,hf,hm,hi] using source
  unfold declarationAtom at run
  split at run
  next hstmt =>
    subst stmt
    split at run
    next args =>
      simp only [Except.ok.injEq,Prod.mk.injEq] at run
      rcases run with ⟨rfl,rfl⟩
      have facts : DeclarationFrame a start limit c start := by
        refine ⟨sourceC,shape,distinct,?_⟩
        intro pair hp
        simp only [declarationEnv,List.mem_cons,List.mem_nil_iff,or_false] at hp
        rcases hp with rfl | rfl | rfl
        · exact agree _ _ args.1
        · exact agree _ _ args.2.1
        · exact agree _ _ args.2.2
      obtain ⟨t,result,hpath,hf,he,facts',maximal⟩ := declaration_loop c facts hstart hlimit
      have hm : c.state.mem = before.state.mem := inv.2.1
      have hresult : result = finish :=
        maximalAlpha_unique (by simpa only [hm] using maximal) candidate
      exact ⟨t,hpath,hf,he,agrees_of_inputs (by simpa only [hresult] using facts'.2.2.2),trivial⟩
    next bad => contradiction
  next notLoop =>
    cases stmt with
    | load dst buf idx field check =>
      have hx : declarationExec a c.state.mem env (.load dst buf idx field check) = .ok (env',out) := by
        change declarationReadAtom a c.state.mem env (.load dst buf idx field check) = _
        simpa only [inv.2.1] using run
      exact declaration_exec_sound c shape distinct sourceC agree hx
    | _ => contradiction

#print axioms declaration_program_sound
end Validator.Showcase.FragmentV1.Lexer.Simple
