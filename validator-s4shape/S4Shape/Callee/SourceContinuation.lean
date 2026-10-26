import S4Shape.Callee.SourceSyntax

-- @ref LLP 0002.003#118-s4-the-route — structured source steps preserve the invocation's active continuation.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer
set_option maxHeartbeats 2000000

theorem endsReturn_replace (ret : EndsReturn (head :: rest))
    (replacement : taskReturns head = true → EndsReturn inserted) : EndsReturn (inserted ++ rest) := by
  rcases endsReturn_cons ret with ⟨rfl,headRet⟩ | tailRet
  · simpa only [List.append_nil] using replacement headRet
  · exact endsReturn_prepend tailRet inserted

theorem SourceActive.pop (active : SourceActive fn (task :: rest))
    (ordinary : taskReturns task = false) : SourceActive fn rest :=
  ⟨(tasksOrigin_cons active.origin).2,active.scope.2,endsReturn_tail active.returns ordinary⟩

theorem taskOrigin_of_subset (origin : TaskOrigin fn old)
    (buffers : ∀ name ∈ taskBuffers task, name ∈ taskBuffers old)
    (writes : ∀ name ∈ taskWrites task, name ∈ taskWrites old) : TaskOrigin fn task :=
  ⟨fun name member => origin.1 name (buffers name member),
    fun name member => origin.2 name (writes name member)⟩

theorem sourceActive_replace (active : SourceActive fn (head :: rest))
    (origins : ∀ task ∈ inserted, TaskOrigin fn task)
    (scope : TasksScoped (inserted ++ rest))
    (returns : taskReturns head = true → EndsReturn inserted) : SourceActive fn (inserted ++ rest) := by
  refine ⟨?_,scope,endsReturn_replace active.returns returns⟩
  intro task member
  rcases List.mem_append.mp member with member | member
  · exact origins task member
  · exact (tasksOrigin_cons active.origin).2 task member

theorem loopExit_sourceActive (active : SourceActive fn before)
    (exited : loopExit mode before = .ok after_) : SourceActive fn after_ := by
  induction before with
  | nil => cases exited
  | cons task rest ih =>
    cases task <;> try {
      apply ih
      · exact ⟨(tasksOrigin_cons active.origin).2,active.scope.2,by
          rcases endsReturn_cons active.returns with ⟨rfl,_⟩ | ret
          · cases exited
          · exact ret⟩
      · exact exited }
    case loopNext prep cond ann body rank =>
      simp only [loopExit] at exited
      cases mode <;> cases exited
      all_goals
        refine ⟨?_,?_,?_⟩
      · intro task member
        rcases List.mem_cons.mp member with rfl | member
        · apply taskOrigin_of_subset (tasksOrigin_cons active.origin).1
          · simp only [taskBuffers,annotationBuffers,clauseBuffers,List.mem_append]
            intro name member
            grind
          · simp [taskWrites]
        · exact (tasksOrigin_cons active.origin).2 task member
      · exact ⟨rfl,active.scope.2⟩
      · exact endsReturn_prepend (endsReturn_tail active.returns rfl) [_]
      · intro task member
        rcases List.mem_cons.mp member with rfl | member
        · exact (tasksOrigin_cons active.origin).1
        · exact (tasksOrigin_cons active.origin).2 task member
      · exact active.scope
      · exact endsReturn_prepend (endsReturn_tail active.returns rfl) [_]

