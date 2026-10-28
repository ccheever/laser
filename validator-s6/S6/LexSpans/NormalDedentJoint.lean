import S6.LexSpans.DedentLoopJoint
import S6.LexSpans.ClearLoopJoint
import S6.LexSpans.FinishJoint
import S6.LexSpans.TopSource
import Validator.Showcase.LexerCore.RootIndentScan.ClearLoop
import Validator.Showcase.LexerCore.RootIndentScan.DedentSetup
import Validator.Showcase.LexerCore.RootIndentScan.Finish

/-!
[inferred] Ordinary dedent routing executes both finite ranges, checks the
remaining top and selects scan or indentation refusal two.
-- @ref LLP 0002.003.001#8-the-s6-pilot — paired ordinary dedent source path.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.IndentScan
open Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 65536
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def refusalSource : Surface.Stmt := .branch (.binary .ne (.var "indent") topIndentSource) [.set (.local "refusal") (.num .u32 2)] []
def ordinaryDedentSource : List Surface.Stmt := [
  .forRange "j" (.num .size 0) (.var "popped") dedentSourceBody,
  .forRange "j" (.num .size 0) (.var "count") clearLevelSource,refusalSource]

theorem normal_dedent_source_joint (a : EntryInput) (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (c : Config) (l : Line) (s : LexState) (count savedDepth popped : Nat)
    (ctx : LineContext a c l s count savedDepth) (source : LineSource a c scope l s count savedDepth 0 1)
    (poppedRead : machineRead scope.context scope.loans "popped" = .ok (Val.nat .size popped)) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (poppedInput : Inputs c [("popped@7117",u64 popped)])
    (credit : Credit a s.ntok popped) (limit : popped ≤ 5793)
    (balance : Balances (emittedBy s popped) l.header.count count l.pos)
    (todo : c.todo = .stmt dedentBranch :: afterIndentTasks (marker l.header.s.base a.n)) :
    ∃ t after refusal badCol final, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol ∧
      LineSource a t final l after count savedDepth refusal badCol ∧
      ScanLine.Prefix fullLayouts fullProgram (ordinaryDedentSource ++ finishSource) scope .normal final := by
  let rest := afterIndentTasks (marker l.header.s.base a.n)
  have params : ∀ n ∈ LaserFragment.fn_935.params.flatMap paramNames, n ∈ rangeSetupProtected := by
    simp [LaserFragment.fn_935,paramNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected]
  obtain ⟨start,p1,todo1,frame1,callers1,effect1,agree1⟩ := focus_read_path a c dedentSetupRoute dedentBranch rest
    ctx.current.2.1 todo (agrees_of_inputs poppedInput) params (level_lengths_sound ctx.current.1)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction) (dedent_setup_exec popped rest)
  have ctx1 := ctx.read_same p1 effect1
    (by simp [rangeSetupProtected,routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have stack1 := read_stack_move effect1 stack
  have held1 := read_inputs effect1 frame1 held
    (by simp [indentHeld,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have range1 : Inputs start (dedentRangeCode.inputs 0 popped) := by
    apply inputs_of_agrees agree1
    simp [dedentSetupEnv,dedentRangeCode,RangeCode.inputs,Symbolic.read,Option.toExcept]
  have source1 := source.read frame1 callers1
    (RootPhysical.restrict_read_effect effect1 (by simp [RootPhysical.keep,rangeSetupProtected,routeProtected,admitProtected,tabProtected,LexState.names]))
  obtain ⟨emitted,emitScope,p2,todo2,ctx2,source2,stack2,held2,emitSource⟩ := dedent_loop_source_joint helpers
    ctx1 source1 stack1 held1 range1 poppedRead credit limit todo1
  have countInput : Inputs emitted [("count@5214",u64 count)] := by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact ctx2.current.2.2.2.2.1 _ (by simp)
  obtain ⟨clearStart,p3,todo3,frame3,callers3,effect3,agree3⟩ := focus_read_path a emitted clearSetupRoute clearRange rest
    ctx2.current.2.1 todo2 (agrees_of_inputs countInput) params (level_lengths_sound ctx2.current.1)
    (by intro state name idx field i value check mem initialized evaluated fetched; contradiction) (clear_setup_exec count rest)
  have ctx3 := ctx2.read_same p3 effect3
    (by simp [rangeSetupProtected,routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have stack3 := read_stack_move effect3 stack2
  have held3 := read_inputs effect3 frame3 held2
    (by simp [indentHeld,rangeSetupProtected,routeProtected,admitProtected,tabProtected])
  have range3 : Inputs clearStart (clearRangeCode.inputs 0 count) := by
    apply inputs_of_agrees agree3
    simp [clearSetupEnv,clearRangeCode,RangeCode.inputs,Symbolic.read,Option.toExcept]
  have source3 := source2.read frame3 callers3
    (RootPhysical.restrict_read_effect effect3 (by simp [RootPhysical.keep,rangeSetupProtected,routeProtected,admitProtected,tabProtected,LexState.names]))
  obtain ⟨cleared,clearScope,p4,todo4,ctx4,source4,stack4,held4,clearSourcePath⟩ := clear_loop_source_joint
    ctx3 source3 stack3 held3 range3 todo3
  have routeInputs : Inputs cleared (refusalEnv count (l.pos-s.base)) := by
    intro nv member
    simp only [refusalEnv,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl|rfl
    · exact ctx4.current.2.2.2.2.1 _ (by simp)
    · exact held4 _ (by simp [indentHeld])
    · exact held4 _ (by simp [indentHeld])
  have indent64 : l.pos-s.base < 2^64 := by
    have maxInput : a.n ≤ 16777214 := ctx.current.1.1.1.1
    have := ctx.facts.2.2.2.1; have := ctx.facts.2.2.2.2.1; have := ctx.facts.2.2.2.2.2.1; omega
  obtain ⟨routed,p5,todo5,frame5,callers5,effect5,agree5⟩ := read_path a cleared refusalConditional rest
    ctx4.current.2.1 todo4 (agrees_of_inputs routeInputs)
    (by simp [LaserFragment.fn_935,paramNames,refusalProtected,routeProtected,admitProtected,tabProtected])
    (level_lengths_sound ctx4.current.1)
    (top_fetch_sound a cleared count l.pos (levelIndent cleared a.scratch (count-1)) ctx4.current.1 stack4 rfl)
    (refusal_route_exec count (l.pos-s.base) (levelIndent cleared a.scratch (count-1)) stack4.1 stack4.2.1 indent64 (BitVec.isLt _))
  have ctx5 := ctx4.read_same p5 effect5
    (by simp [refusalProtected,routeProtected,admitProtected,tabProtected,LexState.values])
    (by simp [carryNames,refusalProtected,routeProtected,admitProtected,tabProtected])
  let code := if l.pos-s.base = levelIndent cleared a.scratch (count-1) then 0 else 2
  have codeCases : code = 0 ∨ code = 2 := by dsimp [code]; split <;> simp
  have codeInput : Inputs routed [("refusal@6753",u32 code)] := by
    apply inputs_of_agrees agree5
    dsimp [code]
    by_cases equal : l.pos-s.base = levelIndent cleared a.scratch (count-1) <;>
      simp [refusalAfterEnv,refusalPreparedEnv,refusalEnv,equal,Symbolic.read,Option.toExcept]
  have beforeBad : Inputs cleared [("bad_col@6782",u32 1)] := by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact held4 _ (by simp [indentHeld])
  have badInput := read_inputs effect5 frame5 beforeBad
    (by simp [refusalProtected,routeProtected,admitProtected,tabProtected])
  let routedScope := if l.pos-s.base = levelIndent cleared a.scratch (count-1) then clearScope else put clearScope "refusal" (Val.nat .u32 2)
  have source5 : LineSource a routed routedScope l (emittedBy s popped) count savedDepth code 1 := by
    by_cases equal : l.pos-s.base = levelIndent cleared a.scratch (count-1)
    · simp only [routedScope,code,equal,↓reduceIte]
      exact source4.read frame5 callers5 (RootPhysical.restrict_read_effect effect5
        (by simp [RootPhysical.keep,refusalProtected,routeProtected,admitProtected,tabProtected,LexState.names]))
    · simp only [routedScope,code,equal,↓reduceIte]
      exact source4.put_refusal.read frame5 callers5 (RootPhysical.restrict_read_effect effect5
        (by simp [RootPhysical.keep,refusalProtected,routeProtected,admitProtected,tabProtected,LexState.names]))
  have sourceRoute : ScanLine.Prefix fullLayouts fullProgram [refusalSource] clearScope .normal routedScope := by
    have top := top_indent_source source4.view stack4
    have eqTest := nat_eq (ExprPath.var source4.line.indentRead) top indent64 (BitVec.isLt _)
    have test : ExprPath fullLayouts fullProgram (.binary .ne (.var "indent") topIndentSource) clearScope
        (.bool (l.pos-s.base != levelIndent cleared a.scratch (count-1))) clearScope := by
      simpa only [emittedBy] using nat_ne (ExprPath.var source4.line.indentRead) top indent64 (BitVec.isLt _)
    by_cases equal : l.pos-s.base = levelIndent cleared a.scratch (count-1)
    · have testFalse : ExprPath fullLayouts fullProgram (.binary .ne (.var "indent") topIndentSource) clearScope (.bool false) clearScope := by simpa only [equal,bne_self_eq_false] using test
      simpa only [refusalSource,routedScope,equal,↓reduceIte] using ScanLine.Prefix.branch testFalse ScanLine.Prefix.nil
    · have branch : ScanLine.Prefix fullLayouts fullProgram [.set (.local "refusal") (.num .u32 2)] clearScope .normal
          (put clearScope "refusal" (Val.nat .u32 2)) := by
        exact ScanLine.Prefix.setLocal source4.writableRefusal (ExprPath.num (k := .u32) (n := 2) (by decide)) ScanLine.Prefix.nil
      have testTrue : ExprPath fullLayouts fullProgram (.binary .ne (.var "indent") topIndentSource) clearScope (.bool true) clearScope := by
        have different : (l.pos-s.base != levelIndent cleared a.scratch (count-1)) = true := by simpa only [bne_iff_ne] using equal
        simpa only [different] using test
      simpa only [refusalSource,routedScope,equal,↓reduceIte,List.append_nil] using ScanLine.Prefix.branch testTrue branch
  obtain ⟨t,after,refusal,badCol,final,tailPath,scanned,finalSource,sourceFinish⟩ := finish_indentation_joint a scan routed l (emittedBy s popped) count
    savedDepth code ctx5 source5 (read_stack_move effect5 stack4) balance codeCases
    (by simpa only [List.cons_append,List.nil_append] using codeInput.join badInput) todo5
  exact ⟨t,after,refusal,badCol,final,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans tailPath)))),scanned,finalSource,
    emitSource.append (clearSourcePath.append (sourceRoute.append sourceFinish))⟩

#print axioms normal_dedent_source_joint
end S6.LexSpans
