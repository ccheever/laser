import S4Shape.V2.Prep.RootIndentFinishCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the actual indentation branch using its S3 execution and resource boundary.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_equal_step_covered (a : EntryInput) (scan : scan_line_contract a) (c : Config) (l : Line)
    (s : LexState) (pre : RootPre a entry) (source : RootSourceAt entry c) (savedDepth : Nat) (ready : SnapshotReady a c l s savedDepth)
    (flat : s.depth = 0) (tab : l.tab = false)
    (equal : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base) :
    ∃ t after code badCol, Path a c t ∧ ScannedReady a t l after l.header.count savedDepth code badCol ∧ RootCoveredPath a entry c t := by
  rcases ready with ⟨facts,current,nref,line,base,depth,depthBound,stack,ledger,snapshot,reads,todo⟩
  rcases current with ⟨buffers,live,callers,bounded,stateInputs,tokens,refusals⟩
  have envInputs : Inputs c (equalEnv s l.header.count (l.pos-s.base) l.finish l.pos) := by
    intro nv member
    simp only [equalEnv,nestedEnv,List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with (rfl | rfl) | (rfl | rfl | rfl | rfl) | member
    · simpa only [tab] using facts.2.2.2.2.2.2.2.2.2 ("tab@5805",.bool l.tab) (by simp)
    · exact reads ("indent@6095",u64 (l.pos-s.base)) (by simp)
    · exact stateInputs ("count@5214",u64 l.header.count) (by simp)
    · exact facts.2.2.2.2.2.2.2.2.2 ("end@5725",u64 l.finish) (by simp)
    · exact facts.2.2.2.2.2.2.2.2.2 ("pos@5780",u64 l.pos) (by simp)
    · exact reads ("refusal@6753",u32 0) (by simp)
    · exact stateInputs nv (List.mem_append_left _ member)
  have indent64 : l.pos-s.base < 2^64 := by
    have inputBound : a.n ≤ 16777214 := buffers.1.1.1
    have posFinish := facts.2.2.2.1
    have finishNext := facts.2.2.2.2.1
    have nextBound := facts.2.2.2.2.2.1
    omega
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ tabProtected := by
    simp [LaserFragment.fn_935,paramNames,tabProtected]
  obtain ⟨middle,path,middleTodo,frame,afterCallers,readEffect,agree⟩ := scan_prefix_read_path a c
    (marker l.header.s.base a.n) live todo (agrees_of_inputs envInputs) protectedNames
    levelLengths (topFetch l.header.count (l.pos-s.base)) (level_lengths_sound buffers)
    (top_fetch_sound a c l.header.count s.base (l.pos-s.base) buffers stack equal)
    (equal_indent_exec s l.header.count (l.pos-s.base) l.finish l.pos flat stack.1 stack.2.1 indent64)
    (equal_flags_exec s l.header.count (l.pos-s.base) l.finish l.pos)
    (equal_prep_exec s l.header.count (l.pos-s.base) l.finish l.pos)
    (equal_condition s l.header.count (l.pos-s.base) l.finish l.pos)
    (equal_arguments_exec s l.header.count (l.pos-s.base) l.finish l.pos)
  have memory : middle.state.mem = c.state.mem := readEffect.1.2.1
  have initialized : middle.state.initialized = c.state.initialized := readEffect.1.2.2.1
  have resetInputs : Inputs middle ((reset s).values "s@5117") := by
    apply inputs_of_agrees agree
    simp [reset,equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,equalEnv,nestedEnv,LexState.values,
      CoreRules.Symbolic.read,Option.toExcept]
  have arguments : Inputs middle [("$callArgument265",u64 l.finish),("$callArgument266",u64 l.pos),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agree
    simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,equalEnv,nestedEnv,CoreRules.Symbolic.read,Option.toExcept]
  have constants : Inputs middle [("count@5214",u64 l.header.count),("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity)] :=
    read_inputs readEffect frame stateInputs.append.2 (by simp [tabProtected])
  have newBounded : (reset s).Bounded a := by
    rcases bounded with ⟨ht,hr,hd,hl,hb,hs,hf,hsecond⟩
    exact ⟨ht,hr,hd,hl,hb,Nat.zero_le _,Nat.zero_le _,Nat.zero_le _⟩
  have newCurrent : Current a middle (reset s) l.header.count := by
    exact ⟨⟨context_of_same_bytes buffers.1 frame memory initialized,
        by simpa only [frame] using buffers.2⟩,
      Split.live_after live path.effect,afterCallers.trans callers,newBounded,resetInputs.join constants,
      tokenPrefix_of_same_bytes tokens memory initialized,
      by simpa only [reset,RefusalPrefix,Initialized,memory,initialized] using refusals⟩
  rcases facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,nonspace,noncomment,lineInputs⟩
  have newFacts : LineFacts a middle l :=
    ⟨header,inside,basePos,posFinish,finishNext,nextBound,advance,
      by simpa only [memory] using nonspace,
      by simpa only [memory] using noncomment,
      read_inputs readEffect frame lineInputs (by simp [tabProtected])⟩
  have memLevels (b : Addr) : levelIndent middle b = levelIndent c b := by
    funext i; simp only [levelIndent,memory]
  have newStack : IndentStack a middle a.scratch l.header.count l.pos := by
    rcases stack with ⟨hc,hm,hb,hp,hz,hs,hpaid,htriangle⟩
    refine ⟨hc,hm,by omega,?_,?_,?_,?_,by omega⟩
    · simpa only [LevelPrefix,Initialized,initialized] using hp
    · simpa only [memLevels] using hz
    · simpa only [memLevels] using hs
    · simpa only [memLevels] using (show ((List.range l.header.count).map (levelIndent c a.scratch)).sum ≤ l.pos from by omega)
  have newSnapshot : SavedSnapshot a middle l.header.count savedDepth (reset s).base := by
    rcases snapshot with ⟨savedStack,savedBound,savedInputs⟩
    refine ⟨?_,savedBound,read_inputs readEffect frame savedInputs (by simp [tabProtected])⟩
    simpa only [reset,IndentStack,memLevels,levelIndent,LevelPrefix,Initialized,memory,initialized] using savedStack
  have balance : Balances (reset s) l.header.count l.header.count l.pos := by
    have old := balances_unchanged a s l.header.count l.pos ledger (by omega)
    exact ⟨old.live,old.reserve,old.restored⟩
  let caller := {middle with todo := recoveryTasks l.header.s.base a.n}
  have callerCurrent : Current a caller (reset s) l.header.count :=
    ⟨newCurrent.1,Split.live_todo newCurrent.2.1 _,newCurrent.2.2⟩
  have boundary : ScanBoundary a caller l (reset s) l.header.count savedDepth :=
    ⟨newFacts,callerCurrent,nref,line,base,depth,depthBound,newStack,newSnapshot,balance,rfl,rfl,rfl,arguments⟩
  have prefixCov : RootCoveredPath a entry c middle := root_covered_of_no_allocation path readEffect.1.1
  have start : {caller with todo := .stmt (scanTail scanSite) :: caller.todo} = middle := by
    exact Split.restore_todo middleTodo
  obtain ⟨t,after,code,badCol,checked,tailPath,scanned,tailCov⟩ := root_scan_tail_covered a scan caller l (reset s) scanSite pre
    (by rw [start]; exact source.after prefixCov) l.header.count savedDepth boundary rfl
  exact ⟨t,after,code,badCol,path.trans (by simpa only [start] using tailPath),scanned,
    prefixCov.trans (by simpa only [start] using tailCov)⟩


#print axioms root_equal_step_covered
end S4Shape.Callee
