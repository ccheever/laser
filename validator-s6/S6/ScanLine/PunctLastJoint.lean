import S6.ScanLine.PunctAdvance

/-!
[inferred] Checked cursor advance and the paired depth stage compose through
one common source prefix and the actual punctuation continuation.
-- @ref LLP 0002.003.001#8-the-s6-pilot — punctuation progress and State join.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot
open ScanSplit.IdentPunct
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000

theorem punctuation_tail_shape : punctuation.drop 2 = punctAdvanceSource::punctDepthSource := rfl

private theorem keep_add : ∀ name ∈ identifierKeep, name ∈ postRO++["s@1319.depth","kind@1773"] := by
  intro name member
  rcases List.mem_append.mp (identifier_keep_assign name member) with original | depth
  · exact List.mem_append_left _ original
  · exact List.mem_append_right _ (List.mem_append_left ["kind@1773"] depth)

private theorem keep_post : ∀ name ∈ postRO, name ∈ identifierKeep := by
  intro name member
  rcases List.mem_append.mp member with state | other
  · exact List.mem_append_left _ (List.mem_filter.mp state).1
  · exact List.mem_append_right _ other

theorem punct_last_joint (a : EntryInput) (c : Config) (s : Scope) (state : LexState)
    (bad cursor finish code : Nat) (byte : BitVec 8)
    (live : LiveFrame scanLineFn c) (src : Source a c) (header : CursorScope a s cursor finish)
    (fields : FieldsAgree s.context state) (badRead : s.context.read "bad_col" = .ok (Val.nat .u32 bad))
    (byteRead : machineRead s.context s.loans "c" = .ok (Val.nat .u8 byte.toNat))
    (kindRead : machineRead s.context s.loans "kind" = .ok (Val.nat .u32 code))
    (shared : SharedStateAgree scanLineFn c.frame c.state s.context)
    (stateInput : Inputs c (state.values "s@1319" ++ [("bad_col@1360",u32 bad)]))
    (known : Inputs c [("c@1484",.bits .w8 byte),("i@1393",u64 cursor),("kind@1773",u32 code)])
    (bound : finish ≤ a.n) (nextBound : cursor+punctStep code ≤ finish) (codeBound : code ≤ 41)
    (room : state.depth+1 ≤ 16777214) :
    ∃ t, Checked lexerS3 a punctLast c .normal [] t ∧ t.frame = c.frame ∧ t.callers = c.callers ∧
      Prefix fullLayouts fullProgram (punctuation.drop 2) s .normal
        (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth) ∧
      FieldsAgree (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth).context
        {state with depth := closed byte (opened byte state.depth)} ∧
      CursorScope a (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth) (cursor+punctStep code) finish ∧
      SharedStateAgree scanLineFn c.frame t.state (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth).context ∧
      LocalEffect ["i","s"] s (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth) ∧
      LiveFrame scanLineFn t ∧ Source a t ∧
      Inputs t (({state with depth := closed byte (opened byte state.depth)}).values "s@1319" ++ [("bad_col@1360",u32 bad)]) ∧
      Inputs t [("i@1393",u64 (cursor+punctStep code)),("kind@1773",u32 code)] ∧
      t.frame.read t.state "begin@1610" = c.frame.read c.state "begin@1610" ∧
      t.frame.read t.state "end@1289" = c.frame.read c.state "end@1289" := by
  let initial := {c with todo := .stmt punctLast::c.todo}
  let prepStart := {c with todo := .stmt punctAdvancePrep::.stmt punctAdvanceTail::c.todo}
  have first : step lexerS3 initial = .next prepStart := rfl
  have prefixPath := CoreRules.ReadPath.todoStep lexerS3 a identifierKeep initial first
  have prepInput : Inputs prepStart [("i@1393",u64 cursor),("kind@1773",u32 code)] := by
    intro nv member
    exact known nv (List.mem_cons_of_mem _ member)
  obtain ⟨prepEnv,prepRun,prepHas⟩ := punct_advance_prep_exec cursor code codeBound
  have prepRun := (exec_protect extra Scan.scanKeep scanLineFn.locals CoreRules.Symbolic.noLengths punctAdvancePrep
    (by simp [Avoids,extra,punctAdvancePrep_shape]) _).trans prepRun
  obtain ⟨m,prepPath,mLive,mTodo,mAgree⟩ := finite_scalar_stage (c := prepStart) (Split.live_todo live _) rfl prepInput prepRun
  have prefixPath := prefixPath.trans (read_path_restrict prepPath identifier_keep_prefix)
  let addStart := {m with todo := .stmt punctAdd::.stmt punctDepth::c.todo}
  have splitAdd : step lexerS3 m = .next addStart := by rw [←Split.restore_todo mTodo]; rfl
  have prefixPath := prefixPath.trans (CoreRules.ReadPath.todoStep lexerS3 a identifierKeep m splitAdd)
  have addInput : Inputs addStart [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 (punctStep code))] := by
    intro nv member
    exact (inputs_of_agrees mAgree prepHas) nv (List.mem_append_left [("kind@1773",u32 code)] member)
  have hn := header.view.maxInput
  have safe := CoreRules.safe_size_add cursor (punctStep code) (by omega)
  obtain ⟨addEnv,addRun,addHas⟩ := punct_add_exec cursor (punctStep code) safe
  obtain ⟨r,addPath,rLive,rTodo,rAgree⟩ := finite_scalar_stage (c := addStart) (Split.live_todo mLive _) rfl addInput addRun
  have prefixPath := prefixPath.trans (read_path_restrict addPath keep_add)
  have data := prefixPath
  obtain ⟨_,_,_,_,rFrame,_,rEffect⟩ := data
  have sourceAdvance := punct_advance_source header kindRead codeBound (by change cursor+punctStep code ≤ 9007199254740991; omega)
  have sourceEffect : LocalEffect ["i"] s (punctAdvanceFinal s cursor code) := LocalEffect.put (by simp)
  have rHeader : CursorScope a (punctAdvanceFinal s cursor code) (cursor+punctStep code) finish := header.put_cursor _
  have rFields := fields_local fields sourceEffect (by simp)
  have rBad := (sourceEffect.reads "bad_col" (by simp)).trans badRead
  have rByte := (sourceEffect.machineRead (by simp : "c" ∉ ["i"])).trans byteRead
  have rShared : SharedStateAgree scanLineFn r.frame r.state (punctAdvanceFinal s cursor code).context := by
    rw [rFrame]
    exact read_path_shared prefixPath identifier_keep_scan (sourceEffect.shared_scan (by simp) (by simp) shared)
  have rInput := read_path_inputs prefixPath stateInput (fun nv member => identifier_keep_scan nv.1 (state_bundle_kept nv member))
  have rByteInput : Inputs r [("c@1484",.bits .w8 byte)] := by
    have old : Inputs initial [("c@1484",.bits .w8 byte)] := by intro nv member; exact known nv (List.mem_append_left _ member)
    exact read_path_inputs prefixPath old (by intro nv member; cases List.mem_singleton.mp member; simp [identifierKeep,extra])
  let depthBase := {r with todo := c.todo}
  obtain ⟨t,depthChecked,tFrame,tCallers,tEffect,depthSource,tFields,tHeader,tShared,depthEffect,tLive,tSrc,tInput⟩ :=
    punct_depth_joint a depthBase (punctAdvanceFinal s cursor code) state bad (cursor+punctStep code) finish byte
      (Split.live_todo rLive _) (by have source := read_path_source (c := initial) (t := r) prefixPath src; exact source) rHeader rFields rByte rBad rShared rInput rByteInput room
  have depthPath : CoreRules.ReadPath lexerS3 a depthKeep r t := by
    have path := CoreRules.Checked.readPath depthChecked tFrame tEffect
    change CoreRules.ReadPath lexerS3 a depthKeep {r with todo := .stmt punctDepth::c.todo} t at path
    rwa [Split.restore_todo rTodo] at path
  have whole := (read_path_restrict prefixPath keep_post).trans
    (read_path_restrict depthPath (fun _ member => List.mem_append_left _ member))
  have tTodo : t.todo = c.todo := by cases depthChecked.segment <;> assumption
  have source : Prefix fullLayouts fullProgram (punctuation.drop 2) s .normal
      (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth) := by
    rw [punctuation_tail_shape]
    exact sourceAdvance.append depthSource
  have beforeDepth : Inputs r [("i@1393",u64 (cursor+punctStep code)),("kind@1773",u32 code)] := by
    intro nv member
    rcases List.mem_cons.mp member with rfl | member
    · exact rAgree _ _ (addHas ("i@1393",u64 (cursor+punctStep code)) (by simp))
    · cases List.mem_singleton.mp member
      have kept : Inputs addStart [("kind@1773",u32 code)] := inputs_of_agrees mAgree
        (by intro nv member; exact prepHas nv (List.mem_append_right [("$compoundPlace381",u64 cursor),("$assignmentRhs385",u64 (punctStep code))] member))
      have kept := read_path_inputs addPath kept (by intro nv member; cases List.mem_singleton.mp member; simp)
      exact kept _ (by simp)
  have afterDepth := read_path_inputs depthPath beforeDepth
    (by
      intro nv member
      rcases List.mem_cons.mp member with rfl | member
      · simp [depthKeep]
      · cases List.mem_singleton.mp member
        simp [depthKeep])
  have tShared : SharedStateAgree scanLineFn c.frame t.state (punctDepthFinal (punctAdvanceFinal s cursor code) byte state.depth).context := by
    simpa only [depthBase,rFrame] using tShared
  refine ⟨t,alloc_checked_normal (read_path_alloc whole (fun _ member => member)) tTodo,
    tFrame.trans rFrame,tCallers.trans (by obtain ⟨_,_,_,_,_,callers,_⟩ := prefixPath; exact callers),
    source,tFields,tHeader,tShared,?_,tLive,tSrc,tInput,afterDepth,?_,?_⟩
  · exact (sourceEffect.widen (by intro n member; cases List.mem_singleton.mp member; simp)).trans
      (depthEffect.widen (by intro n member; cases List.mem_singleton.mp member; simp))

  · obtain ⟨_,_,_,_,frame,_,effect⟩ := whole
    rw [frame]
    exact effect.1.2.2.2.2.2 "begin@1610" (by simp [postRO,extra])

  · obtain ⟨_,_,_,_,frame,_,effect⟩ := whole
    rw [frame]
    exact effect.1.2.2.2.2.2 "end@1289" (by simp [postRO,Scan.scanKeep,Scan.scanReadonly])

#print axioms punct_last_joint
end S6.ScanLine
