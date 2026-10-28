import S6.LexSpans.TopSource
import Validator.Showcase.LexerCore.RootIndentScan.TabStep

/-!
[inferred] A tab on a flat line records refusal one, clears the actual State
fields, and takes the skipped scan arm while retaining the saved snapshot.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual tab-refusal source/IR path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot S6.ScanLine
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option maxRecDepth 32768
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

 theorem tab_source_joint (a : EntryInput) (c : Config) (l : Line) (s : LexState) (savedDepth : Nat)
    (ready : SnapshotReady a c l s savedDepth) (source : BeforeIndent a c scope l s savedDepth) (flat : s.depth = 0) (tab : l.tab = true) :
    ∃ t final, Path a c t ∧ ScannedReady a t l (reset s) l.header.count savedDepth 1 1 ∧
      LineSource a t final l (reset s) l.header.count savedDepth 1 1 ∧
      ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal final := by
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
      (.seq (.seq scanConditional recovery) RootSplit.advance))) :: marker l.header.s.base a.n := by
    rw [todo,after_snapshot_shape]
    rfl
  have protectedNames : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ tabProtected := by
    simp [LaserFragment.fn_935,paramNames,tabProtected]
  obtain ⟨t,path,afterTodo,frame,afterCallers,effect,agree⟩ := stages_path a c
    indentationAndSeen classificationReset scanConditional recovery RootSplit.advance
    (marker l.header.s.base a.n) live shape (agrees_of_inputs envInputs) protectedNames
    (tab_indent_exec s l.header.count (l.pos-s.base) flat)
    (tab_flags_exec s l.header.count (l.pos-s.base))
    (tab_scan_exec s l.header.count (l.pos-s.base))
  have newStateInputs : Inputs t ((reset s).values "s@5117") := by
    apply inputs_of_agrees agree
    simp [reset,tabScannedEnv,tabFlagsEnv,tabIndentEnv,tabEnv,LexState.values,
      Symbolic.read,Option.toExcept]
  have newScalarInputs : Inputs t [("refusal@6753",u32 1),("bad_col@6782",u32 1)] := by
    apply inputs_of_agrees agree
    simp [tabScannedEnv,tabFlagsEnv,tabIndentEnv,tabEnv,Symbolic.read,Option.toExcept]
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
  
  let refused := put (badScope scope) "refusal" (Val.nat .u32 1)
  have refusedSource : LineSource a c refused l s l.header.count savedDepth 1 1 := source.bind_bad.put_refusal
  have consumed : Inputs t [("consumed@5293",u64 a.n)] :=
    local_inputs effect frame source.view.irConsumed (by simp [tabProtected])
  have heap : Joint.Entry.heap t refused :=
    ⟨effect.2.1.trans refusedSource.view.heap.1,effect.2.2.1.trans refusedSource.view.heap.2⟩
  have finalSource := refusedSource.clear newCurrent consumed heap
  have tabTrue : ExprPath fullLayouts fullProgram (.var "tab") (badScope scope) (.bool true) (badScope scope) :=
    ExprPath.var (by simpa only [tab] using source.bind_bad.line.tabRead)
  have yes : ScanLine.Prefix fullLayouts fullProgram indentYesSource (badScope scope) .normal refused := by
    rw [indent_tab_source_shape,indent_tab_statement_shape]
    apply ScanLine.Prefix.elseIf tabTrue
    exact ScanLine.Prefix.setLocal source.bind_bad.writableRefusal (ExprPath.num (k := .u32) (n := 1) (by decide)) ScanLine.Prefix.nil
  have indentation : ScanLine.Prefix fullLayouts fullProgram [indentStatementSource] (badScope scope) .normal refused := by
    rw [indent_statement_source_shape]
    exact ScanLine.Prefix.branch (indent_depth_test source.bind_bad.view flat) (by simpa only [ite_true,List.append_nil] using yes)
  have scanTest : ExprPath fullLayouts fullProgram scanSourceCondition (clearScope refused) (.bool false) (clearScope refused) :=
    nat_eq (ExprPath.var finalSource.refusal) (ExprPath.num (k := .u32) (n := 0) (by decide)) (by decide) (by decide)
  have sourceFinish : ScanLine.Prefix fullLayouts fullProgram finishSource refused .normal (clearScope refused) :=
    (clear_source_path refusedSource.view.fields refusedSource.view.writableState).append
      (ScanLine.Prefix.branch scanTest ScanLine.Prefix.nil)
  have body : ScanLine.Prefix fullLayouts fullProgram afterSnapshotSource scope .normal (clearScope refused) :=
    bind_bad_source.append (indentation.append sourceFinish)
  exact ⟨t,clearScope refused,path,scanned,finalSource,body⟩

#print axioms tab_source_joint
end S6.LexSpans
