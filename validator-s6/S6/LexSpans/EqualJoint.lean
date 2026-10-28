import S6.LexSpans.TopSource
import Validator.Showcase.LexerCore.RootIndentScan.EqualStep

/-!
[inferred] Equal indentation checks the actual initialized top twice, leaves
the Level stack unchanged, clears State fields, and composes the real scan.
-- @ref LLP 0002.003.001#8-the-s6-pilot — equal-indentation root source/IR path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem equal_source_joint (a : EntryInput) (normal : Joint.Normal scanLineFn scanLine ScanLineEntry) (c : Config) (l : Line)
    (s : LexState) (savedDepth : Nat) (ready : SnapshotReady a c l s savedDepth)
    (source : BeforeIndent a c scope l s savedDepth) (flat : s.depth = 0) (tab : l.tab = false)
    (equal : levelIndent c a.scratch (l.header.count-1) = l.pos-s.base) :
    ∃ t after code badCol final, Path a c t ∧ ScannedReady a t l after l.header.count savedDepth code badCol ∧
      LineSource a t final l after l.header.count savedDepth code badCol ∧
      ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final := by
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
      Symbolic.read,Option.toExcept]
  have arguments : Inputs middle [("$callArgument265",u64 l.finish),("$callArgument266",u64 l.pos),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agree
    simp [equalArgsEnv,equalPrepEnv,equalFlagsEnv,equalIndentEnv,equalEnv,nestedEnv,Symbolic.read,Option.toExcept]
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
  have consumed : Inputs middle [("consumed@5293",u64 a.n)] :=
    read_inputs readEffect frame source.view.irConsumed (by simp [tabProtected])
  have heap : Joint.Entry.heap middle (badScope scope) :=
    ⟨memory.trans source.view.heap.1,initialized.trans source.view.heap.2⟩
  have sourceM := source.bind_bad.clear newCurrent consumed heap
  obtain ⟨t,after,code,badCol,final,checked,tailPath,scanned,finalSource,sourceScan⟩ :=
    scan_line_source_joint normal boundary (sourceM.with_todo (todo := caller.todo)) rfl
  have start : {caller with todo := .stmt (scanTail scanSite) :: caller.todo} = middle := by
    dsimp [caller]
    exact Split.restore_todo middleTodo
  have indentation := equal_indentation_source source.bind_bad stack flat tab equal indent64
  have scanTest : ExprPath fullLayouts fullProgram scanSourceCondition (clearScope (badScope scope))
      (.bool true) (clearScope (badScope scope)) :=
    nat_eq (ExprPath.var sourceM.refusal) (ExprPath.num (k := .u32) (n := 0) (by decide)) (by decide) (by decide)
  have sourceFinish : ScanLine.Prefix fullLayouts fullProgram finishSource (badScope scope) .normal final :=
    (clear_source_path source.bind_bad.view.fields source.bind_bad.view.writableState).append
      (ScanLine.Prefix.branch scanTest (by simpa only [ite_true,List.append_nil] using sourceScan))
  have body : ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final :=
    bind_bad_source.append (indentation.append sourceFinish)
  exact ⟨t,after,code,badCol,final,path.trans (by simpa only [start] using tailPath),scanned,finalSource,body⟩


#print axioms equal_source_joint
end S6.LexSpans
