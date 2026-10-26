import S4Shape.V2.RootMemory.Replay

-- @ref LLP 0002.003#118-s4-the-route — lift helper segments and ExitPair byte effects across the real call/return transitions.
namespace S4Shape.V2.RootMemory.CallLockstep
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Lower.FragmentV1.Simulation
set_option maxHeartbeats 1000000

theorem quiet (memory : t.mem = s.mem) (initialized : t.initialized = s.initialized)
    (accesses : t.accesses = s.accesses) : ByteEffect allowed s t :=
  ⟨fun _ _ => ⟨congrFun memory _,congrFun initialized _⟩,
    fun addr before => (congrFun initialized addr).trans before,[],by simpa using accesses,by simp⟩

theorem effect_bytes (effect : Effect fn c t allowed mutable) : ByteEffect allowed c.state t.state :=
  ⟨effect.2.2.2.2.1,effect.2.2.2.2.2.1,effect.2.2.2.2.2.2.2.2⟩

theorem call_path (p : Program) (caller callee stopped resumed : Config)
    (dst : List Name) (name : Name) (args : List CallArg) (site : Site) (rest : List Task)
    (body : Stmt) (values : List Value) (count : Nat)
    (todo : caller.todo = .stmt (.call dst name args site) :: rest)
    (prepared : prepareCall p {caller with todo := rest} dst name args = .ok callee)
    (calleeTodo : callee.todo = [.stmt body])
    (segment : Segment p body {callee with todo := []} .returned values stopped count)
    (returned : returnValues stopped values = .ok (.next resumed)) :
    Steps p (count+2) caller resumed := by
  have start : step p caller = .next callee := by
    have first := step_call p {caller with todo := rest} callee dst name args site prepared
    exact (Split.restore_todo todo) ▸ first
  have bodyPath : Steps p count callee stopped := by
    have restore : {{callee with todo := []} with todo := [.stmt body]} = callee := Split.restore_todo calleeTodo
    exact restore ▸ segment.path
  have final : step p stopped = .next resumed := by
    cases segment with
    | returned path pending scope evaluated => exact step_pending_return ⟨_,_,pending,evaluated⟩ returned
  simpa only [Nat.add_assoc,Nat.add_comm,Nat.add_left_comm] using
    (Steps.single start).trans (bodyPath.trans (.single final))

/-- Helper refinements supply the stopped public equality and callee Effect.
No equality of the helpers' internal traces or step counts is required. The
only footprint premise is inclusion of the helper's declared write range. -/
theorem chunk {writes allowed : Addr → Prop} (c d cf dv tf uv t u : Config)
    (dstF dstV : List Name) (nameF nameV : Name) (argsF argsV : List CallArg)
    (siteF siteV : Site) (restF restV : List Task) (bodyF bodyV : Stmt)
    (values : List Value) (nf nv : Nat)
    (todoF : c.todo = .stmt (.call dstF nameF argsF siteF) :: restF)
    (todoV : d.todo = .stmt (.call dstV nameV argsV siteV) :: restV)
    (preparedF : prepareCall lexerS3 {c with todo := restF} dstF nameF argsF = .ok cf)
    (preparedV : prepareCall shapeProgram {d with todo := restV} dstV nameV argsV = .ok dv)
    (calleeTodoF : cf.todo = [.stmt bodyF]) (calleeTodoV : dv.todo = [.stmt bodyV])
    (segmentF : Segment lexerS3 bodyF {cf with todo := []} .returned values tf nf)
    (segmentV : Segment shapeProgram bodyV {dv with todo := []} .returned values uv nv)
    (returnedF : returnValues tf values = .ok (.next t))
    (returnedV : returnValues uv values = .ok (.next u))
    (bytes : PublicEqual visible tf uv) (effect : Effect fn dv uv writes mutable)
    (larger : ∀ addr, writes addr → allowed addr) :
    Nonempty (ByteLockstep.Chunk allowed c d t u) ∧ PublicEqual visible t u := by
  have callV := Frames.prepareCall_preserves shapeProgram {d with todo := restV} dv dstV nameV argsV preparedV
  have returnV := Frames.returnValues_preserves uv u values returnedV
  have returnF := Frames.returnValues_preserves tf t values returnedF
  have prefixBytes : ByteEffect allowed d.state u.state :=
    (quiet callV.1 callV.2.1 callV.2.2.1).trans
      ((effect_bytes (effect.weaken larger)).trans (quiet returnV.1 returnV.2.1 returnV.2.2.1))
  refine ⟨⟨⟨nf+2,by omega,
    call_path lexerS3 c cf tf t dstF nameF argsF siteF restF bodyF values nf
      todoF preparedF calleeTodoF segmentF returnedF,
    ⟨nv+2,call_path shapeProgram d dv uv u dstV nameV argsV siteV restV bodyV values nv
      todoV preparedV calleeTodoV segmentV returnedV,prefixBytes⟩⟩⟩,?_⟩
  intro addr atPublic
  obtain ⟨memory,initialized⟩ := bytes addr atPublic
  exact ⟨(congrFun returnF.1 addr).trans (memory.trans (congrFun returnV.1 addr).symm),
    (congrFun returnF.2.1 addr).trans (initialized.trans (congrFun returnV.2.1 addr).symm)⟩

#print axioms call_path
#print axioms chunk
end S4Shape.V2.RootMemory.CallLockstep
