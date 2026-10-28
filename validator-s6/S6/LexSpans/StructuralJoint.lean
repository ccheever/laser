import S6.LexSpans.RecoverySuccessJoint
import S6.LexSpans.NextLine
import S6.LexSpans.SuccessHeader

/-!
[inferred] Success runs cleanup/newline, writes the real base field, and takes
the actual outer back edge with the already proved conditional ledger.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete paired structural-success line.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Structural
open Hoare Hoare.CoreRules
set_option maxRecDepth 65536
set_option maxHeartbeats 18000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem structural_source_joint (helpers : Joint.HelpersReady) (scanned : ScannedReady a c l state count depth 0 bad)
    (source : LineSource a c scope l state count depth 0 bad) :
    ∃ t final, Path a c t ∧ NextLine a l.header.s.base t final .normal ∧
      ScanLine.Prefix fullLayouts fullProgram [recoveryStatementSource,advanceSource] scope .normal final := by
  have original := scanned
  rcases scanned with ⟨facts,current,nref,line,base,stack,saved,savedBound,refBound,badLower,badUpper,
    seen,depthBound,noSeen,successLedger,recoveryLedger,credit,inputs,todo⟩
  rcases facts with ⟨header,inside,basePos,posFinish,finishNext,nextBound,advanced,nonspace,noncomment,lineInputs⟩
  have finishRead : Inputs c [("end@5725",u64 l.finish)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact lineInputs _ (by simp)
  have refusalRead : Inputs c [("refusal@6753",u32 0)] := by
    intro nv member; cases List.mem_singleton.mp member
    exact inputs _ (by simp)
  let d := {c with todo := .stmt advance::marker l.header.s.base a.n}
  obtain ⟨m,middle,hrec,erec,viewM,stackM,kept,sourceSuccess,roots⟩ := recovery_success_source_joint helpers
    (source.view.with_todo (todo := d.todo)) stack (by omega) (by omega) finishRead refusalRead
    source.line.endRead source.refusal (by simpa using credit)
  have p1 : Path a c m := by
    have path := path_of_checked hrec erec
    change Path a {c with todo := recoveryTasks l.header.s.base a.n} m at path
    rwa [Split.restore_todo todo] at path
  have mTodo : m.todo = .stmt advance::marker l.header.s.base a.n := normal_todo hrec
  have nextIR : Inputs m [("next@5638",u64 l.next),("consumed@5293",u64 a.n)] := by
    intro nv member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl|rfl
    · exact (kept "next@5638" (by simp [keep]) (by decide)).trans (lineInputs ("next@5638",u64 l.next) (by simp))
    · exact viewM.irConsumed ("consumed@5293",u64 a.n) (by simp)
  have nextSource : machineRead middle.context middle.loans "next" = .ok (Val.nat .size l.next) :=
    (roots "next" (by decide)).trans source.line.nextRead
  let e := {m with todo := marker l.header.s.base a.n}
  have paid := stack_mono_paid stackM (show l.pos≤l.next by omega) nextBound
  obtain ⟨v,hadv,eadv,viewV,stackV,sourceAdvance⟩ := advance_source_joint
    (viewM.with_todo (todo := e.todo)) paid nextBound nextIR nextSource
  have p2 : Path a m v := by
    have path := path_of_checked (writes := rootWrites a) hadv (eadv.weaken (fun _ no => no.elim))
    change Path a {m with todo := .stmt advance::marker l.header.s.base a.n} v at path
    rwa [Split.restore_todo mTodo] at path
  have vTodo : v.todo=marker l.header.s.base a.n := normal_todo hadv
  let final := {v with todo := headTasks (some [a.n-l.header.s.base])}
  have stepActual : step lexerS3 v = .next final := by
    have rule := Hoare.CoreRules.step_loopNext lexerS3 {v with todo := outerRest}
      (prep := RootSplit.prep) (cond := RootSplit.condition) (ann := RootSplit.annotation) (body := RootSplit.body) (rank := [a.n-l.header.s.base])
    have pending : v.todo = .loopNext RootSplit.prep RootSplit.condition RootSplit.annotation RootSplit.body [a.n-l.header.s.base]::outerRest := vTodo
    simpa only [final,headTasks,Split.restore_todo pending] using rule
  have p3 : Path a v final := Split.Path.todoStep a viewV.ir.2.1 stepActual
  have finalView : RootView a final (putField middle "s" "base" (Val.nat .size l.next)) (succeeded l state) count := viewV.with_todo
  let head : Head := ⟨final,succeeded l state,count,some [a.n-l.header.s.base]⟩
  have inv : HeaderInv a head := success_header_inv a c final l state count depth bad original finalView.ir stackV finalView.irConsumed rfl
  exact ⟨final,putField middle "s" "base" (Val.nat .size l.next),p1.trans (p2.trans p3),
    next_line_header (finalView.header inv) finalView.schema advanced (Or.inl rfl) rfl,sourceSuccess.append sourceAdvance⟩

#print axioms structural_source_joint
end S6.LexSpans