theorem ControlStep.sourceActive (control : ControlStep fn f s before after_)
    (active : SourceActive fn before) : SourceActive fn after_ := by
  cases control with
  | skip | guard _ _ | fact _ _ | invariant _ _ | loopBreak _ _ | loopFalse _ _ =>
    exact active.pop rfl
  | breakLoop exited | continueLoop exited =>
    exact loopExit_sourceActive
      ⟨(tasksOrigin_cons active.origin).2,active.scope.2,endsReturn_tail active.returns rfl⟩ exited
  | @seq a b rest =>
    apply sourceActive_replace (inserted := [.stmt a,.stmt b]) active
    · intro task member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      all_goals apply taskOrigin_of_subset (tasksOrigin_cons active.origin).1
      all_goals simp [taskBuffers,taskWrites,syntaxBuffers,ordinaryWrites,List.mem_append]
      all_goals grind
    · simpa [TasksScoped,taskScoped,stmtScoped,hasLoop,isLoopMarker,Bool.and_eq_true,
        Bool.or_false,and_assoc] using active.scope
    · intro ret
      exact ⟨[.stmt a],.stmt b,rfl,ret⟩
  | @ite prep condition yes no rest =>
    apply sourceActive_replace (inserted := [.stmt prep,.branch condition yes no]) active
    · intro task member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      all_goals apply taskOrigin_of_subset (tasksOrigin_cons active.origin).1
      all_goals simp [taskBuffers,taskWrites,syntaxBuffers,ordinaryWrites,List.mem_append]
      all_goals grind
    · simpa [TasksScoped,taskScoped,stmtScoped,hasLoop,isLoopMarker,Bool.and_eq_true,
        Bool.or_false,and_assoc] using active.scope
    · intro ret
      exact ⟨[.stmt prep],.branch condition yes no,rfl,ret⟩
  | @whileLoop prep condition ann body rest =>
    apply sourceActive_replace (inserted := [.loopHead prep condition ann body none]) active
    · intro task member
      have eq := List.mem_singleton.mp member
      subst task
      exact (tasksOrigin_cons active.origin).1
    · exact active.scope
    · intro ret
      cases ret
  | @branch condition flag yes no rest supported tested =>
    apply sourceActive_replace (inserted := [.stmt (if flag then yes else no)]) active
    · intro task member
      have eq := List.mem_singleton.mp member
      subst task
      apply taskOrigin_of_subset (tasksOrigin_cons active.origin).1
      all_goals cases flag <;> simp [taskBuffers,taskWrites,List.mem_append]
      all_goals grind
    · have parts := active.scope
      cases flag <;> simp_all [TasksScoped,taskScoped,Bool.and_eq_true]
    · intro ret
      refine ⟨[],_,rfl,?_⟩
      cases flag <;> simp_all [taskReturns,Bool.and_eq_true]
  | @loopHead prep condition ann body previous rest supported checked =>
    apply sourceActive_replace (inserted := [.stmt prep,.loopTest prep condition ann body previous]) active
    · intro task member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      · apply taskOrigin_of_subset (tasksOrigin_cons active.origin).1
        all_goals simp [taskBuffers,taskWrites,List.mem_append]
        all_goals grind
      · exact (tasksOrigin_cons active.origin).1
    · simpa [TasksScoped,taskScoped,hasLoop,isLoopMarker,Bool.and_eq_true,
        Bool.or_false,and_assoc,and_self] using active.scope
    · intro ret
      cases ret
  | @loopTrue condition ann previous values prep body rest supported tested ready =>
    apply sourceActive_replace (inserted := [.stmt body,.loopNext prep condition ann body (values.map Int.toNat)]) active
    · intro task member
      simp only [List.mem_cons,List.not_mem_nil,or_false] at member
      rcases member with rfl | rfl
      · apply taskOrigin_of_subset (tasksOrigin_cons active.origin).1
        all_goals simp [taskBuffers,taskWrites,List.mem_append]
        all_goals grind
      · exact (tasksOrigin_cons active.origin).1
    · simpa [TasksScoped,taskScoped,hasLoop,isLoopMarker,Bool.and_eq_true,
        Bool.true_or,and_assoc,and_left_comm,and_self] using active.scope
    · intro ret
      cases ret
  | @loopNext prep condition ann body rank rest =>
    apply sourceActive_replace (inserted := [.loopHead prep condition ann body (some rank)]) active
    · intro task member
      have eq := List.mem_singleton.mp member
      subst task
      exact (tasksOrigin_cons active.origin).1
    · exact active.scope
    · intro ret
      cases ret

#print axioms loopExit_sourceActive
#print axioms ControlStep.sourceActive
end S4Shape.Callee
