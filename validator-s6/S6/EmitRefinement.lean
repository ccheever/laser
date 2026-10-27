import S6.Completion
import S6.SurfaceEmitExact

-- @ref LLP 0002.003#4-sequence-gates-and-cost — S6 record/scalar correspondence, including memory effects.
namespace S6.Pilot
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem emit_joint (a : EntryInput) (c : Config) (s : LexState) (kind begin finish col available : Nat)
    (ready : FrameReady LaserFragment.fn_933 c) (tokens : Tokens a c) (bounded : s.Bounded a)
    (credit : Credit a s.ntok available) (hk : kind ≤ 41) (hb : begin ≤ finish) (hf : finish ≤ a.n)
    (hc : 1 ≤ col) (hcol : col+(finish-begin) ≤ a.n+1)
    (availableIf : s.nref = 0 → 1 ≤ available)
    (inputs : Inputs c (emitEnv kind begin finish col s)) :
    ∃ t, Checked lexerS3 a LaserFragment.fn_933.body c .returned [] t ∧ t.frame = c.frame ∧
      t.state.mem = (emitModel a c.state s kind begin finish col).mem ∧
      t.state.initialized = (emitModel a c.state s kind begin finish col).initialized ∧
      Inputs t (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989") := by
  have hn : a.n ≤ 16777214 := tokens.1.1.1
  have hcap : a.tokenCapacity < 2^53 := tokens.1.1.2.2.1
  obtain ⟨env,run,envInputs⟩ := emit_exec a c.state s kind begin finish col available hn hcap bounded credit
    hk hb hf hc hcol availableIf
  rw [← emit_code] at run
  obtain ⟨t,path,hframe,rel,agree⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (token_lengths tokens) run
  refine ⟨t,path,hframe,rel.2.2.1,rel.2.2.2.1,?_⟩
  intro pair hp
  exact agree _ _ (envInputs pair hp)

/-- The source record and its eight IR fields are compared as well as every
byte and initialized bit. The entry facts are exactly the existing helper
bounds/credits; no source-completion premise is present. -/
theorem emit_refines_surface (a : EntryInput) (c : Config) (s : LexState)
    (kind begin finish col available fuel : Nat)
    (ready : FrameReady LaserFragment.fn_933 c) (tokens : Tokens a c) (bounded : s.Bounded a)
    (credit : Credit a s.ntok available) (hk : kind ≤ 41) (hb : begin ≤ finish) (hf : finish ≤ a.n)
    (hc : 1 ≤ col) (hcol : col+(finish-begin) ≤ a.n+1)
    (availableIf : s.nref = 0 → 1 ≤ available)
    (inputs : Inputs c (emitEnv kind begin finish col s)) (callers : c.callers = [])
    (values : List Value)
    (normal : (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_933.body :: c.todo}).outcome = .returned values) :
    ∃ final,
      Surface.BodyPath layouts predicates emit.body
        (emitScope a c.state s kind begin finish col ["kind","begin","end","col"]) .normal
        ⟨final,[],["kind","begin","end","col"]⟩ ∧
      values = [] ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_933.body :: c.todo}).config.state.mem = final.heap.mem ∧
      (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_933.body :: c.todo}).config.state.initialized = final.heap.initialized ∧
      final.read "s" = .ok (.record (stateFields {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)})) ∧
      Inputs (run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_933.body :: c.todo}).config
        (({s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)}).values "s@989") := by
  obtain ⟨t,checked,frame,memory,initialized,stateInputs⟩ :=
    emit_joint a c s kind begin finish col available ready tokens bounded credit hk hb hf hc hcol availableIf inputs
  obtain ⟨madeFuel,madeFinal,madeRun,madeState,madeFrame⟩ := checked_return_run lexerS3 a
    LaserFragment.fn_933.body c t [] checked callers
    (by rw [frame,ready.2.1]; exact ⟨rfl,rfl⟩)
  have equal := completed_unique lexerS3 {c with todo := .stmt LaserFragment.fn_933.body :: c.todo}
    fuel madeFuel (by rw [normal]; intro bad; cases bad) (by rw [madeRun]; intro bad; cases bad)
  have actual : run lexerS3 fuel {c with todo := .stmt LaserFragment.fn_933.body :: c.todo} =
      ⟨.returned [],madeFinal⟩ := equal.trans madeRun
  have hn : a.n ≤ 16777214 := tokens.1.1.1
  have hcap : a.tokenCapacity < 2^53 := tokens.1.1.2.2.1
  have hsize : s.ntok+1 ≤ 9007199254740991 := by have h := credit.1; omega
  have hindex : s.nref = 0 → s.ntok < a.tokenCapacity := by
    intro hz
    have h := availableIf hz
    have h0 := credit.1
    have h1 := credit.2
    omega
  have hnref : s.nref < 2^64 := by have h := bounded.2.1; omega
  have align : a.tokens.toNat % 4 = 0 :=
    (tokens.1.1.2.2.2.2.2.2.1 _ (tokenRegion_member a)).2.2
  refine ⟨emitContext a (emitModel a c.state s kind begin finish col)
      {s with ntok := s.ntok+(if s.nref = 0 then 1 else 0)} kind begin finish col,
    emit_source_path a c.state s kind begin finish col ["kind","begin","end","col"] rfl hnref hsize hindex
      (token_nowrap tokens) align (by omega) (by omega) (by omega),?_,?_,?_,rfl,?_⟩
  · rw [actual] at normal
    exact (Outcome.returned.inj normal).symm
  · rw [actual]
    exact (congrArg State.mem madeState).trans memory
  · rw [actual]
    exact (congrArg State.initialized madeState).trans initialized
  · rw [actual]
    simpa only [Inputs,madeState,madeFrame] using stateInputs

#print axioms emit_refines_surface
end S6.Pilot
