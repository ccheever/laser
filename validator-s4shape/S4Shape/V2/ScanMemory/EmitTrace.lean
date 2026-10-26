import S4Shape.V2.ScanMemory.FrozenReturn
import S4Shape.V2.EmitRuns

-- @ref LLP 0002.003#118-s4-the-route — replay emit's four actual stores, retaining payload order and allowing changed source sites.
namespace S4Shape.V2.ScanMemory
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic
open Showcase.FragmentV1.Lexer.Simple S4Shape.EmitProof
set_option maxRecDepth 32768
set_option maxHeartbeats 8000000

def tokenWrites (a : EntryInput) (i : Nat) (token : Token) : List Write :=
  [⟨tokenAddress a i 0,.int .w32 .unsigned,.bits .w32 token.start⟩,
   ⟨tokenAddress a i 4,.int .w32 .unsigned,.bits .w32 token.finish⟩,
   ⟨tokenAddress a i 8,.int .w32 .unsigned,.bits .w32 token.line⟩,
   ⟨tokenAddress a i 12,.int .w32 .unsigned,.bits .w32 token.colKind⟩]

def emitWrites (a : EntryInput) (s : LexState) (kind begin finish col : Nat) : List Write :=
  if s.nref = 0 then tokenWrites a s.ntok (emittedToken s kind begin finish col) else []

theorem Trace.endpoint {s projected t : State} {ws : List Write}
    (trace : Trace s projected ws) (memory : t.mem = projected.mem)
    (initialized : t.initialized = projected.initialized) (accesses : t.accesses = projected.accesses) :
    Trace s t ws := by
  simpa only [List.append_nil] using trace.trans
    (Trace.reads memory initialized [] (by simpa using accesses) (by simp))

theorem stored_trace (typed : fld.ty.accepts value = true)
    (nowrap : addr.toNat + fld.ty.bytes ≤ 2^64) :
    Trace s (storedState s buffer fld addr value site) [⟨addr,fld.ty,value⟩] :=
  .store ⟨addr,fld.ty,value⟩ typed nowrap
    ⟨buffer.region,buffer.role,true,addr,fld.ty.bytes,site⟩ rfl rfl rfl rfl rfl rfl

theorem token_trace (nowrap : a.tokens.toNat + a.tokenCapacity*16 ≤ 2^64)
    (inside : i < a.tokenCapacity) :
    Trace s (storeToken a s i token site0 site1 site2 site3) (tokenWrites a i token) := by
  have one : ∀ (before : State) name off (value : BitVec 32) site, off ≤ 12 →
      Trace before (storedState before (tokenBuffer a) (tokenField name off)
        (tokenAddress a i off) (.bits .w32 value) site)
        [⟨tokenAddress a i off,.int .w32 .unsigned,.bits .w32 value⟩] := by
    intro before name off value site bound
    apply stored_trace rfl
    have address := token_address_nat nowrap inside (by omega : off ≤ 15)
    simp only [tokenField,Ty.bytes,Width.bits,address]
    omega
  exact (one s "start" 0 token.start site0 (by omega)).trans
    ((one _ "end" 4 token.finish site1 (by omega)).trans
      ((one _ "line" 8 token.line site2 (by omega)).trans
        (one _ "col_kind" 12 token.colKind site3 (by omega))))

theorem emit_model_trace (nowrap : a.tokens.toNat + a.tokenCapacity*16 ≤ 2^64)
    (inside : s.nref = 0 → s.ntok < a.tokenCapacity) :
    Trace before (emitModel a before s kind begin finish col) (emitWrites a s kind begin finish col) := by
  by_cases zero : s.nref = 0
  · simp only [emitModel,emitWrites,zero,ite_true]
    exact token_trace nowrap (inside zero)
  · simp only [emitModel,emitWrites,zero,ite_false]
    exact .refl _

theorem flat_model_trace (nowrap : a.tokens.toNat + a.tokenCapacity*16 ≤ 2^64)
    (inside : s.nref = 0 → s.ntok < a.tokenCapacity) :
    Trace before (flatModel a before s kind begin finish col) (emitWrites a s kind begin finish col) := by
  by_cases zero : s.nref = 0
  · simp only [flatModel,emitWrites,zero,ite_true]
    exact token_trace nowrap (inside zero)
  · simp only [flatModel,emitWrites,zero,ite_false]
    exact .refl _

/-- The existing symbolic execution exposes the exact access log, as well as
bytes. Endpoint uniqueness transfers it to the arbitrary returned segment. -/
theorem frozen_emit_trace (ready : FrameReady LaserFragment.fn_933 c) (tokens : Tokens a c)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (emitEnv kind begin finish col s))
    (segment : Segment lexerS3 LaserFragment.fn_933.body c .returned vs t n) :
    Trace c.state t.state (emitWrites a s kind begin finish col) := by
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := emit_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  rw [←emit_code] at run
  obtain ⟨exit,path,_,rel,agree⟩ := execStores_sound lexerS3 a c (tokenLookup a)
    (token_lookup_sound tokens) c ready.2.2.1 ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (token_lengths tokens) run
  have equal : t = exit := ControlOrder.returned_segment_unique segment path.segment
  subst t
  apply Trace.endpoint (emit_model_trace (token_nowrap tokens) ?_) rel.2.2.1 rel.2.2.2.1 rel.2.2.2.2
  intro zero
  have := havailable zero
  have := credit.1
  have := credit.2
  omega

