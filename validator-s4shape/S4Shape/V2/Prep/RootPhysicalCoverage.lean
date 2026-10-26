import S4Shape.V2.Prep.RootPhysicalFrontCoverage

-- @ref LLP 0002.003#118-s4-the-route — close resource coverage for S3's complete physical-line stage, including blank-line continuation and the empty suffix.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open RootSplit RootPhysical Hoare.CoreRules
set_option backward.isDefEq.respectTransparency false
set_option maxHeartbeats 5000000
set_option maxRecDepth 32768
set_option linter.unusedSimpArgs false

 theorem root_covered_of_read (live : LiveFrame LaserFragment.fn_935 c)
     (read : CoreRules.ReadPath lexerS3 a keep c t) : RootCoveredPath a entry c t := by
   have path := path_of_read live read
   obtain ⟨n,steps,safe,immutable,frame,callers,effect⟩ := read
   exact root_covered_of_no_allocation path effect.1.1

theorem root_physical_line_exit_covered (a : EntryInput) (h : Head) (inv : HeaderInv a h)
    (finished : h.s.base = a.n) :
    ∃ t, RootCoveredPath a entry h.c t ∧ Exited a t := by
  obtain ⟨t,path,root,constants,todo⟩ := header_admission a h inv
  have rawFinite := path_of_read inv.2.2.1 path
  have finite := root_covered_of_read (entry := entry) inv.2.2.1 path
  have cur : Current a t h.s h.count := by
    rcases root with ⟨buf,bounded,nref,line,depth,refs,reads,tokens,refusals,stack,budget⟩
    refine ⟨buf,Split.live_after inv.2.2.1 finite.path.effect,finite.path.effect.2.1.trans inv.2.2.2.1,bounded,?_,tokens,refusals⟩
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

theorem root_physical_resources : RootPhysicalResources := by
  intro a entry pre h inv source
  let helpers := helper_summaries a
  have live := inv.2.2.1
  have baseBound : h.s.base ≤ a.n := inv.1.2.1.2.2.2.2.1
  by_cases inside : h.s.base < a.n
  · obtain ⟨p,admitted,pRoot,pConst,pTodo⟩ := header_admission a h inv
    have admittedPath : Path a h.c p := path_of_read live admitted
    have admittedCovered := root_covered_of_read (entry := entry) live admitted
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
    have splitCovered := root_covered_of_no_allocation (entry := entry) splitPath rfl
    have frontSource := (source.after admittedCovered).after splitCovered
    obtain ⟨t,exit_,finish,next,front,frontCovered,finishNext,nextBound,advance,routed⟩ :=
      root_physical_front_covered pre frontSource ready inv.1.2.2.2.1 inside
    have path : RootCoveredPath a entry h.c t := admittedCovered.trans (splitCovered.trans frontCovered)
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
        have law := CoreRules.step_continueLoop lexerS3 {t with todo := rest} exit
        rw [Split.restore_todo pending] at law
        exact law
      have finalPath : RootCoveredPath a entry h.c u := path.trans
        (root_covered_of_no_allocation (Split.Path.todoStep a (Split.live_after live path.path.effect) continueStep) rfl)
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
    obtain ⟨t,path,exited⟩ := root_physical_line_exit_covered a h inv finished
    exact ⟨t,path,Or.inl (Or.inl exited)⟩


#print axioms root_physical_resources
end S4Shape.Callee
