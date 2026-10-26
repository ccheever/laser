import S4Shape.V2.RootMemory.RunTrace
import Validator.Showcase.LexerCore.Rules.Symbolic

-- @ref LLP 0002.003#118-s4-the-route — replay one evaluated literal store; no rewrite-generator correctness is assumed.
namespace S4Shape.V2.RootMemory.StoreLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 1000000

open Hoare.CoreRules.Symbolic (Sound)

theorem write_address_sound {c d : Config} (buffer field : Name) (indexF indexV : Expr)
    (buffers : c.frame.buffer buffer = d.frame.buffer buffer)
    (indices : Sound (eval c.frame c.state indexF) (eval d.frame d.state indexV)) :
    Sound (accessAddress lexerS3 c.frame c.state buffer indexF field true)
      (accessAddress shapeProgram d.frame d.state buffer indexV field true) := by
  simp only [accessAddress]
  apply (show Sound (c.frame.buffer buffer) (d.frame.buffer buffer) from fun _ h => buffers ▸ h).bind
  intro b
  have layout : shapeProgram.layout b.layout = lexerS3.layout b.layout := rfl
  rw [layout]
  apply (Sound.refl _).bind
  intro l
  split
  · exact .refl _
  · apply (Sound.refl _).bind
    intro fld
    apply indices.bind
    intro value
    exact .refl _

theorem store_step (p : Program) (d : Config) (rest : List Task)
    (buffer field : Name) (index expression : Expr) (check : Check)
    (b : Buffer) (fld : Field) (addr : Addr) (value : Value)
    (todo : d.todo = .stmt (.store buffer index field expression check) :: rest)
    (address : accessAddress p d.frame d.state buffer index field true = .ok (b,fld,addr,true))
    (evaluated : eval d.frame d.state expression = .ok value)
    (typed : fld.ty.accepts value = true) :
    step p d = .next {d with state := storedState d.state b fld addr value check.site, todo := rest} := by
  simp [step,perform,performStmt,todo,address,evaluated,typed,storedState,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem store_trace (s : State) (b : Buffer) (fld : Field) (addr : Addr)
    (value : Value) (site : Site) (typed : fld.ty.accepts value = true)
    (nowrap : addr.toNat + fld.ty.bytes ≤ 2^64) :
    ScanMemory.Trace s (storedState s b fld addr value site) [⟨addr,fld.ty,value⟩] :=
  .store ⟨addr,fld.ty,value⟩ typed nowrap
    ⟨b.region,b.role,true,addr,fld.ty.bytes,site⟩ rfl rfl rfl rfl rfl rfl

/-- Different private cells, access sites and buffer names are allowed. The
actual checked address, field type and value determine both byte projections. -/
theorem store_public_equal (before : PublicEqual visible c d)
    (bf bv : Buffer) (fld : Field) (addr : Addr) (value : Value) (sf sv : Site) :
    PublicEqual visible
      {c with state := storedState c.state bf fld addr value sf}
      {d with state := storedState d.state bv fld addr value sv} := by
  intro x atPublic
  obtain ⟨memory,initialized⟩ := before x atPublic
  exact ⟨Statements.value_write_congr_at value c.state.mem d.state.mem addr x memory,
    by simpa only [storedState,recordAccess,State.markInitialized] using
      congrArg (fun bit => (decide (addr.toNat ≤ x.toNat) &&
        decide (x.toNat < addr.toNat + fld.ty.bytes)) || bit) initialized⟩

/-- Replay a frozen store as one literal V2 store. The remaining obligations
are evaluations in the related current states, rather than an execution or
postcondition hypothesis. Nonwrap comes from the actual frozen safe step. -/
theorem replay_store (af : EntryInput) (c d t : Config) (restF restV : List Task)
    (bufferF bufferV fieldF fieldV : Name) (indexF indexV expressionF expressionV : Expr)
    (checkF checkV : Check) (before : PublicEqual visible c d)
    (todoF : c.todo = .stmt (.store bufferF indexF fieldF expressionF checkF) :: restF)
    (todoV : d.todo = .stmt (.store bufferV indexV fieldV expressionV checkV) :: restV)
    (next : step lexerS3 c = .next t)
    (safe : SafeTransition lexerS3 af c.state t.state)
    (addresses : ∀ b fld addr,
      accessAddress lexerS3 c.frame c.state bufferF indexF fieldF true = .ok (b,fld,addr,true) →
      ∃ bv, accessAddress shapeProgram d.frame d.state bufferV indexV fieldV true = .ok (bv,fld,addr,true))
    (values : ∀ value, eval c.frame c.state expressionF = .ok value →
      eval d.frame d.state expressionV = .ok value) :
    ∃ u writes, step shapeProgram d = .next u ∧ PublicEqual visible t u ∧
      ScanMemory.Trace c.state t.state writes ∧ ScanMemory.Trace d.state u.state writes := by
  have source : step lexerS3
      {c with todo := .stmt (.store bufferF indexF fieldF expressionF checkF) :: restF} = .next t := by
    simpa only [← todoF] using next
  obtain ⟨b,fld,addr,value,address,evaluated,typed,endpoint,allowed⟩ :=
    Statements.store_allowed lexerS3 af c t restF bufferF indexF fieldF expressionF checkF source safe
  obtain ⟨bv,addressV⟩ := addresses b fld addr address
  have evaluatedV := values value evaluated
  obtain ⟨region,_,_,_,nowrap,_,upper,_⟩ := allowed
  have bound : addr.toNat + fld.ty.bytes ≤ 2^64 := by
    unfold Region.NoWrap at nowrap
    dsimp only at upper
    omega
  let u := {d with state := storedState d.state bv fld addr value checkV.site, todo := restV}
  have nextV := store_step shapeProgram d restV bufferV fieldV indexV expressionV checkV
    bv fld addr value todoV addressV evaluatedV typed
  refine ⟨u,[⟨addr,fld.ty,value⟩],nextV,?_,?_,store_trace _ _ _ _ _ _ typed bound⟩
  · have equal := store_public_equal before b bv fld addr value checkF.site checkV.site
    simpa only [endpoint,u,storedState,PublicEqual] using equal
  · simpa only [endpoint,storedState] using store_trace c.state b fld addr value checkF.site typed bound

#print axioms replay_store
#print axioms store_public_equal
end S4Shape.V2.RootMemory.StoreLockstep