theorem variant_emit_trace (ready : FrameReady shapeEmit c) (tokens : V2.EmitProof.VTokens a c)
    (bounds : EmitBounds a s kind begin finish col available)
    (inputs : Inputs c (emitEnv kind begin finish col s))
    (segment : Segment shapeProgram shapeEmit.body c .returned vs t n) :
    Trace c.state t.state (emitWrites a s kind begin finish col) := by
  rcases bounds with ⟨hn,hcap,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  obtain ⟨env,run,envInputs⟩ := flat_exec a c.state s kind begin finish col available hn hcap bounded credit
    hkind hbegin hfinish hcol hroom havailable
  have shape : c.frame.bindings.map (·.decl) = flatLocals := ready.2.2.1.trans emit_locals
  obtain ⟨exit,path,_,rel,agree⟩ := execStores_sound shapeProgram a c (tokenLookup a)
    (V2.EmitProof.token_lookup_v tokens) c shape ready.2.2.2.1 (Simple.agrees_of_inputs inputs)
    (storeRelation_refl c emitProtected) (V2.EmitProof.token_lengths_v tokens) run
  have execution : Segment shapeProgram shapeEmit.body c .returned [] exit path.count := by
    simpa only [emit_body,exitOf,valuesOf] using path.segment
  have equal : t = exit := ControlOrder.returned_segment_unique segment execution
  subst t
  apply Trace.endpoint (flat_model_trace (V2.EmitProof.token_nowrap_v tokens) ?_)
    rel.2.2.1 rel.2.2.2.1 rel.2.2.2.2
  intro zero
  have := havailable zero
  have := credit.1
  have := credit.2
  omega

private theorem env_formal (pair : Name × Value) (member : pair ∈ emitEnv kind begin finish col s) :
    pair.1 ∈ LaserFragment.fn_933.params.flatMap paramNames := by
  simp only [emitEnv,LexState.values,List.mem_append,List.mem_cons,List.mem_nil_iff,or_false] at member
  rcases member with (rfl | rfl | rfl | rfl) |
    (rfl | rfl | rfl | rfl | rfl | rfl | rfl | rfl) <;>
    simp [LaserFragment.fn_933,paramNames]

/-- Closed callee row over arbitrary paired returned executions, rather than
only the convenient witnesses built by the emit refinement proof. -/
theorem emit_store_traces :
    AtEntries LaserFragment.fn_933 shapeEmit EmitPre
      (fun af av c d _ => ∀ runs : PairedRuns LaserFragment.fn_933 shapeEmit af av c d,
        ∃ ws, Trace c.state runs.frozenExit.state ws ∧ Trace d.state runs.variantExit.state ws) := by
  intro af av c d pre entries same contract pools runs
  rcases pre with ⟨s,kind,begin,finish,col,available,entry,tokens,bounded,prefix_,credit,
    hkind,hbegin,hfinish,hcol,hroom,havailable,inputs⟩
  rcases same with ⟨source,tok,refs,scratch,n,capacity,bytes⟩
  have inputF : Inputs c (emitEnv kind begin finish col s) := inputs
  have inputV : Inputs d (emitEnv kind begin finish col s) := by
    intro pair member
    exact (entries.formals _ (env_formal pair member)).symm.trans (inputF pair member)
  have buffer := entries.buffers ⟨"toks","Token",true⟩ (by simp [LaserFragment.fn_933])
  have tokensV : V2.EmitProof.VTokens av d := by
    refine ⟨contract,?_⟩
    rw [←buffer,tokens.2]
    simp only [tokenBuffer,tok,capacity]
  have boundsF : EmitBounds af s kind begin finish col available :=
    ⟨tokens.1.1.1,tokens.1.1.2.2.1,bounded,credit,hkind,hbegin,hfinish,hcol,hroom,havailable⟩
  have boundsV : EmitBounds av s kind begin finish col available := by
    simpa only [EmitBounds,LexState.Bounded,Credit,←n,←capacity] using boundsF
  refine ⟨emitWrites af s kind begin finish col,
    frozen_emit_trace entries.frozenReady tokens boundsF inputF runs.frozenRun,?_⟩
  have trace := variant_emit_trace entries.variantReady tokensV boundsV inputV runs.variantRun
  simpa only [emitWrites,tokenWrites,tokenAddress,←tok] using trace

#print axioms frozen_emit_trace
#print axioms variant_emit_trace
#print axioms emit_store_traces
end S4Shape.V2.ScanMemory
