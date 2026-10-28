import S6.LexSpans.Schema.Memory

/-!
[inferred] Generic statement transitions preserve the endpoint closure's source
value family. This establishes no execution or completion of any helper.
-- @ref LLP 0002.003.001#8-the-s6-pilot — source kind bookkeeping through statements and calls.
-/
namespace S6.LexSpans.Schema
open Validator Validator.Showcase.FragmentV1 S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
variable {m : Machine}

theorem stack_nil : StackOK [] := by intro k h; cases h

theorem stack_cons (head : kontOK k) (tail : StackOK ks) : StackOK (k::ks) := by
  intro next member
  rcases List.mem_cons.mp member with rfl | member
  · exact head
  · exact tail next member

theorem stack_parts (stack : StackOK (k::ks)) : kontOK k ∧ StackOK ks :=
  ⟨stack k (by simp),fun next member => stack next (by simp [member])⟩

theorem body_append (left : bodyOK xs = true) (right : bodyOK ys = true) : bodyOK (xs++ys) = true := by
  induction xs with
  | nil => exact right
  | cons x xs ih =>
    simp only [List.cons_append,bodyOK,Bool.and_eq_true] at left ⊢
    exact ⟨left.1,ih left.2⟩

theorem next_ok (context : ContextOK m.context) (stack : StackOK m.stack) (control : controlOK current) :
    MachineOK (m.next current) := ⟨context,control,stack⟩

theorem push_ok (context : ContextOK m.context) (stack : StackOK m.stack)
    (head : kontOK k) (expr : exprOK e = true) : MachineOK (m.push k e) :=
  ⟨context,expr,stack_cons head stack⟩

theorem failed_ok (context : ContextOK m.context) (stack : StackOK m.stack) :
    MachineOK (m.next (.failed error)) := ⟨context,True.intro,stack⟩

theorem accept_ok (context : ContextOK m.context) (stack : StackOK m.stack)
    (typed : ∀ value, result = .ok value → ValueOK value) : MachineOK (m.accept result) := by
  cases result with
  | error error => exact failed_ok context stack
  | ok value => exact next_ok context stack (typed value rfl)

theorem begin_arguments (context : ContextOK m.context) (stack : StackOK m.stack)
    (code : bodyOK fn.body = true) (argsCode : argsOK args = true) (bound : BindingsOK bindings) :
    MachineOK (beginArguments m fn params args bindings copies reservations loans) := by
  cases params <;> cases args
  · exact ⟨context_call bound,code,stack_cons context stack⟩
  · exact failed_ok context stack
  · exact failed_ok context stack
  · simp only [argsOK,Bool.and_eq_true] at argsCode
    exact push_ok context stack ⟨code,argsCode.2,bound⟩ argsCode.1

theorem after_invariants (context : ContextOK m.context) (stack : StackOK m.stack)
    (code : loopOK e inv rank body rest) :
    MachineOK (afterInvariants m e inv rank body rest previous flow) := by
  cases flow with
  | breakLoop => exact next_ok context stack code.2.2.2.2
  | _ => exact push_ok context stack code code.1

theorem begin_invariants (context : ContextOK m.context) (stack : StackOK m.stack)
    (code : loopOK e inv rank body rest) (remainingCode : argsOK remaining = true) (flowCode : FlowOK flow) :
    MachineOK (beginInvariants m e inv remaining rank body rest previous flow) := by
  cases remaining with
  | nil => exact after_invariants context stack code
  | cons clause remaining =>
    simp only [argsOK,Bool.and_eq_true] at remainingCode
    exact push_ok context stack ⟨code,remainingCode.2,flowCode⟩ remainingCode.1

theorem begin_range (context : ContextOK m.context) (stack : StackOK m.stack)
    (kindOK : unsignedKind kind = true) (oldOK : OptionOK old)
    (bodyCode : bodyOK body = true) (restCode : bodyOK rest = true) :
    MachineOK (beginRange m name kind lo hi old body rest) := by
  unfold beginRange
  split
  · split
    · exact failed_ok context stack
    · exact ⟨context_set context (checked_ok kindOK (by assumption)),bodyCode,
        stack_cons ⟨kindOK,oldOK,bodyCode,restCode⟩ stack⟩
  · exact ⟨context_restore context oldOK,restCode,stack⟩

