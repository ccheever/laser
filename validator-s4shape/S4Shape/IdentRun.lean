import S4Shape.IdentEntry

-- @ref LLP 0002.003#118-s4-the-route — initialize V's cursor, run the exact loop and return its first rejected index.
namespace S4Shape.IdentProof
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.Symbolic Simple Scanners
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def tableInitialEnv (start limit : Nat) : Symbolic.Env :=
  [("start@811",u64 start),("limit@824",u64 limit)]
def tableInit : Stmt := .assign "i@857" (.local "start@811")
def tableAfter : Stmt := .seq (.ret [.local "i@857"]) .skip

theorem table_init_exec (a : EntryInput) (m : Mem) (start limit : Nat) :
    tableExec a m (tableInitialEnv start limit) tableInit = .ok (tableEnv start limit start,.normal) := by
  simp [tableExec,tableInitialEnv,tableInit,tableEnv,tableProtected,identLocals,addedLocals,
    execControl,Symbolic.eval,Symbolic.read,List.find?,Option.toExcept,
    Ty.accepts,u64,show (Width.w64 == Width.w64) = true from rfl,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

theorem table_function_run (a : EntryInput) (d : Config) (start limit : Nat)
    (context : TableContext a d) (ready : FrameReady shapeIdent d)
    (inputs : Inputs d (tableInitialEnv start limit)) (bound : start ≤ limit) (upper : limit ≤ a.n) :
    ∃ result final n,
      Segment shapeProgram shapeIdent.body d .returned [u64 result] final n ∧
      AccessSafe shapeProgram a n {d with todo := .stmt shapeIdent.body :: d.todo} ∧
      ImmutablePreserved shapeProgram a d.state.mem final.state.mem ∧
      FirstStop (fun i => identAdmit a d.state.mem i limit) start limit result ∧
      Effect shapeIdent d final (fun _ => False) := by
  let initBase := {d with todo := .stmt (.seq tableLoop tableAfter) :: d.todo}
  obtain ⟨middle,hinit,frameInit,effectInit,agreeInit,_⟩ := table_read_exec_sound initBase
    context.shape context.distinct context.source context.names (shapeFetch a d.state.mem)
    (shape_fetch_sound a initBase context.source context.tables) (agrees_of_inputs inputs)
    context.live.bounds context.live.fresh context.live.rank context.live.ranks
    (table_init_exec a d.state.mem start limit)
  have contextMiddle : TableContext a middle :=
    context.of_alloc frameInit (checked_callers (c := initBase) hinit) effectInit
  have facts : TableFrame a start limit middle start := by
    refine ⟨contextMiddle,?_⟩
    intro pair member
    have read : Symbolic.read (tableEnv start limit start) pair.1 = .ok pair.2 := by
      simp only [tableEnv,List.mem_cons,List.mem_nil_iff,or_false] at member
      rcases member with rfl | rfl | rfl <;> rfl
    exact agreeInit _ _ read
  let loopBase := {middle with todo := .stmt tableAfter :: d.todo}
  obtain ⟨last,result,hloop,frameLoop,effectLoop,lastFacts,stop⟩ :=
    table_loop_exact loopBase (facts.with_todo loopBase.todo) bound upper
  let final := {last with todo := .stmt (.ret [.local "i@857"]) :: .stmt .skip :: d.todo}
  have returned : Checked shapeProgram a (.ret [.local "i@857"])
      {last with todo := .stmt .skip :: d.todo} .returned [u64 result] final := by
    apply checked_return
    simp only [Validator.Showcase.FragmentV1.evalList,Validator.Showcase.FragmentV1.eval,
      table_cursor lastFacts,Bind.bind,Except.bind,Pure.pure,Except.pure]
  have after_ : Checked shapeProgram a tableAfter {last with todo := d.todo} .returned [u64 result] final :=
    checked_seq_exit returned (by decide)
  have body : Checked shapeProgram a shapeIdent.body d .returned [u64 result] final := by
    rw [ident_body]
    change Checked shapeProgram a (.seq tableInit (.seq tableLoop tableAfter)) d .returned [u64 result] final
    exact checked_seq hinit (checked_seq hloop after_)
  have finalFrame : final.frame = d.frame := frameLoop.trans frameInit
  have finalEffect : AllocReadEffect tableProtected d.frame d.state final.state :=
    effectInit.trans (by simpa only [loopBase,initBase,frameInit] using effectLoop)
  have paramsEq : shapeIdent.params.flatMap paramNames = tableProtected := by rw [ident_params]; rfl
  have effect : Effect shapeIdent d final (fun _ => False) :=
    effect_of_alloc_read ready finalFrame (segment_callers body.segment)
      (by simpa only [paramsEq] using finalEffect)
  exact ⟨result,final,body.count,body.segment,body.safe,body.immutable,
    by simpa only [loopBase,effectInit.memory] using stop,effect⟩

#print axioms table_function_run
end S4Shape.IdentProof
