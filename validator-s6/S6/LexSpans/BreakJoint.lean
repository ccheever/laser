import S6.LexSpans.OutputView
import S6.LexSpans.BreakExact
import S6.LexSpans.RecoverySyntax

/-!
[inferred] At refusal twenty the actual consumed local is assigned next and
the nearest source loop is broken. The IR endpoint has the identical full heap.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual paired twentieth-refusal exit.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1 Validator.Showcase.FragmentV1.Lexer
open S6.Surface S6.Pilot S6.ScanLine RootSplit RootSplit.Recovery
set_option maxRecDepth 32768
set_option maxHeartbeats 12000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem break_source_joint (scanned : ScannedReady a origin l state old depth code bad) (nonzero : code≠0)
    (twenty : state.nref+1=20) (ready : RecoveredReady a c state l.header.count depth l.next code bad)
    (source : LineSource a c scope l (refusalState state depth) l.header.count depth code bad)
    (todo : c.todo = .stmt stopBody::.stmt advance::marker l.header.s.base a.n) :
    ∃ t, Path a c t ∧ ExitInfo a t (refusalState state depth) l.header.count l.next ∧
      OutputView a t (put scope "consumed" (Val.nat .size l.next)) (refusalState state depth) l.header.count l.next ∧
      ScanLine.Prefix fullLayouts fullProgram [.set (.local "consumed") (.var "next"),.breakLoop] scope .breakLoop
        (put scope "consumed" (Val.nat .size l.next)) := by
  obtain ⟨t,path,exited,memory,initialized⟩ := break_progress_exact scanned nonzero twenty ready todo
  let final := put scope "consumed" (Val.nat .size l.next)
  have changed : S6.ScanLine.LocalEffect ["consumed"] scope final := S6.ScanLine.LocalEffect.put (by simp)
  obtain ⟨actual,read,agree⟩ := source.view.fields
  obtain ⟨typed,typedRead,plain⟩ := source.view.schema
  have params := source.view.params.local changed (by
    intro name member; simp [parameterNames] at member
    rcases member with rfl|rfl|rfl|rfl|rfl|rfl|rfl <;> simp)
  have view : OutputView a t final (refusalState state depth) l.header.count l.next :=
    ⟨exited.current,params,⟨actual,(changed.machineRead (by decide)).trans read,agree⟩,
      ⟨typed,(changed.machineRead (by decide)).trans typedRead,plain⟩,exited.consumedRead,
      (changed.machineRead (by decide)).trans source.view.countRead,
      read_put_scalar (source.view.params.locals "consumed" (by decide)),source.view.writableState,source.view.writableCount,
      source.view.writableConsumed,memory.trans source.view.heap.1,initialized.trans source.view.heap.2⟩
  have body : ScanLine.Prefix fullLayouts fullProgram [.set (.local "consumed") (.var "next"),.breakLoop] scope .breakLoop final := by
    apply ScanLine.Prefix.setLocal source.view.writableConsumed (ExprPath.var source.line.nextRead)
    intro suffix flow last tail
    obtain ⟨rfl,rfl⟩ := tail
    exact BodyPath.breakLoop
  exact ⟨t,path,exited,view,body⟩

#print axioms break_source_joint
end S6.LexSpans
