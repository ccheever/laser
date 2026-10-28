import S6.LexSpans.ScanCopy
import Validator.Showcase.LexerCore.RootIndentScan.ScanReturn

/-!
[inferred] The root scan adapter composes the supplied closed normal joint at
the real ScanLineEntry, restores its actual pending IR return, and copies both
mutable source roots back without changing State record order.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual root scan_line call/return joint.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules S6.Surface S6.Pilot S6.ScanLine
open RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem scan_call_joint (a : EntryInput) (normal : Joint.Normal scanLineFn scanLine ScanLineEntry) (c : Config)
    (slots : StateSlots) (bad : Binding) (s : LexState) (start finish available : Nat) (site : Site)
    (view : RootView a c source s count)
    (endSource : machineRead source.context source.loans "end" = .ok (Val.nat .size finish))
    (posSource : machineRead source.context source.loans "pos" = .ok (Val.nat .size start))
    (badSource : machineRead source.context source.loans "bad_col" = .ok (Val.nat .u32 1))
    (badWritable : source.readonly.contains "bad_col" = false)
    (bundle : StateBundle c "s@5117" slots) (stateInputs : Inputs c (s.values "s@5117"))
    (ready : ScanReady a c s start finish available)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (badDecl : bad.decl = ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩)
    (badRead : c.frame.read c.state "bad_col@6782" = .ok (u32 1))
    (endRead : c.frame.read c.state "$callArgument265" = .ok (u64 finish))
    (startRead : c.frame.read c.state "$callArgument266" = .ok (u64 start)) :
    ∃ (t : Config) (current : LexState) (cursor badCol code : Nat) (stopped : Config) (target : Binding),
      Hoare.CoreRules.Checked lexerS3 a (scanStatement site) c .normal [] t ∧ LiveFrame LaserFragment.fn_935 t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      Inputs t (current.values "s@5117" ++ [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]) ∧
      ScanData a s current start finish cursor badCol code ∧ TokenPrefix a t current.ntok ∧
      ScanReturned a (scanEntry a c slots bad start finish) s start finish available [u32 code] stopped ∧
      c.frame.binding "$callResult267" = .ok target ∧ t.state = stopped.state.setCell target.cell (u32 code) ∧
      ∃ final, ExprPath fullLayouts fullProgram (.call "scan_line" rootScanArgs) source (Val.nat .u32 code) final ∧
        ScanCaller a source final current badCol ∧ Joint.Entry.heap t final := by
  have live := view.ir.2.1
  have callersEmpty := view.ir.2.2.1
  have targetDecl : LaserFragment.fn_935.locals.find? (·.name == "$callResult267") =
      some ⟨"$callResult267",.int .w32 .unsigned .machine,"$callResult267"⟩ := rfl
  obtain ⟨target,targetBinding,targetType⟩ := Hoare.CoreRules.binding_of_decl live.shape targetDecl
  have targetBound := (live.bounds target (Hoare.CoreRules.binding_member targetBinding)).1
  have badBound := (live.bounds bad (Hoare.CoreRules.binding_member badBinding)).1
  let entry := scanEntry a c slots bad start finish
  have holds := bundle.holds stateInputs
  have entryReady : FrameReady LaserFragment.fn_934 entry :=
    scan_frame_ready a c slots bad s start finish live callersEmpty bundle holds badBinding badDecl badRead
  have entryBundle : StateBundle entry "s@1319" slots := scan_bundle a c slots bad start finish bundle entryReady
  have prepared : prepareCall lexerS3 c ["$callResult267"] "scan_line"
      [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
       .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] =
      .ok {entry with todo := .stmt LaserFragment.fn_934.body :: entry.todo} :=
    scan_call_prepared a c slots bad start finish live callersEmpty ready.1 ready.2.1 bundle
      badBinding badDecl endRead startRead
  obtain ⟨actual,stateRead,stateAgree⟩ := view.fields
  let sourceEntry := rootScanScope source a actual start finish
  have calleeInputs := scan_entry_inputs a c slots bad s start finish bundle holds entryReady badBinding badBound badRead
  have calleeReady : ScanReady a entry s start finish available := scan_ready_entry ready
  have contract : ScanLineEntry a entry sourceEntry :=
    root_scan_entry view stateRead stateAgree ready calleeInputs calleeReady view.heap
  let calleePost := fun (vs : List Value) (stopped : Config) => ScanReturned a entry s start finish available vs stopped ∧
    ∃ (result : Val) (middle : Scope), BodyPath fullLayouts fullProgram scanLine.body sourceEntry (.returned result) middle ∧
      Surface.returnValues result = .ok vs ∧ Schema.ContextOK middle.context ∧
      SharedStateAgree scanLineFn entry.frame stopped.state middle.context
  have summary : Triple lexerS3 a (fun d => d = entry) scanLineFn.body (returns calleePost) := by
    intro d same
    subst d
    obtain ⟨code,last,middle,checked,frame,callers,body,shared,returned,plain,fields⟩ :=
      scan_callee_spec normal a entry sourceEntry s start finish available entryReady calleeReady calleeInputs contract
        (root_scan_schema view.schema stateRead)
    have post := scan_returned_callers returned
    exact ⟨.returned,[u32 code],{last with callers := entry.callers},checked.count,checked.segment,
      ⟨post,Val.nat .u32 code,middle,body,rfl,plain,shared⟩,checked.safe,checked.immutable⟩
  let post : Assertion := fun t => ∃ (current : LexState) (cursor badCol code : Nat) (stopped : Config),
    LiveFrame LaserFragment.fn_935 t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
    Inputs t (current.values "s@5117" ++ [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]) ∧
    ScanData a s current start finish cursor badCol code ∧ TokenPrefix a t current.ntok ∧
    ScanReturned a entry s start finish available [u32 code] stopped ∧
    t.state = stopped.state.setCell target.cell (u32 code) ∧
    ∃ final, ExprPath fullLayouts fullProgram (.call "scan_line" rootScanArgs) source (Val.nat .u32 code) final ∧
      ScanCaller a source final current badCol ∧ Joint.Entry.heap t final
  obtain ⟨resumed,checked,result⟩ := checked_call_summary lexerS3 a c entry LaserFragment.fn_934
    ["$callResult267"] "scan_line"
    [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
     .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site
    (fun d => d = entry) calleePost post prepared summary rfl
    (Or.inl rfl) (Hoare.CoreRules.immutable_refl lexerS3 a _) (by
      intro vs stopped es rest returned pending values
      obtain ⟨returned,sourceResult,middle,sourceBody,sourceReturns,plain,shared⟩ := returned
      have keep := returned
      rcases returned with ⟨current,cursor,badCol,code,rfl,codeBound,calleeInputs,bounded,nref,line,base,
        cursorLo,cursorHi,seen,depth,ntok,emptyFlags,singleFlag,success,badLo,badHi,
        tokenPrefix,credit,source,tokens,pool,effect⟩
      have frame := effect.1
      have callerScope := effect.2.1
      have next : c.state.nextCell+455 ≤ stopped.state.nextCell := effect.2.2.1
      have fresh := effect.2.2.2.1
      have afterHolds := (entryBundle.after frame effect.2.2.1).holds calleeInputs.append.1
      have unique (cell : Nat) (member : cell ∈ slots.cells) : cell ≠ target.cell := by
        have stateCells : (stateBindings "s@5117" slots).map (·.cell) = slots.cells := rfl
        rw [← stateCells] at member
        obtain ⟨binding,inBindings,rfl⟩ := List.mem_map.mp member
        apply binding_cell_ne_of_name_ne live.distinct (bundle.lookup binding inBindings) targetBinding
        have names : (stateBindings "s@5117" slots).map (·.decl.name) = LexState.names "s@5117" := rfl
        have inNames : binding.decl.name ∈ LexState.names "s@5117" := by
          rw [← names]; exact List.mem_map.mpr ⟨binding,inBindings,rfl⟩
        simp only [LexState.names,List.mem_cons,List.not_mem_nil,or_false] at inNames
        rcases inNames with h|h|h|h|h|h|h|h <;> simp [h]
      have badUnique : bad.cell ≠ target.cell := binding_cell_ne_of_name_ne live.distinct
        badBinding targetBinding (by decide)
      let resumed : Config := ⟨stopped.state.setCell target.cell (u32 code),c.frame,c.todo,c.callers⟩
      have resumedHolds : slots.Holds resumed.state current := by
        simpa only [StateSlots.Holds,resumed,State.setCell,
          unique slots.ntok (by simp [StateSlots.cells]),unique slots.nref (by simp [StateSlots.cells]),
          unique slots.depth (by simp [StateSlots.cells]),unique slots.line (by simp [StateSlots.cells]),
          unique slots.base (by simp [StateSlots.cells]),unique slots.seen (by simp [StateSlots.cells]),
          unique slots.first (by simp [StateSlots.cells]),unique slots.second (by simp [StateSlots.cells]),↓reduceIte]
          using afterHolds
      have callerInputs := (bundle.after (t := resumed) rfl (by change c.state.nextCell ≤ stopped.state.nextCell; omega)).inputs resumedHolds
      have badLookup : (scanFrame a c slots bad).binding "bad_col@1360" =
          .ok ⟨⟨"bad_col@1360",.int .w32 .unsigned .machine,"bad_col@1360"⟩,bad.cell,bad.root⟩ := rfl
      have badHeld : stopped.state.cells bad.cell = some (u32 badCol) := by
        have read := calleeInputs ("bad_col@1360",u32 badCol) (by simp)
        simp only [frame,entry,scanEntry,scanCallee,Frame.read,badLookup,Bind.bind,Except.bind] at read
        cases held : stopped.state.cells bad.cell with
        | none => simp [held,Option.toExcept] at read
        | some value => simpa [held,Option.toExcept] using read
      have badResult : resumed.frame.read resumed.state "bad_col@6782" = .ok (u32 badCol) := by
        simp [resumed,Frame.read,badBinding,State.setCell,badUnique,badHeld,Option.toExcept,
          Bind.bind,Except.bind,Pure.pure,Except.pure]
      have resultRead : resumed.frame.read resumed.state "$callResult267" = .ok (u32 code) :=
        Hoare.CoreRules.read_setCell_same targetBinding
      have afterInputs : Inputs resumed (current.values "s@5117" ++
          [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]) := by
        apply callerInputs.join
        intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl
        · exact resultRead
        · exact badResult
      have assigned : assignValues c.frame stopped.state ["$callResult267"] [u32 code] = .ok resumed.state := by
        simp [assignValues,Frame.write,targetBinding,targetType,Ty.accepts,u32,BEq.beq,instBEqWidth.beq,
          resumed,Bind.bind,Except.bind,Pure.pure,Except.pure]
      have returned : returnValues {stopped with todo := rest} [u32 code] = .ok (.next resumed) := by
        have arity : ([u32 code] : List Value).length = stopped.frame.results.length := by rw [frame]; rfl
        have typed : (stopped.frame.results.zip [u32 code]).all (fun (ty,v) => ty.accepts v) = true := by rw [frame]; rfl
        have rule := return_frame stopped.frame (⟨c.frame,c.todo,["$callResult267"]⟩ : Caller) c.callers
          stopped.state resumed.state rest [u32 code] arity typed assigned
        simpa only [callerScope,entry,scanEntry,scanCallee] using rule
      have stepReturn : step lexerS3 stopped = .next resumed := by
        have rule := step_return lexerS3 {stopped with todo := rest} es [u32 code] (.next resumed) values returned
        simpa only [← pending] using rule
      have afterLive : LiveFrame LaserFragment.fn_935 resumed := by
        apply live.after (t := resumed) rfl rfl (by change c.state.nextCell ≤ stopped.state.nextCell; omega)
        intro cell lower
        change stopped.state.nextCell ≤ cell at lower
        simp only [resumed,State.setCell,show cell ≠ target.cell from by omega,↓reduceIte]
        exact fresh cell lower
      have sourceValue := u32_result_value scan_result_shape sourceBody sourceReturns
      subst sourceResult
      have fields := Schema.state_from_inouts plain shared.2.2 (current := current) (by
        intro name value member
        rw [←frame]
        exact calleeInputs (name,value) (List.mem_append_left _ member))
      have column := scan_bad_source plain shared.2.2 (bad := badCol) (by
        rw [←frame]
        exact calleeInputs ("bad_col@1360",u32 badCol) (by simp))
      obtain ⟨final,sourceCall,sourceCaller,heapSame⟩ := scan_source_copy view endSource posSource badSource badWritable
        stateRead sourceBody plain fields column
      have heap : Joint.Entry.heap resumed final :=
        ⟨shared.1.trans (congrArg State.mem heapSame).symm,shared.2.1.trans (congrArg State.initialized heapSame).symm⟩
      exact ⟨resumed,stepReturn,Or.inl rfl,Hoare.CoreRules.immutable_refl lexerS3 a _,rfl,rfl,
        current,cursor,badCol,code,stopped,afterLive,rfl,rfl,afterInputs,
        ⟨codeBound,bounded,nref,line,base,cursorLo,cursorHi,seen,depth,ntok,emptyFlags,singleFlag,success,badLo,badHi⟩,
        tokenPrefix,keep,rfl,final,sourceCall,sourceCaller,heap⟩)
  obtain ⟨current,cursor,badCol,code,stopped,liveAfter,frame,callers,inputs,data,tokenPrefix,returned,state,sourcePost⟩ := result
  exact ⟨resumed,current,cursor,badCol,code,stopped,target,checked,liveAfter,frame,callers,inputs,data,tokenPrefix,returned,targetBinding,state,sourcePost⟩


#print axioms scan_call_joint
end S6.LexSpans