theorem prepare_assignment (context : ContextOK m.context) (stack : StackOK m.stack)
    (targetOK : TargetOK target op) (rhsCode : exprOK rhs = true) (restCode : bodyOK rest = true) :
    MachineOK (prepareAssignment m target op rhs rest) := by
  unfold prepareAssignment
  cases h : op.isSome with
  | false => exact push_ok context stack ⟨targetOK,True.intro,by cases target <;> simp_all [LhsOK],restCode⟩ rhsCode
  | true =>
    simp only [h,↓reduceIte]
    split
    · exact failed_ok context stack
    · exact push_ok context stack ⟨targetOK,target_read context targetOK (by assumption),target_lhs context (by assumption),restCode⟩ rhsCode

theorem statement_step (context : ContextOK m.context) (stack : StackOK m.stack) (code : bodyOK ss = true) :
    MachineOK (machineStep fullLayouts fullProgram {m with control := .statements ss}) := by
  cases ss with
  | nil => exact next_ok context stack True.intro
  | cons stmt rest =>
    simp only [bodyOK,Bool.and_eq_true] at code
    obtain ⟨stmtCode,restCode⟩ := code
    cases stmt with
    | letMut name value => exact push_ok context stack restCode stmtCode
    | binding mutable_ name type value => exact push_ok context stack restCode stmtCode
    | assert_ value => exact push_ok context stack restCode stmtCode
    | invoke name args => exact push_ok context stack restCode stmtCode
    | earlyReturn value => exact push_ok context stack True.intro stmtCode
    | result value =>
      cases rest
      · exact push_ok context stack True.intro stmtCode
      · exact failed_ok context stack
    | breakLoop | continueLoop => exact next_ok context stack True.intro
    | branch test yes no =>
      simp only [stmtOK,Bool.and_eq_true] at stmtCode
      exact push_ok context stack ⟨stmtCode.1.2,stmtCode.2,restCode⟩ stmtCode.1.1
    | elseIf test yes next =>
      simp only [stmtOK,Bool.and_eq_true] at stmtCode
      exact push_ok context stack ⟨stmtCode.1.2,by simpa only [bodyOK,Bool.and_true] using stmtCode.2,restCode⟩ stmtCode.1.1
    | loop test inv rank body =>
      simp only [stmtOK,Bool.and_eq_true] at stmtCode
      exact begin_invariants (inv := [inv]) (remaining := [inv]) (flow := .normal) context stack ⟨stmtCode.1.1.1,by simpa only [argsOK,Bool.and_true] using stmtCode.1.1.2,stmtCode.1.2,stmtCode.2,restCode⟩
        (by simpa only [argsOK,Bool.and_true] using stmtCode.1.1.2) True.intro
    | annotatedLoop test inv rank body =>
      simp only [stmtOK,Bool.and_eq_true] at stmtCode
      exact begin_invariants context stack ⟨stmtCode.1.1.1,stmtCode.1.1.2,stmtCode.1.2,stmtCode.2,restCode⟩ stmtCode.1.1.2 True.intro
    | forRange name lo hi body =>
      simp only [stmtOK,Bool.and_eq_true] at stmtCode
      exact push_ok context stack ⟨stmtCode.1.2,stmtCode.2,restCode⟩ stmtCode.1.1
    | set place rhs | addAssign place rhs | subAssign place rhs =>
      simp only [stmtOK,Bool.and_eq_true] at stmtCode
      obtain ⟨⟨placeCode,modeCode⟩,rhsCode⟩ := stmtCode
      cases place with
      | «local» name =>
        simp only [machineStep,Id.run,pure]
        split
        · exact failed_ok context stack
        · exact prepare_assignment context stack True.intro rhsCode restCode
      | field name field =>
        simp only [machineStep,Id.run,pure]
        split
        · exact failed_ok context stack
        · split
          · exact failed_ok context stack
          · exact prepare_assignment context stack (by
            refine ⟨by simpa [placeOK] using placeCode,?_⟩
            simpa [modeOK,List.contains_iff_mem,Bool.or_eq_true,Bool.not_eq_true,beq_iff_eq] using modeCode) rhsCode restCode
      | element buffer index field => exact push_ok context stack ⟨rhsCode,restCode⟩ placeCode

end S6.LexSpans.Schema
