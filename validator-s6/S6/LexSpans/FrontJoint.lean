import S6.LexSpans.FrontFirst
import S6.LexSpans.FrontTrim
import S6.LexSpans.FrontRoute

/-!
[inferred] The entire physical-line front is paired in the exact frozen IR
sequence grouping. Its source prefix ends before indent's binding; each result
retains the actual source Scope for the next outer header or snapshot stage.
-- @ref LLP 0002.003.001#8-the-s6-pilot — complete physical-line source/IR composition.
-/
namespace S6.LexSpans
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer Hoare S6.Surface S6.Pilot S6.ScanLine
set_option maxRecDepth 32768
set_option maxHeartbeats 14000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def frontSource : List Surface.Stmt := firstHalfSource ++ (trimPositionSource ++ routeSource)

theorem front_joint (helpers : Joint.HelpersReady) (view : RootView a c source current count)
    (line : current.line ≤ current.base) (inside : current.base < a.n) :
    ∃ t final flag finish next,
      RootPhysical.SegmentRun a (RootSplit.left RootSplit.body) c (if flag then .continueLoop else .normal) t ∧
      finish ≤ next ∧ next ≤ a.n ∧ current.base < next ∧
      RootView a t final (if flag then {RootPhysical.raised current with base := next} else RootPhysical.raised current) count ∧
      ScanLine.Prefix fullLayouts fullProgram frontSource source (if flag then .continueLoop else .normal) final ∧
      ((flag = true ∧ RootPhysical.Ready a {RootPhysical.raised current with base := next} count [] t) ∨
       (flag = false ∧ ∃ pos tab, current.base ≤ pos ∧ pos < finish ∧ spaceByte (byteAt a t.state.mem pos) = false ∧
         ¬(byteAt a t.state.mem pos = 47 ∧ byteAt a t.state.mem (pos+1) = 47) ∧
         RootPhysical.Ready a (RootPhysical.raised current) count (("$initializer112",u64 (pos-current.base))::RootPhysical.lineLocals pos finish next tab) t ∧
         SpaceSource a final pos finish tab ∧ machineRead final.context final.loans "next" = .ok (Val.nat .size next))) := by
  let firstBase := {c with todo := .stmt (.seq RootPhysical.trimPosition RootPhysical.routeTail)::c.todo}
  obtain ⟨m,firstScope,physical,firstRun,lower,upper,advance,firstView,firstReady,firstSource,physicalRead,nextRead⟩ :=
    first_half_joint (view.with_todo (todo := firstBase.todo)) line inside
  let trimBase := {m with todo := .stmt RootPhysical.routeTail::c.todo}
  obtain ⟨p,finish,trimRun,finishLower,finishUpper,trimView,trimReady,trimSource,endRead,posRead⟩ :=
    trim_position_joint helpers (firstView.with_todo (todo := trimBase.todo)) physical lower upper
      (RootPhysical.ready_stable _ _ firstReady) physicalRead
  have nextBound : RootPhysical.nextValue a physical ≤ a.n := by
    unfold RootPhysical.nextValue
    split <;> omega
  have nextSourceRead : machineRead (positionScope firstScope current.base finish).context
      (positionScope firstScope current.base finish).loans "next" = .ok (Val.nat .size (RootPhysical.nextValue a physical)) :=
    (read_bind_other (by decide : "next" ≠ "pos")).trans ((read_bind_other (by decide : "next" ≠ "end")).trans nextRead)
  have posWritable : ((positionScope firstScope current.base finish).readonly.contains "pos" ||
      (positionScope firstScope current.base finish).loans.contains "pos") = false :=
    writable_bind_mutable (firstView.params.locals "pos" (by decide))
  obtain ⟨t,final,flag,routeRun,finalView,routePath,routed⟩ := route_joint helpers (trimView.with_todo (todo := c.todo))
    finish (RootPhysical.nextValue a physical) finishLower (by omega) nextBound (RootPhysical.ready_stable _ _ trimReady)
      posRead endRead nextSourceRead posWritable
  have run : RootPhysical.SegmentRun a (RootSplit.left RootSplit.body) c (if flag then .continueLoop else .normal) t := by
    rw [RootPhysical.physical_front_shape]
    exact firstRun.seq (trimRun.seq routeRun)
  have sourcePath : ScanLine.Prefix fullLayouts fullProgram frontSource source (if flag then .continueLoop else .normal) final :=
    firstSource.append (trimSource.append routePath)
  have finishNext : finish ≤ RootPhysical.nextValue a physical := by
    unfold RootPhysical.nextValue
    split <;> omega
  exact ⟨t,final,flag,finish,RootPhysical.nextValue a physical,run,finishNext,nextBound,advance,finalView,sourcePath,routed⟩

#print axioms front_joint
end S6.LexSpans
