import Validator.Showcase.LexerCore.RootIndentScan.ScanInputs
import Validator.Showcase.LexerCore.Rules.Calls
import Validator.Showcase.FragmentV1Machine

/-!
[inferred] Apply only the allowed unchanged scan summary, then execute its
actual return and copy the result to the frozen caller destination.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite scan call and caller resumption.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
open Hoare Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

def scanEntry (a : EntryInput) (c : Config) (slots : StateSlots) (bad : Binding) (start finish : Nat) : Config :=
  {scanCallee a c slots bad start finish with todo := []}

def scanStatement (site : Site) : Stmt := .call ["$callResult267"] "scan_line"
  [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
   .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site

def ScanData (a : EntryInput) (initial current : LexState) (start finish cursor col code : Nat) : Prop :=
  (code = 0 ∨ (3 ≤ code ∧ code ≤ 7)) ∧ current.Bounded a ∧
  current.nref = initial.nref ∧ current.line = initial.line ∧ current.base = initial.base ∧
  start ≤ cursor ∧ cursor ≤ finish ∧ current.seen ≤ cursor-start ∧
  current.depth ≤ initial.depth+(cursor-start) ∧
  current.ntok = initial.ntok+(if initial.nref = 0 then current.seen else 0) ∧
  (current.seen = 0 → current.depth = initial.depth ∧ current.first = 0 ∧ current.second = 0) ∧
  (current.seen = 1 → current.second = 0) ∧ (code = 0 → 1 ≤ current.seen) ∧
  1 ≤ col ∧ col ≤ finish-initial.base+1

 theorem scan_call_checked (a : EntryInput) (scan : scan_line_contract a) (c : Config)
    (slots : StateSlots) (bad : Binding) (s : LexState) (start finish available : Nat) (site : Site)
    (live : LiveFrame LaserFragment.fn_935 c) (callersEmpty : c.callers = [])
    (bundle : StateBundle c "s@5117" slots) (stateInputs : Inputs c (s.values "s@5117"))
    (ready : ScanReady a c s start finish available)
    (badBinding : c.frame.binding "bad_col@6782" = .ok bad)
    (badDecl : bad.decl = ⟨"bad_col@6782",.int .w32 .unsigned .machine,"bad_col@6782"⟩)
    (badRead : c.frame.read c.state "bad_col@6782" = .ok (u32 1))
    (endRead : c.frame.read c.state "$callArgument265" = .ok (u64 finish))
    (startRead : c.frame.read c.state "$callArgument266" = .ok (u64 start)) :
    ∃ (t : Config) (current : LexState) (cursor badCol code : Nat) (stopped : Config) (target : Binding),
      Checked lexerS3 a (scanStatement site) c .normal [] t ∧ LiveFrame LaserFragment.fn_935 t ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      Inputs t (current.values "s@5117" ++ [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]) ∧
      ScanData a s current start finish cursor badCol code ∧ TokenPrefix a t current.ntok ∧
      ScanReturned a (scanEntry a c slots bad start finish) s start finish available [u32 code] stopped ∧
      c.frame.binding "$callResult267" = .ok target ∧ t.state = stopped.state.setCell target.cell (u32 code) := by
  have targetDecl : LaserFragment.fn_935.locals.find? (·.name == "$callResult267") =
      some ⟨"$callResult267",.int .w32 .unsigned .machine,"$callResult267"⟩ := rfl
  obtain ⟨target,targetBinding,targetType⟩ := binding_of_decl live.shape targetDecl
  have targetBound := (live.bounds target (binding_member targetBinding)).1
  have badBound := (live.bounds bad (binding_member badBinding)).1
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
  let post : Assertion := fun t => ∃ (current : LexState) (cursor badCol code : Nat) (stopped : Config),
    LiveFrame LaserFragment.fn_935 t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
    Inputs t (current.values "s@5117" ++ [("$callResult267",u32 code),("bad_col@6782",u32 badCol)]) ∧
    ScanData a s current start finish cursor badCol code ∧ TokenPrefix a t current.ntok ∧
    ScanReturned a entry s start finish available [u32 code] stopped ∧
    t.state = stopped.state.setCell target.cell (u32 code)
  obtain ⟨resumed,checked,result⟩ := checked_call_summary lexerS3 a c entry LaserFragment.fn_934
    ["$callResult267"] "scan_line"
    [.buffer "b",.value (.local "$callArgument265"),.value (.local "$callArgument266"),
     .inout (LexState.names "s@5117"),.buffer "toks",.inout ["bad_col@6782"]] site
    (fun d => d.frame.function = "scan_line" ∧ Entry LaserFragment.fn_934 entry d ∧
      ScanReady a d s start finish available ∧ Inputs d (s.values "s@1319" ++
        [("start@1300",u64 start),("end@1289",u64 finish),("bad_col@1360",u32 1)]))
    (ScanReturned a entry s start finish available) post prepared
    (scan entry s start finish available LaserFragment.fn_934 scan_lookup)
    ⟨rfl,⟨rfl,entryReady⟩,scan_ready_entry ready,
      scan_entry_inputs a c slots bad s start finish bundle holds entryReady badBinding badBound badRead⟩
    (Or.inl rfl) (immutable_refl lexerS3 a _) (by
      intro vs stopped es rest returned pending values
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
        read_setCell_same targetBinding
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
      exact ⟨resumed,stepReturn,Or.inl rfl,immutable_refl lexerS3 a _,rfl,rfl,
        current,cursor,badCol,code,stopped,afterLive,rfl,rfl,afterInputs,
        ⟨codeBound,bounded,nref,line,base,cursorLo,cursorHi,seen,depth,ntok,emptyFlags,singleFlag,success,badLo,badHi⟩,
        tokenPrefix,keep,rfl⟩)
  obtain ⟨current,cursor,badCol,code,stopped,liveAfter,frame,callers,inputs,data,tokenPrefix,returned,state⟩ := result
  exact ⟨resumed,current,cursor,badCol,code,stopped,target,checked,liveAfter,frame,callers,inputs,data,tokenPrefix,returned,targetBinding,state⟩

#print axioms scan_call_checked
end Validator.Showcase.FragmentV1.Lexer.RootSplit.IndentScan
