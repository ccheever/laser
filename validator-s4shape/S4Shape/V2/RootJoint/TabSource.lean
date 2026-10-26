import S4Shape.V2.RootJoint.VariantStages

-- @ref LLP 0002.003#118-s4-the-route — retain the frozen tab path's local effect and reads for the one joint replay.
namespace S4Shape.V2.RootJoint.Indentation
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare Hoare.CoreRules Hoare.CoreRules.Symbolic
open RootMemory RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem tab_source (a : EntryInput) (c : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (flat : s.depth = 0) (tab : l.tab = true) :
    ∃ t, Path a c t ∧ ScannedReady a t l (reset s) l.header.count savedDepth 1 1 ∧
      t.frame = c.frame ∧ t.callers = c.callers ∧
      CoreRules.LocalEffect c.frame tabProtected c.state t.state ∧
      Agrees t.frame t.state (tabScannedEnv s l.header.count (l.pos-s.base)) := by
  rcases ready with ⟨facts,current,nref,line,base,depth,depthBound,stack,ledger,snapshot,reads,todo⟩
  rcases current with ⟨buffers,live,callers,bounded,stateInputs,tokens,refusals⟩
  rcases facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,nonspace,
    noncomment,lineInputs⟩
  have envInputs : Inputs c (tabEnv s l.header.count (l.pos-s.base)) := by
    intro nv member
    simp only [tabEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl | rfl | rfl) | member
    · simpa only [tab] using lineInputs ("tab@5805",.bool l.tab) (by simp)
    · exact stateInputs ("count@5214",u64 l.header.count) (by simp)
    · exact reads ("indent@6095",u64 (l.pos-s.base)) (by simp)
    · exact reads ("refusal@6753",u32 0) (by simp)
    · exact stateInputs nv (List.mem_append_left _ member)
  have shape : c.todo = .stmt (.seq indentationAndSeen (.seq classificationReset
      (.seq (.seq IndentScan.scanConditional recovery) RootSplit.advance))) :: marker l.header.s.base a.n := by
    rw [todo,after_snapshot_shape]
    rfl
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ tabProtected := by
    simp [LaserFragment.fn_935,paramNames,tabProtected]
  obtain ⟨t,path,afterTodo,frame,afterCallers,effect,agree⟩ := stages_path a c
    indentationAndSeen classificationReset IndentScan.scanConditional recovery RootSplit.advance
    (marker l.header.s.base a.n) live shape (agrees_of_inputs envInputs) protectedNames
    (tab_indent_exec s l.header.count (l.pos-s.base) flat)
    (tab_flags_exec s l.header.count (l.pos-s.base))
    (tab_scan_exec s l.header.count (l.pos-s.base))
  have newStateInputs : Inputs t ((reset s).values "s@5117") := by
    apply inputs_of_agrees agree
    simp [reset,tabScannedEnv,tabFlagsEnv,tabIndentEnv,tabEnv,LexState.values,
      Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have newScalarInputs : Inputs t [("refusal@6753",u32 1),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agree
    simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,tabEnv,Hoare.CoreRules.Symbolic.read,Option.toExcept]
  have oldState : Inputs t [("count@5214",u64 l.header.count),
      ("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] :=
    local_inputs effect frame stateInputs.append.2 (by simp [tabProtected])
  have newLineInputs := local_inputs effect frame lineInputs (by simp [tabProtected])
  have newFacts : LineFacts a t l := by
    exact ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,
      by simpa only [effect.2.1] using nonspace,
      by simpa only [effect.2.1] using noncomment,newLineInputs⟩
  have newBounded : (reset s).Bounded a := by
    rcases bounded with ⟨ht,hr,hd,hl,hb,hs,hf,hsecond⟩
    exact ⟨ht,hr,hd,hl,hb,Nat.zero_le _,Nat.zero_le _,Nat.zero_le _⟩
  have newCurrent : Current a t (reset s) l.header.count := by
    refine ⟨?_,Split.live_after live path.effect,afterCallers.trans callers,newBounded,
      newStateInputs.join oldState,?_,?_⟩
    · exact ⟨context_of_same_bytes buffers.1 frame effect.2.1 effect.2.2.1,
        by simpa only [frame] using buffers.2⟩
    · exact tokenPrefix_of_same_bytes tokens effect.2.1 effect.2.2.1
    · simpa only [reset,RefusalPrefix,Initialized,effect.2.1,effect.2.2.1] using refusals
  have memLevels (b : Addr) : levelIndent t b = levelIndent c b := by
    funext i
    simp only [levelIndent,effect.2.1]
  have newStack : IndentStack a t a.scratch l.header.count l.pos := by
    rcases stack with ⟨hc,hm,hb,hp,hz,hs,hpaid,htriangle⟩
    refine ⟨hc,hm,by omega,?_,?_,?_,?_,?_⟩
    · simpa only [LevelPrefix,Initialized,effect.2.2.1] using hp
    · simpa only [levelIndent,effect.2.1] using hz
    · simpa only [levelIndent,effect.2.1] using hs
    · simpa only [memLevels] using (show
        ((List.range l.header.count).map (levelIndent c a.scratch)).sum ≤ l.pos from by omega)
    · omega
  have newSaved : SavedSnapshot a t l.header.count savedDepth (reset s).base := by
    rcases snapshot with ⟨savedStack,savedBound,savedInputs⟩
    refine ⟨?_,savedBound,local_inputs effect frame savedInputs (by simp [tabProtected])⟩
    simpa only [reset,IndentStack,memLevels,levelIndent,LevelPrefix,Initialized,effect.2.1,effect.2.2.1]
      using savedStack
  have capacity : 2*a.n+1 ≤ a.tokenCapacity := ledger.1.2.2.2.2
  have balance := balances_unchanged a s l.header.count l.pos ledger (by omega)
  have continuations := continuation_ledgers a l s (reset s) l.header.count l.header.count
    savedDepth balance base finishNext nextBound posFinish rfl rfl (by simp [reset])
    (Nat.zero_le _) (by intro _; exact depth) depth capacity
  have scanned : ScannedReady a t l (reset s) l.header.count savedDepth 1 1 := by
    refine ⟨newFacts,newCurrent,nref,line,base,newStack,newSaved,depthBound,by omega,
      by omega,by omega,Nat.zero_le _,?_,?_,?_,?_,?_,newScalarInputs,afterTodo⟩
    · simp only [reset]; omega
    · intro _; exact ⟨depth,rfl,rfl⟩
    · intro h; omega
    · intro _; exact continuations.2.1
    · exact ⟨by have := ledger.1.2.2.2.1; simpa [reset] using
        (show s.ntok+0 ≤ 2*a.n+1 from by omega),capacity⟩
  exact ⟨t,path,scanned,frame,afterCallers,effect,agree⟩

#print axioms tab_source
end S4Shape.V2.RootJoint.Indentation
