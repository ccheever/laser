import S4Shape.V2.Prep.RootClearLoopCoverage

-- @ref LLP 0002.003#118-s4-the-route — cover the complete frozen pop/dedent branch and its original scan resource boundary.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules Hoare.CoreRules.Symbolic RootSplit RootSplit.IndentScan
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 65536
set_option linter.unusedSimpArgs false

theorem root_normal_dedent_covered (a : EntryInput) (helpers : HelperSummaries a) (scan : scan_line_contract a)
    (c : Config) (l : Line) (s : LexState) (pre : RootPre a entry)
    (source : RootSourceAt entry c) (count savedDepth popped : Nat)
    (ctx : LineContext a c l s count savedDepth) (stack : IndentStack a c a.scratch count l.pos)
    (held : Inputs c (indentHeld (l.pos-s.base))) (poppedInput : Inputs c [("popped@7117",u64 popped)])
    (credit : Credit a s.ntok popped) (limit : popped ≤ 5793)
    (balance : Balances (emittedBy s popped) l.header.count count l.pos)
    (todo : c.todo = .stmt dedentBranch :: afterIndentTasks (marker l.header.s.base a.n)) :
    ∃ t after refusal badCol, Path a c t ∧ ScannedReady a t l after count savedDepth refusal badCol ∧ RootCoveredPath a entry c t := by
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
    simp [dedentSetupEnv,dedentRangeCode,RangeCode.inputs,CoreRules.Symbolic.read,Option.toExcept]
  have cov1 : RootCoveredPath a entry c start := root_covered_of_no_allocation p1 effect1.1.1
  obtain ⟨emitted,p2,todo2,ctx2,stack2,held2,cov2⟩ := root_dedent_loop_covered a helpers start l s pre
    (source.after cov1) count savedDepth
    (l.pos-s.base) popped (.stmt clearRange :: rest) ctx1 stack1 held1 range1 credit limit todo1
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
    simp [clearSetupEnv,clearRangeCode,RangeCode.inputs,CoreRules.Symbolic.read,Option.toExcept]
  obtain ⟨cleared,p4,todo4,ctx4,stack4,held4,cov4⟩ := root_clear_loop_covered a clearStart l (emittedBy s popped) count savedDepth
    (l.pos-s.base) (.stmt refusalConditional :: rest) ctx3 stack3 held3 range3 todo3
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
      simp [refusalAfterEnv,refusalPreparedEnv,refusalEnv,equal,CoreRules.Symbolic.read,Option.toExcept]
  have beforeBad : Inputs cleared [("bad_col@6782",u32 1)] := by
    intro nv member; simp only [List.mem_singleton] at member; subst nv
    exact held4 _ (by simp [indentHeld])
  have badInput := read_inputs effect5 frame5 beforeBad
    (by simp [refusalProtected,routeProtected,admitProtected,tabProtected])
  have cov3 : RootCoveredPath a entry emitted clearStart := root_covered_of_no_allocation p3 effect3.1.1
  have cov5 : RootCoveredPath a entry cleared routed := root_covered_of_no_allocation p5 effect5.1.1
  have prefixCov := cov1.trans (cov2.trans (cov3.trans (cov4.trans cov5)))
  obtain ⟨t,after,refusal,badCol,tailPath,scanned,tailCov⟩ := root_finish_indentation_covered a scan routed l (emittedBy s popped) pre
    (source.after prefixCov) count
    savedDepth code ctx5 (read_stack_move effect5 stack4) balance codeCases
    (by simpa only [List.cons_append,List.nil_append] using codeInput.join badInput) todo5
  exact ⟨t,after,refusal,badCol,p1.trans (p2.trans (p3.trans (p4.trans (p5.trans tailPath)))),scanned,prefixCov.trans tailCov⟩


#print axioms root_normal_dedent_covered
end S4Shape.Callee
