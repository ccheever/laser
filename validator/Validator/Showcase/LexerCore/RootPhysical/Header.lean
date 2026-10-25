import Validator.Showcase.LexerCore.RootPhysical.Common
import Validator.Showcase.LexerCore.Rules.Arithmetic

/-!
[inferred] Outer admission checks the actual frozen invariants before preparing
its condition, and checks the decreasing rank only for a nonempty suffix.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — execute annotation checks at their real boundaries.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootPhysical
open RootSplit Hoare.CoreRules Hoare.CoreRules.Symbolic
set_option maxRecDepth 8192
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

private theorem header_checks (src : Source a c) (base count : Nat)
    (baseBound : base ≤ a.n) (countLower : 1 ≤ count) (countUpper : count ≤ 5793)
    (reads : Inputs c [("s@5117.base",u64 base),("n@4773",u64 a.n),("count@5214",u64 count)]) :
    checkClauses c.frame c.state annotation.invariants = .ok none := by
  have hb := reads ("s@5117.base",u64 base) (by simp)
  have hn := reads ("n@4773",u64 a.n) (by simp)
  have hc := reads ("count@5214",u64 count) (by simp)
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  simp (disch := omega) [outer_ann,outerAnn,checkClauses,evalBool,eval,hb,hn,hc,
    baseBound,maxInput,countLower,countUpper,u64,unsigned_le,unsigned_ge,Value.asBool,Width.bits,Nat.mod_eq_of_lt,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem header_rank_checks (src : Source a c) (base : Nat) (baseBound : base ≤ a.n)
    (reads : Inputs c [("s@5117.base",u64 base),("n@4773",u64 a.n)]) :
    checkClauses c.frame c.state annotation.rankChecks = .ok none := by
  have hb := reads ("s@5117.base",u64 base) (by simp)
  have hn := reads ("n@4773",u64 a.n) (by simp)
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  simp [outer_ann,outerAnn,checkClauses,evalBool,eval,hb,hn,u64,
    safe_size_sub a.n base baseBound (by omega),Value.asBool,
    Bind.bind,Except.bind,Pure.pure,Except.pure]

private theorem header_rank_value (src : Source a c) (base : Nat) (baseBound : base ≤ a.n)
    (reads : Inputs c [("s@5117.base",u64 base),("n@4773",u64 a.n)]) :
    eval c.frame c.state annotation.rank = .ok (u64 (a.n-base)) := by
  have hb := reads ("s@5117.base",u64 base) (by simp)
  have hn := reads ("n@4773",u64 a.n) (by simp)
  have maxInput : a.n ≤ 16777214 := src.1.1.1
  simp [outer_ann,outerAnn,eval,hb,hn,u64,unsigned_sub,
    ofNat64_sub a.n base (by omega) baseBound,Bind.bind,Except.bind]

theorem header_admission (a : EntryInput) (h : Head) (inv : HeaderInv a h) :
    ∃ t, ReadPath lexerS3 a keep h.c t ∧ RootInvariant a t h.s h.count ∧
      Inputs t [("n@4773",u64 a.n),("tok_cap@4807",u64 a.tokenCapacity),("consumed@5293",u64 a.n)] ∧
      t.todo = (if h.s.base < a.n then .stmt body :: marker h.s.base a.n else outerRest) := by
  rcases inv with ⟨root,reserve,live,callers,constants,todo,decrease⟩
  have src := root_source root.1
  have baseBound : h.s.base ≤ a.n := root.2.1.2.2.2.2.1
  have stack : IndentStack a h.c a.scratch h.count h.s.base := root.2.2.2.2.2.2.2.2.2.1
  have reads : Inputs h.c [("s@5117.base",u64 h.s.base),("n@4773",u64 a.n),("count@5214",u64 h.count)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact root.2.2.2.2.2.2.1 _ (by simp [LexState.values])
    · exact constants _ (by simp)
    · exact root.2.2.2.2.2.2.1 _ (by simp)
  let c := {h.c with todo := outerRest}
  have enter : step lexerS3 h.c = .next
      {c with todo := .stmt prep :: .loopTest prep condition annotation body h.previous :: outerRest} := by
    have transition := step_loopHead lexerS3 c (prep := prep) (cond := condition) (body := body)
      (previous := h.previous) (header_checks src h.s.base h.count baseBound stack.1 stack.2.1 reads)
    change FragmentV1.step lexerS3 {h.c with todo := headTasks h.previous} = _ at transition
    rw [Split.restore_todo todo] at transition
    exact transition
  let d := {c with todo := .loopTest prep condition annotation body h.previous :: outerRest}
  let initial : Env := [("s@5117.base",u64 h.s.base),("n@4773",u64 a.n)]
  let final : Env := [("$rhs47",u64 a.n),("$lhs46",u64 h.s.base)] ++ initial
  have agree : Agrees d.frame d.state initial := agrees_of_inputs (by
    intro nv member
    simp only [initial,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact reads _ (by simp))
  have run : Symbolic.exec LaserFragment.fn_935.locals keep (Scan.sourceLengths a) initial prep =
      .ok (final,none) := by
    simp [outer_prep,outerPrep,Symbolic.exec,Symbolic.eval,Symbolic.read,initial,final,keep,LexState.names,
      decl72,decl73,u64,Ty.accepts,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure,
      BEq.beq,instBEqWidth.beq]
  obtain ⟨middle,checked,frame,effect,agree⟩ := Symbolic.exec_sound lexerS3 a prep d live.shape live.distinct
    agree (Scan.source_lengths src) run
  have prepared := checked.readPath frame (ReadEffect.localUpdate effect)
  have joined := (ReadPath.todoStep lexerS3 a keep h.c enter).trans prepared
  have middleInv := invariant_read root frame (ReadEffect.localUpdate effect)
  have middleConst := inputs_read constants frame (ReadEffect.localUpdate effect) (by simp [keep])
  have middleReads := inputs_read reads frame (ReadEffect.localUpdate effect) (by simp [keep,LexState.names])
  have rankReads : Inputs middle [("s@5117.base",u64 h.s.base),("n@4773",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl <;> exact middleReads _ (by simp)
  have test : evalBool middle.frame middle.state condition = .ok (decide (h.s.base < a.n)) := by
    have maxInput : a.n ≤ 16777214 := src.1.1.1
    have symbolic : Symbolic.eval final (Scan.sourceLengths a) condition =
        .ok (.bool (decide (h.s.base < a.n))) := by
      simp (disch := omega) [outer_cond,outerCond,Symbolic.eval,Symbolic.read,List.find?,initial,final,u64,
        unsigned_lt,Width.bits,Nat.mod_eq_of_lt,Option.toExcept,Bind.bind,Except.bind,Pure.pure,Except.pure]
    unfold evalBool
    rw [eval_sound agree (Scan.source_lengths (root_source middleInv.1)) _ _ symbolic]
    rfl
  have rest : middle.todo = d.todo := by cases checked.segment with | normal _ rest _ => exact rest
  change middle.todo = .loopTest prep condition annotation body h.previous :: outerRest at rest
  have restored := Split.restore_todo rest
  by_cases inside : h.s.base < a.n
  · have trueTest : evalBool middle.frame middle.state condition = .ok true := by simpa [inside] using test
    have maxInput : a.n ≤ 16777214 := src.1.1.1
    have transition := step_loopTest_true (prep := prep) (body := body) (previous := h.previous)
      lexerS3 {middle with todo := outerRest} (a.n-h.s.base) trueTest (by rfl)
      (header_rank_checks (root_source middleInv.1) h.s.base baseBound rankReads)
      (by rfl) (by rfl) (header_rank_value (root_source middleInv.1) h.s.base baseBound rankReads)
      (by omega) decrease
    have step' : step lexerS3 middle = .next {middle with todo := .stmt body :: marker h.s.base a.n} := by
      simpa only [marker,restored] using transition
    exact ⟨_,joined.trans (ReadPath.todoStep lexerS3 a keep middle step'),middleInv,middleConst,by simp [inside]⟩
  · have falseTest : evalBool middle.frame middle.state condition = .ok false := by simpa [inside] using test
    have transition := step_loopTest_false (prep := prep) (body := body) (ann := annotation) (previous := h.previous)
      lexerS3 {middle with todo := outerRest} falseTest
    have step' : step lexerS3 middle = .next {middle with todo := outerRest} := by
      simpa only [restored] using transition
    exact ⟨_,joined.trans (ReadPath.todoStep lexerS3 a keep middle step'),middleInv,middleConst,by simp [inside]⟩

theorem physical_line_exit (a : EntryInput) (h : Head) (inv : HeaderInv a h)
    (finished : h.s.base = a.n) :
    ∃ t, RootSplit.Path a h.c t ∧ Exited a t := by
  obtain ⟨t,path,root,constants,todo⟩ := header_admission a h inv
  have finite := path_of_read inv.2.2.1 path
  have cur : Current a t h.s h.count := by
    rcases root with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
    refine ⟨buf,Split.live_after inv.2.2.1 finite.effect,finite.effect.2.1.trans inv.2.2.2.1,bounded,?_,tokens,refusals⟩
    intro nv member
    simp only [List.mem_append,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with state | rfl | rfl | rfl
    · exact reads nv (List.mem_append_left _ state)
    · exact reads _ (by simp)
    · exact constants _ (by simp)
    · exact constants _ (by simp)
  refine ⟨t,finite,h.s,h.count,a.n,cur,?_,by omega,by omega,?_,?_,?_,?_,?_⟩
  · have := root.2.2.2.1; omega
  · intro _; exact ⟨finished,rfl⟩
  · simpa only [←finished] using root.2.2.2.2.2.2.2.2.2.1
  · simpa only [RootBudget,pendingNewline,finished] using root.2.2.2.2.2.2.2.2.2.2
  · intro nv member
    rcases List.mem_singleton.mp member with rfl
    exact constants _ (by simp)
  · simpa only [finished,Nat.lt_irrefl,↓reduceIte] using todo

#print axioms physical_line_exit
end Validator.Showcase.FragmentV1.Lexer.RootPhysical
