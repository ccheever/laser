import S6.LexSpans.TailJoint
import Validator.Showcase.LexerCore.RootPhysical.Transfer

/-!
[inferred] The actual outer admission and physical prefix either continue at
a blank line or enter the proved nonblank tail, preserving the real Scope.
-- @ref LLP 0002.003.001#8-the-s6-pilot — one complete paired outer iteration.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit
open Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem full_line_source_shape : loopBody = frontSource ++ tailSource := rfl

theorem header_line_source_joint (helpers : Joint.HelpersReady) (scan : Joint.Normal scanLineFn scanLine ScanLineEntry)
    (header : Header a head scope) (schema : Schema.StateOK scope) (inside : head.s.base<a.n) :
    ∃ t final mode, Path a head.c t ∧ NextLine a head.s.base t final mode ∧
      ScanLine.Prefix fullLayouts fullProgram loopBody scope mode final := by
  have inv := header.ir
  have view := RootView.of_header header schema
  have live := inv.2.2.1
  obtain ⟨p,admitted,pRoot,pConst,pTodo⟩ := RootPhysical.header_admission a head inv
  have admittedPath : Path a head.c p := RootPhysical.path_of_read live admitted
  obtain ⟨admitCount,admitSteps,admitSafe,admitImmutable,pFrame,pCallers,pEffect⟩ := admitted
  have pLive := Split.live_after live admittedPath.effect
  let c := {p with todo := .stmt lineTail::marker head.s.base a.n}
  have cLive : LiveFrame LaserFragment.fn_935 c := Split.live_todo pLive _
  have beforeFront := (view.read pFrame pCallers pEffect).with_todo (todo := c.todo)
  have pTodo' : p.todo = .stmt RootSplit.body::marker head.s.base a.n := by simpa [inside] using pTodo
  have bodyShape : RootSplit.body = .seq (RootSplit.left RootSplit.body) lineTail := rfl
  have splitBody : step lexerS3 p = .next {c with todo := .stmt (RootSplit.left RootSplit.body)::c.todo} := by
    have law := step_seq lexerS3 {p with todo := marker head.s.base a.n} (RootSplit.left RootSplit.body) lineTail
    rw [←bodyShape,Split.restore_todo pTodo'] at law
    exact law
  have splitPath : Path a p {c with todo := .stmt (RootSplit.left RootSplit.body)::c.todo} :=
    Split.Path.todoStep a pLive splitBody
  obtain ⟨t,middle,flag,finish,next,front,finishNext,nextBound,advanced,frontView,sourceFront,routed⟩ :=
    front_joint helpers beforeFront inv.1.2.2.2.1 inside
  have path : Path a head.c t := admittedPath.trans (splitPath.trans (front.path cLive))
  have memory : t.state.mem=head.c.state.mem := front.effect.memory.trans pEffect.1.2.1
  have initialized : t.state.initialized=head.c.state.initialized := front.effect.initialized.trans pEffect.1.2.2.1
  rcases routed with continued|nonblank
  · rcases continued with ⟨flagEq,tReady⟩
    subst flag
    obtain ⟨rest,pending⟩ : ∃ rest,t.todo=.stmt .continueLoop::rest := by
      cases front.checked.segment with | continueLoop _ pending _ => exact ⟨_,pending⟩
    have nearest : loopExit true c.todo = .ok (headTasks (some [a.n-head.s.base])) := rfl
    have exit : loopExit true rest = .ok (headTasks (some [a.n-head.s.base])) := by
      have same := front.stack true
      rw [pending] at same
      exact same.trans nearest
    let final := {t with todo := headTasks (some [a.n-head.s.base])}
    have continueStep : step lexerS3 t = .next final := by
      have law := Hoare.CoreRules.step_continueLoop lexerS3 {t with todo := rest} exit
      rw [Split.restore_todo pending] at law
      exact law
    have finalPath : Path a head.c final := path.trans (Split.Path.todoStep a (Split.live_after live path.effect) continueStep)
    have finalView : RootView a final middle (RootPhysical.advanced head.s next) head.count := frontView.with_todo
    have root := RootPhysical.blank_invariant inv.1 finalView.ir memory initialized advanced nextBound
    let out : Head := ⟨final,RootPhysical.advanced head.s next,head.count,some [a.n-head.s.base]⟩
    have outInv : HeaderInv a out := by
      refine ⟨root,RootPhysical.reserve_advance inv.2.1 (by omega),finalView.ir.2.1,finalView.ir.2.2.1,?_,rfl,
        Or.inr ⟨a.n-head.s.base,rfl,?_⟩⟩
      · intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl|rfl
        · exact finalView.ir.2.2.2.2.1 _ (by simp)
        · exact finalView.ir.2.2.2.2.1 _ (by simp)
        · exact finalView.irConsumed _ (by simp)
      · change a.n-next<a.n-head.s.base
        omega
    have wholeSource : ScanLine.Prefix fullLayouts fullProgram loopBody scope .continueLoop middle := by
      rw [full_line_source_shape]
      exact sourceFront.append_exit (by intro same; cases same)
    exact ⟨final,middle,.continueLoop,finalPath,next_line_header (finalView.header outInv) finalView.schema advanced (Or.inr rfl) rfl,wholeSource⟩
  · rcases nonblank with ⟨flagEq,pos,tab,lower,posFinish,space,comment,tReady,spaceSource,nextSource⟩
    subst flag
    let l : Line := ⟨head,pos,finish,next,tab⟩
    have lineReady : LineReady a t l := by
      refine ⟨?_,tReady.1,?_,?_,?_⟩
      · refine ⟨inv,inside,lower,posFinish,finishNext,nextBound,advanced,space,comment,?_⟩
        intro nv member
        simp only [List.mem_cons,List.not_mem_nil,or_false] at member
        rcases member with rfl|rfl|rfl|rfl|rfl <;> exact tReady.2 _ (by simp [RootPhysical.lineLocals,l,RootPhysical.raised])
      · exact RootPhysical.indent_same inv.1.2.2.2.2.2.2.2.2.2.1 memory initialized
      · intro nv member; cases List.mem_singleton.mp member
        exact tReady.2 _ (by simp [l,RootPhysical.raised])
      · cases front.checked.segment with | normal _ rest _ => exact rest
    obtain ⟨u,final,mode,tailPath,progress,sourceTail⟩ := tail_source_joint helpers scan lineReady frontView
      spaceSource.cursorRead spaceSource.limit nextSource spaceSource.tabRead
    exact ⟨u,final,mode,path.trans tailPath,progress,by rw [full_line_source_shape]; exact sourceFront.append sourceTail⟩

#print axioms header_line_source_joint
end S6.LexSpans
