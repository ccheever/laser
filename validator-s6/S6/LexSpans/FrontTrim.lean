import S6.LexSpans.TrimCall
import S6.LexSpans.SourceHeader
import Validator.Showcase.LexerCore.RootPhysical.Front

/-!
[inferred] The root calls trimmed_end with its actual State/base and physical
cursor, binds end and pos, and retains the real helper allocation and return.
-- @ref LLP 0002.003.001#8-the-s6-pilot — actual root trim call and source scalar bindings.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def positionScope (source : Scope) (base finish : Nat) : Scope :=
  bind (bind source "end" false (Val.nat .size finish)) "pos" true (Val.nat .size base)
def trimPositionSource : List Surface.Stmt := [
  .binding false "end" none (.call "trimmed_end" [.var "b",.field "s" "base",.var "physical_end"]),
  .letMut "pos" (.field "s" "base")]

theorem trim_position_joint (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (physical : Nat) (ordered : current.base ≤ physical) (bound : physical ≤ a.n)
    (ready : RootPhysical.Ready a current count [("next@5638",u64 (RootPhysical.nextValue a physical)),
      ("$callArgument67",u64 current.base),("$callArgument68",u64 physical)] c)
    (physicalRead : machineRead source.context source.loans "physical_end" = .ok (Val.nat .size physical)) :
    ∃ t finish, RootPhysical.SegmentRun a RootPhysical.trimPosition c .normal t ∧
      current.base ≤ finish ∧ finish ≤ physical ∧
      RootView a t (positionScope source current.base finish) current count ∧
      RootPhysical.Ready a current count [("next@5638",u64 (RootPhysical.nextValue a physical)),
        ("end@5725",u64 finish),("pos@5780",u64 current.base),("$initializer72",.bool false)] t ∧
      ScanLine.Prefix fullLayouts fullProgram trimPositionSource source .normal (positionScope source current.base finish) ∧
      machineRead (positionScope source current.base finish).context (positionScope source current.base finish).loans "end" = .ok (Val.nat .size finish) ∧
      machineRead (positionScope source current.base finish).context (positionScope source current.base finish).loans "pos" = .ok (Val.nat .size current.base) := by
  let start := {c with todo := .stmt RootPhysical.endSetup::.stmt RootPhysical.posSetup::c.todo}
  have src := RootPhysical.root_source view.ir.1
  have sourceView := SourceView.of_shared src view.params.source view.heap.2
  have arguments : Inputs start [("$callArgument67",u64 current.base),("$callArgument68",u64 physical)] := by
    intro pair member
    exact ready.2 pair (List.mem_cons_of_mem _ (List.mem_cons_of_mem _ member))
  have first := ExprPath.field (layouts := fullLayouts) (p := fullProgram)
    (state_read (state_read_borrow (region := "b") view.fields) (by rfl : getField (.record (stateFields current)) "base" = .ok (Val.nat .size current.base)))
  have last := ExprPath.var (layouts := fullLayouts) (p := fullProgram) (read_borrow_scalar (region := "b") physicalRead)
  obtain ⟨finish,m,checked,frameM,callersM,effectM,resultM,callSource,heapM,liveM,srcM,guarantee,other⟩ :=
    trim_call_joint helpers a start source current.base physical src (Split.live_todo view.ir.2.1 _) ordered bound
      arguments sourceView first last view.heap
  have currentM := RootPhysical.alloc_current (view.with_todo (todo := start.todo)).ir frameM callersM effectM
  have consumedM := RootPhysical.alloc_inputs (c := start) (t := m) view.irConsumed frameM effectM (by simp [RootPhysical.keep])
  have viewM := view.at_ir currentM consumedM heapM
  have nextM : m.frame.read m.state "next@5638" = .ok (u64 (RootPhysical.nextValue a physical)) :=
    (other "next@5638" (by decide)).trans (ready.2 ("next@5638",u64 (RootPhysical.nextValue a physical)) (by simp))
  have readyM : RootPhysical.Ready a current count [("next@5638",u64 (RootPhysical.nextValue a physical)),("$callResult69",u64 finish)] m := by
    refine ⟨currentM,?_⟩
    intro pair member
    simp only [List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl | rfl
    · exact consumedM _ (by simp)
    · exact nextM
    · exact resultM
  obtain ⟨p,endRun,readyP⟩ := RootPhysical.end_setup a current count (RootPhysical.nextValue a physical) finish
    {m with todo := .stmt RootPhysical.posSetup::c.todo} (RootPhysical.ready_stable _ _ readyM)
  obtain ⟨t,posRun,readyT⟩ := RootPhysical.pos_setup a current count (RootPhysical.nextValue a physical) finish
    {p with todo := c.todo} (RootPhysical.ready_stable _ _ readyP)
  have trimRun : RootPhysical.SegmentRun a RootPhysical.trimCall start .normal m := by
    refine ⟨checked,frameM,callersM,RootPhysical.alloc_restrict effectM (by intro name member; simp [RootPhysical.rootParams] at member; rcases member with rfl | rfl <;> simp [RootPhysical.keep]),?_⟩
    intro mode
    cases checked.segment with | normal _ todo _ => rw [todo]
  have run : RootPhysical.SegmentRun a RootPhysical.trimPosition c .normal t := (trimRun.seq endRun).seq posRun
  have heap : Joint.Entry.heap t source :=
    ⟨posRun.effect.memory.trans (endRun.effect.memory.trans heapM.1),
      posRun.effect.initialized.trans (endRun.effect.initialized.trans heapM.2)⟩
  have consumed : Inputs t [("consumed@5293",u64 a.n)] := by
    intro pair member
    cases List.mem_singleton.mp member
    exact readyT.2 _ (by simp)
  have beforeSource := view.at_ir readyT.1 consumed heap
  have localEffect : S6.ScanLine.LocalEffect ["end","pos"] source (positionScope source current.base finish) :=
    (S6.ScanLine.LocalEffect.bind (name := "end") (by simp)).trans (S6.ScanLine.LocalEffect.bind (by simp))
  have finalView := beforeSource.local localEffect (by decide) (by decide) (by decide) (by
    intro name member
    simp [parameterNames] at member
    rcases member with rfl | rfl | rfl | rfl | rfl | rfl | rfl <;> simp)
  have fieldsEnd : Joint.FieldEntry.state (bind source "end" false (Val.nat .size finish)) current := by
    obtain ⟨actual,read,agree⟩ := view.fields
    exact ⟨actual,(read_bind_other (by decide : "s" ≠ "end")).trans read,agree⟩
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram trimPositionSource source .normal (positionScope source current.base finish) :=
    ScanLine.Prefix.binding callSource (ScanLine.Prefix.letMut (ExprPath.field (state_read fieldsEnd (by rfl))) ScanLine.Prefix.nil)
  exact ⟨t,finish,run,guarantee.1,guarantee.2,finalView,readyT,sourcePath,
    (read_bind_other (by decide : "end" ≠ "pos")).trans (read_bind_scalar (view.params.locals "end" (by decide))),
    read_bind_scalar (view.params.locals "pos" (by decide))⟩

#print axioms trim_position_joint
end S6.LexSpans
