import S6.Root.Source
import S6.Completion

/-!
[inferred] The root alone closes the pending IR return. The joint's captured
continuation is empty; entryStart already installs the body as its first task.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — compare complete runs with independent finite budgets.
-/
namespace S6.Root
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.LexSpans
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

def bodyEntry (ir : Config) : Config := {ir with todo := []}

theorem root_body_start (started : entryStart lexerS3 a m = .ok ir) :
    {bodyEntry ir with todo := .stmt lexSpansFn.body :: (bodyEntry ir).todo} = ir := by
  rw [RootSplit.Init.entry_config started]
  rfl

theorem root_body_entry (input : InputContract lexerS3 a m)
    (started : entryStart lexerS3 a m = .ok ir) :
    LexSpansEntry a (bodyEntry ir) (sourceEntry a m) := root_entry (ir := ir) input started

theorem root_body_ready (started : entryStart lexerS3 a m = .ok ir) :
    FrameReady lexSpansFn (bodyEntry ir) := root_frame_ready (ir := ir) started

theorem observation_returned (observed : observeResult a result = some observation) :
    ∃ ntok nref consumed : BitVec 64,
      result.outcome = .returned [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed] ∧
      observeChecked a result.config.state.mem result.config.state.initialized
        ntok.toNat nref.toNat consumed.toNat = some observation := by
  unfold observeResult at observed
  split at observed
  · exact ⟨_,_,_,by assumption,observed⟩
  · cases observed

/-- A successful observed run identifies the pending root return even before
its type/arity check is known to pass. Thus no new return assumption is needed. -/
theorem checked_root_result (checked : Checked p a stmt c .returned values last)
    (callers : c.callers = [])
    (observed : observeResult a (run p fuel {c with todo := .stmt stmt :: c.todo}) = some observation) :
    ∃ final,
      run p fuel {c with todo := .stmt stmt :: c.todo} = ⟨.returned values,final⟩ ∧
      final.state = last.state := by
  have complete : (run p fuel {c with todo := .stmt stmt :: c.todo}).outcome ≠ .exhausted := by
    obtain ⟨ntok,nref,consumed,outcome,_⟩ := observation_returned observed
    rw [outcome]
    intro bad
    cases bad
  by_cases bad : (values.length != last.frame.results.length ||
      !(last.frame.results.zip values).all (fun (ty,v) => ty.accepts v)) = true
  · cases checked.segment with
    | returned path pending scope evaluated =>
      have halt : step p last = .halt (.malformed "return type/arity") last := by
        simp [step,perform,pending,performStmt,evaluated,
          Validator.Showcase.FragmentV1.returnValues,bad,Bind.bind,Except.bind]
        rfl
      have madeRun : run p (checked.count+1) {c with todo := .stmt stmt :: c.todo} =
          ⟨.malformed "return type/arity",last⟩ := by
        rw [path.run_eq]
        simp only [run,halt]
      have same := completed_unique p _ fuel (checked.count+1) complete
        (by rw [madeRun]; intro h; cases h)
      rw [same,madeRun] at observed
      cases observed
  · have types : values.length = last.frame.results.length ∧
        (last.frame.results.zip values).all (fun (ty,v) => ty.accepts v) = true := by
      simpa using bad
    obtain ⟨madeFuel,final,madeRun,state,_⟩ :=
      checked_return_run p a stmt c last values checked callers types
    have same := completed_unique p _ fuel madeFuel complete (by rw [madeRun]; intro h; cases h)
    exact ⟨final,same.trans madeRun,state⟩

theorem scalar_nat_of_value (equal : scalarValue value = .ok (.bits .w64 n)) :
    value.asNat = .ok n.toNat := by
  cases value <;> simp only [scalarValue] at equal <;> try cases equal
  rfl

theorem lexOut_counts {out : LexOut}
    (returned : Surface.returnValues out.value = .ok [.bits .w64 ntok,.bits .w64 nref,.bits .w64 consumed]) :
    out.ntok.asNat = .ok ntok.toNat ∧ out.nref.asNat = .ok nref.toNat ∧
      out.consumed.asNat = .ok consumed.toNat := by
  rcases out with ⟨x,y,z⟩
  cases hx : scalarValue x <;> cases hy : scalarValue y <;> cases hz : scalarValue z
  all_goals simp [Surface.returnValues,LexOut.value,List.mapM_cons,hx,hy,hz,
    Bind.bind,Except.bind,Pure.pure,Except.pure] at returned
  obtain ⟨rfl,rfl,rfl⟩ := returned
  exact ⟨scalar_nat_of_value hx,scalar_nat_of_value hy,scalar_nat_of_value hz⟩

/-- Completion, all returned fields, all bytes and all initialization bits
transfer from the scope-local joint to the actual S3 root run. -/
theorem source_to_ir (normal : Joint.Normal lexSpansFn lexSpans LexSpansEntry)
    (input : InputContract lexerS3 a m) (started : entryStart lexerS3 a m = .ok ir)
    (executed : run lexerS3 fuel ir = result)
    (observed : observeResult a result = some observation) :
    ∃ values out final,
      result.outcome = .returned values ∧
      SourceRun a m out final ∧ Surface.returnValues out.value = .ok values ∧
      result.config.state.mem = final.context.heap.mem ∧
      result.config.state.initialized = final.context.heap.initialized ∧
      sourceObservation a final out = observeResult a result := by
  obtain ⟨values,last,sourceResult,final,checked,_,_,body,_,returned,shared⟩ :=
    normal a (bodyEntry ir) (sourceEntry a m) (root_body_ready started) (root_body_entry input started)
  have path : BodyPath fullLayouts fullProgram lexSpans.body (sourceEntry a m)
      (.returned sourceResult) final := body
  obtain ⟨out,rfl⟩ := lexOut_of_path path
  have callers : (bodyEntry ir).callers = [] := by
    change ir.callers = []
    exact root_callers started
  obtain ⟨irFinal,closed,state⟩ := checked_root_result checked callers
    (by rw [root_body_start started,executed]; exact observed)
  rw [root_body_start started,executed] at closed
  have outcome := congrArg Result.outcome closed
  have mem : result.config.state.mem = final.context.heap.mem :=
    (congrArg (fun r : Result => r.config.state.mem) closed).trans
      ((congrArg State.mem state).trans shared.1)
  have initialized : result.config.state.initialized = final.context.heap.initialized :=
    (congrArg (fun r : Result => r.config.state.initialized) closed).trans
      ((congrArg State.initialized state).trans shared.2.1)
  refine ⟨values,out,final,outcome,source_run_of_body path,returned,mem,initialized,?_⟩
  obtain ⟨ntok,nref,consumed,fields,projection⟩ := observation_returned observed
  have valueEq := Outcome.returned.inj (outcome.symm.trans fields)
  rw [valueEq] at returned
  obtain ⟨x,y,z⟩ := lexOut_counts returned
  simp only [sourceObservation,x,y,z,Except.toOption]
  rw [←mem,←initialized]
  exact projection.trans observed.symm

end S6.Root
