import S6.ScanLine.ResultShape.Operations

/-!
[inferred] Statement continuations carry only the captured result shape.
Contexts and permissions are arbitrary and are retained by the actual machine.
-- @ref LLP 0002.003.001#8-the-s6-pilot — generic source return-shape preservation.
-/
namespace S6.ScanLine.ResultShape
open Validator.Showcase.FragmentV1 S6.Surface
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
variable {layouts : List Layout} {p : Surface.Program} {m : Machine}

theorem begin_arguments_safe (stack : ExprStack root mode .any m.stack) :
    SafeMachine root (beginArguments m fn params args bindings copies reservations loans) := by
  cases params <;> cases args
  · exact .statements (mode := .any) (by simp only [BodyShape]) (.callReturn stack)
  · exact .failed
  · exact .failed
  · exact .expression .any (.argument stack)

theorem after_invariants_safe (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest)
    (stack : StmtStack root mode m.stack) :
    SafeMachine root (afterInvariants m condition inv rank body rest previous flow) := by
  cases flow with
  | breakLoop => exact .statements restCode stack
  | _ => exact .expression .any (.whileTest bodyCode restCode stack)

theorem begin_invariants_safe (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest)
    (fits : ∀ v, flow = .returned v → mode.holds v) (stack : StmtStack root mode m.stack) :
    SafeMachine root (beginInvariants m condition inv remaining rank body rest previous flow) := by
  cases remaining with
  | nil => exact after_invariants_safe bodyCode restCode stack
  | cons e es => exact .expression .any (.whileInvariant bodyCode restCode fits stack)

theorem begin_range_safe (bodyCode : BodyShape mode body) (restCode : BodyShape mode rest)
    (stack : StmtStack root mode m.stack) : SafeMachine root (beginRange m name kind lo hi old body rest) := by
  unfold beginRange
  split
  · split
    · exact .failed
    · exact .statements bodyCode (.rangeBody bodyCode restCode stack)
  · exact .statements restCode stack

theorem prepare_assignment_safe (restCode : BodyShape mode rest) (stack : StmtStack root mode m.stack) :
    SafeMachine root (prepareAssignment m target op rhs rest) := by
  unfold prepareAssignment
  cases h : op.isSome with
  | false => exact .expression .any (.assignment restCode stack)
  | true =>
    simp only [h,↓reduceIte]
    split
    · exact .failed
    · exact .expression .any (.assignment restCode stack)

theorem statement_step (code : BodyShape mode body) (stack : StmtStack root mode m.stack) :
    SafeMachine root (machineStep layouts p {m with control := .statements body}) := by
  cases body with
  | nil => exact .flow (by intro v h; cases h) stack
  | cons stmt rest =>
    have parts := body_cons code
    have restCode := parts.2
    cases stmt with
    | letMut name value => exact .expression .any (.binding restCode stack)
    | binding mutable_ name type value => exact .expression .any (.binding restCode stack)
    | assert_ e => exact .expression .any (.assertion restCode stack)
    | invoke name args => exact .expression .any (.discard restCode stack)
    | earlyReturn e => exact .expression (return_shape parts.1) (.returnValue stack)
    | result e =>
      cases rest
      · exact .expression (result_shape parts.1) (.returnValue stack)
      · exact .failed
    | breakLoop | continueLoop => exact .flow (by intro v h; cases h) stack
    | branch e yes no =>
      exact .expression .any (.branch (branch_shape parts.1).1 (branch_shape parts.1).2 restCode stack)
    | elseIf e yes next =>
      exact .expression .any (.branch (elseIf_shape parts.1).1 (body_single (elseIf_shape parts.1).2) restCode stack)
    | loop e inv rank loopBody =>
      simp only [machineStep,Id.run,pure]
      apply begin_invariants_safe (flow := .normal)
      · exact loop_shape parts.1
      · exact restCode
      · intro v h; cases h
      · exact stack
    | annotatedLoop e inv rank loopBody =>
      exact begin_invariants_safe (flow := .normal) (annotated_shape parts.1) restCode (by intro v h; cases h) stack
    | forRange name lo hi loopBody => exact .expression .any (.rangeLo (range_shape parts.1) restCode stack)
    | set place e | addAssign place e | subAssign place e =>
      cases place with
      | «local» name =>
        simp only [machineStep,Id.run,pure]
        split
        · exact .failed
        · apply prepare_assignment_safe
          · exact restCode
          · exact stack
      | field name field =>
        simp only [machineStep,Id.run,pure]
        split
        · exact .failed
        · split
          · exact .failed
          · apply prepare_assignment_safe
            · exact restCode
            · exact stack
      | element buffer index field => exact .expression .any (.placeIndex restCode stack)

end S6.ScanLine.ResultShape
