import Validator.Showcase.LexerCore.RootPhysical.Transfer

/-!
[inferred] Owned prefix: RootPhysical/. Outer admission, physical-line and trim
loops, blank/comment continuation, and the actual nonblank boundary are composed
from checked paths. No other unfinished split lemma is used.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — independent root composition stage.
-/
namespace Validator.Showcase.FragmentV1.Lexer.RootSplit
open RootPhysical Hoare.CoreRules
set_option maxRecDepth 16384
set_option maxHeartbeats 3000000
set_option backward.isDefEq.respectTransparency false

theorem physical_line_step (a : EntryInput) (helpers : HelperSummaries a) :
    PhysicalCorrect a := by
  intro h inv
  have live := inv.2.2.1
  have baseBound : h.s.base ≤ a.n := inv.1.2.1.2.2.2.2.1
  by_cases inside : h.s.base < a.n
  · obtain ⟨p,admitted,pRoot,pConst,pTodo⟩ := header_admission a h inv
    have admittedPath : Path a h.c p := path_of_read live admitted
    obtain ⟨admitCount,admitSteps,admitSafe,admitImmutable,pFrame,pCallers,pEffect⟩ := admitted
    have pLive := Split.live_after live admittedPath.effect
    let c : Config := {p with todo := .stmt lineTail :: marker h.s.base a.n}
    have cLive : LiveFrame LaserFragment.fn_935 c := Split.live_todo pLive _
    have cCurrent : Current a c h.s h.count := by
      rcases pRoot with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
      refine ⟨buf,cLive,pCallers.trans inv.2.2.2.1,bounded,?_,tokens,refusals⟩
      intro nv member
      rcases List.mem_append.mp member with state | member
      · exact reads nv (List.mem_append_left _ state)
      · simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl
        · exact reads _ (by simp)
        · exact pConst _ (by simp)
        · exact pConst _ (by simp)
    have ready : Ready a h.s h.count [] c := by
      refine ⟨cCurrent,?_⟩
      intro nv member
      rcases List.mem_singleton.mp member with rfl
      exact pConst _ (by simp)
    have pTodo' : p.todo = .stmt body :: marker h.s.base a.n := by simpa [inside] using pTodo
    have bodyShape : body = .seq (left body) lineTail := rfl
    have splitBody : step lexerS3 p = .next {c with todo := .stmt (left body) :: c.todo} := by
      have law := step_seq lexerS3 {p with todo := marker h.s.base a.n} (left body) lineTail
      rw [←bodyShape] at law
      rw [Split.restore_todo pTodo'] at law
      exact law
    have splitPath : Path a p {c with todo := .stmt (left body) :: c.todo} :=
      Split.Path.todoStep a pLive splitBody
    obtain ⟨t,exit_,finish,next,front,finishNext,nextBound,advance,routed⟩ := front_checked a helpers c
      h.s h.count ready inv.1.2.2.2.1 inside
    have path : Path a h.c t := admittedPath.trans (splitPath.trans (front.path cLive))
    have mem : t.state.mem = h.c.state.mem := front.effect.memory.trans pEffect.1.2.1
    have init : t.state.initialized = h.c.state.initialized := front.effect.initialized.trans pEffect.1.2.2.1
    rcases routed with continued | nonblank
    · rcases continued with ⟨exitEq,tReady⟩
      subst exit_
      obtain ⟨rest,pending⟩ : ∃ rest, t.todo = .stmt .continueLoop :: rest := by
        cases front.checked.segment with | continueLoop _ pending _ => exact ⟨_,pending⟩
      have nearest : loopExit true c.todo = .ok (headTasks (some [a.n-h.s.base])) := rfl
      have exit : loopExit true rest = .ok (headTasks (some [a.n-h.s.base])) := by
        have same := front.stack true
        rw [pending] at same
        exact same.trans nearest
      let u := {t with todo := headTasks (some [a.n-h.s.base])}
      have continueStep : step lexerS3 t = .next u := by
        have law := step_continueLoop lexerS3 {t with todo := rest} exit
        rw [Split.restore_todo pending] at law
        exact law
      have finalPath : Path a h.c u := path.trans
        (Split.Path.todoStep a (Split.live_after live path.effect) continueStep)
      have uReady : Ready a (advanced h.s next) h.count [] u := ready_stable _ _ tReady
      have root : RootInvariant a u (advanced h.s next) h.count :=
        blank_invariant inv.1 uReady.1 mem init advance nextBound
      let out : Head := ⟨u,advanced h.s next,h.count,some [a.n-h.s.base]⟩
      have outInv : HeaderInv a out := by
        refine ⟨root,reserve_advance inv.2.1 (by omega),uReady.1.2.1,uReady.1.2.2.1,?_,rfl,
          Or.inr ⟨a.n-h.s.base,rfl,?_⟩⟩
        · intro nv member
          simp only [List.mem_cons,List.not_mem_nil,or_false] at member
          rcases member with rfl | rfl | rfl
          · exact uReady.1.2.2.2.2.1 _ (by simp)
          · exact uReady.1.2.2.2.2.1 _ (by simp)
          · exact uReady.2 _ (by simp)
        · change a.n-next < a.n-h.s.base
          omega
      exact ⟨u,finalPath,Or.inl (Or.inr ⟨out,outInv,rfl,advance⟩)⟩
    · rcases nonblank with ⟨exitEq,pos,tab,lower,posFinish,space,comment,tReady⟩
      subst exit_
      let l : Line := ⟨h,pos,finish,next,tab⟩
      refine ⟨t,path,Or.inr ⟨l,rfl,?_,tReady.1,?_,?_,?_⟩⟩
      · refine ⟨inv,inside,lower,posFinish,finishNext,nextBound,advance,space,comment,?_⟩
        intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl | rfl | rfl | rfl | rfl <;> exact tReady.2 _ (by simp [lineLocals,l,raised])
      · exact indent_same inv.1.2.2.2.2.2.2.2.2.2.1 mem init
      · intro nv member
        rcases List.mem_singleton.mp member with rfl
        exact tReady.2 _ (by simp [l,raised])
      · cases front.checked.segment with | normal _ rest _ => exact rest
  · have finished : h.s.base = a.n := by omega
    obtain ⟨t,path,exited⟩ := physical_line_exit a h inv finished
    exact ⟨t,path,Or.inl (Or.inl exited)⟩

#print axioms physical_line_step
end Validator.Showcase.FragmentV1.Lexer.RootSplit
