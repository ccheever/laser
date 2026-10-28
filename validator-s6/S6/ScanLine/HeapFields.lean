import S6.ScanLine.CallScope

/-!
[inferred] Source operations alter only bytes and initialization in the shared
heap view. Its IR-private cells, allocation counter and trace remain unchanged.
This is a generic machine fact, independent of helper code or completion.
-- @ref LLP 0002.003.001#8-the-s6-pilot — recover exact caller heaps for read-only joints.
-/
namespace S6.ScanLine
open Validator Validator.Showcase.FragmentV1
open Validator.Showcase.FragmentV1.Lexer S6.Surface S6.Pilot
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
variable {m : Machine} {layouts : List Layout} {p : Surface.Program}
variable {target : Target} {context after_ : Surface.Context}

def heapPrivate (heap : State) := (heap.cells,heap.nextCell,heap.accesses)

theorem target_heap_private (written : target.write context value = .ok after_) :
    heapPrivate after_.heap = heapPrivate context.heap := by
  cases target with
  | «local» name => cases written; rfl
  | field name field =>
    simp only [Target.write] at written
    cases read : context.read name with
    | error e => simp [read,Bind.bind,Except.bind] at written
    | ok v =>
      cases v <;> simp only [read,Bind.bind,Except.bind,Pure.pure,Except.pure] at written <;> cases written
      rfl
  | memory buffer field address =>
    cases value <;> simp only [Target.write] at written <;> try cases written
    all_goals split at written <;> cases written
    all_goals rfl

theorem assignment_heap_private {input : Surface.EvalM Val}
    (written : (input >>= target.write context) = .ok after_) :
    heapPrivate after_.heap = heapPrivate context.heap := by
  obtain ⟨value,_,write⟩ := except_bind_ok written
  exact target_heap_private write

theorem restore_heap : (restoreLocal context name old).heap = context.heap := by cases old <;> rfl

theorem accept_heap : (m.accept result).context.heap = m.context.heap := by cases result <;> rfl
theorem prepare_heap : (prepareAssignment m target op rhs rest).context.heap = m.context.heap := by
  unfold prepareAssignment
  cases h : op.isSome with
  | false => rfl
  | true =>
    simp only [h,↓reduceIte]
    cases target.read m.context <;> rfl
theorem arguments_heap : (beginArguments m fn params args bindings copies reservations loans).context.heap = m.context.heap := by
  cases params <;> cases args <;> rfl
theorem after_invariants_heap : (afterInvariants m e inv rank body rest previous flow).context.heap = m.context.heap := by
  cases flow <;> rfl
theorem invariants_heap : (beginInvariants m e inv remaining rank body rest previous flow).context.heap = m.context.heap := by
  cases remaining with
  | nil => exact after_invariants_heap
  | cons e es => rfl
theorem range_heap : (beginRange m name kind lo hi old body rest).context.heap = m.context.heap := by
  unfold beginRange
  split
  · split <;> rfl
  · cases old <;> rfl

theorem statement_heap : (machineStep layouts p {m with control := .statements ss}).context.heap = m.context.heap := by
  cases ss with
  | nil => rfl
  | cons stmt rest =>
    cases stmt <;> try rfl
    all_goals simp only [machineStep,Id.run,pure]
    all_goals repeat' first
      | (solve | rfl)
      | (solve | exact invariants_heap)
      | (solve | exact prepare_heap)
      | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

theorem expression_heap : (machineStep layouts p {m with control := .expression expr}).context.heap = m.context.heap := by
  cases expr <;> try rfl
  all_goals simp only [machineStep,Id.run,pure]
  all_goals repeat' first
    | (solve | rfl)
    | (solve | exact accept_heap)
    | (solve | exact arguments_heap)
    | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

theorem value_heap_private : heapPrivate (machineStep layouts p {m with control := .value value}).context.heap =
    heapPrivate m.context.heap := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => rfl
  | cons k ks =>
    cases k <;> try rfl
    all_goals simp only [machineStep,Id.run,pure]
    all_goals repeat' first
      | (solve | rfl)
      | (solve | exact congrArg heapPrivate accept_heap)
      | (solve | exact congrArg heapPrivate prepare_heap)
      | (solve | exact congrArg heapPrivate arguments_heap)
      | (solve | exact congrArg heapPrivate invariants_heap)
      | (solve | exact congrArg heapPrivate range_heap)
      | (solve | exact target_heap_private (by assumption))
      | (solve | exact assignment_heap_private (by assumption))
      | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

theorem flow_heap : (machineStep layouts p {m with control := .flow flow}).context.heap = m.context.heap := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => rfl
  | cons k ks =>
    cases k <;> try rfl
    all_goals simp only [machineStep,Id.run,pure]
    all_goals repeat' first
      | (solve | rfl)
      | (solve | exact invariants_heap)
      | (solve | exact range_heap)
      | (solve | exact copy_out_heap (by assumption))
      | (solve | exact restore_heap)
      | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

theorem failed_heap : (machineStep layouts p {m with control := .failed error}).context.heap = m.context.heap := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  cases ks with
  | nil => rfl
  | cons k ks =>
    cases k <;> try rfl
    all_goals simp only [machineStep,Id.run,pure]
    all_goals repeat' first
      | (solve | rfl)
      | (solve | exact copy_out_heap (by assumption))
      | (solve | exact restore_heap)
      | (split <;> try simp_all only [Bind.bind,Except.bind,Pure.pure,Except.pure])

theorem machine_heap_private : heapPrivate (machineStep layouts p m).context.heap = heapPrivate m.context.heap := by
  rcases m with ⟨control,context,ks,loans,readonly⟩
  let base : Machine := ⟨.value .unit,context,ks,loans,readonly⟩
  cases control with
  | statements ss => exact congrArg heapPrivate (statement_heap (m := base))
  | expression expr => exact congrArg heapPrivate (expression_heap (m := base))
  | value value => exact value_heap_private (m := base)
  | flow flow => exact congrArg heapPrivate (flow_heap (m := base))
  | failed error => exact congrArg heapPrivate (failed_heap (m := base))

theorem path_heap_private (path : MachineSteps layouts p initial final) :
    heapPrivate final.context.heap = heapPrivate initial.context.heap := by
  induction path with
  | refl => rfl
  | next step rest ih => exact ih.trans (step ▸ machine_heap_private)

theorem body_heap_private (path : BodyPath layouts p ss s flow t) :
    heapPrivate t.context.heap = heapPrivate s.context.heap := path_heap_private (path [])

theorem heap_eq (private_ : heapPrivate a = heapPrivate b) (memory : a.mem = b.mem)
    (initialized : a.initialized = b.initialized) : a = b := by
  rcases a with ⟨cells,next,mem,init,trace⟩
  rcases b with ⟨cells',next',mem',init',trace'⟩
  obtain ⟨cellsEq,nextEq,traceEq⟩ : cells = cells' ∧ next = next' ∧ trace = trace' := by
    simpa only [heapPrivate,Prod.mk.injEq] using private_
  cases cellsEq; cases nextEq; cases traceEq; cases memory; cases initialized
  rfl

#print axioms body_heap_private
end S6.ScanLine
