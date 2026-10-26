import S4Shape.Callee.ReplaySyntax
import S4Shape.Callee.ControlNext

-- @ref LLP 0002.003#118-s4-the-route — source continuations retain syntax provenance and a return above the entry tail.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer

/-- Preparation is outside its loop; the body has its own active marker. -/
def stmtScoped (looped : Bool) : Stmt → Bool
  | .breakLoop | .continueLoop => looped
  | .seq a b => stmtScoped looped a && stmtScoped looped b
  | .ite prep _ yes no => stmtScoped looped prep && stmtScoped looped yes && stmtScoped looped no
  | .while prep _ _ body => stmtScoped looped prep && stmtScoped true body
  | _ => true

/-- A final return is sufficient; this deliberately small certificate does not
try to recognize every semantically returning body. -/
def tailReturn : Stmt → Bool
  | .ret _ => true
  | .seq _ b => tailReturn b
  | .ite _ _ yes no => tailReturn yes && tailReturn no
  | _ => false

def taskReturns : Task → Bool
  | .stmt stmt => tailReturn stmt
  | .branch _ yes no => tailReturn yes && tailReturn no
  | _ => false

def isLoopMarker : Task → Bool
  | .loopNext .. => true
  | _ => false

def hasLoop (tasks : List Task) : Bool := tasks.any isLoopMarker

def taskScoped (looped : Bool) : Task → Bool
  | .stmt stmt => stmtScoped looped stmt
  | .branch _ yes no => stmtScoped looped yes && stmtScoped looped no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    stmtScoped looped prep && stmtScoped true body
  | .loopBreak _ => true

def taskBuffers : Task → List Name
  | .stmt stmt => syntaxBuffers stmt
  | .branch cond yes no => V2.ScanValues.exprBuffers cond ++ syntaxBuffers yes ++ syntaxBuffers no
  | .loopHead prep cond ann body _ | .loopTest prep cond ann body _ | .loopNext prep cond ann body _ =>
    syntaxBuffers prep ++ V2.ScanValues.exprBuffers cond ++ annotationBuffers ann ++ syntaxBuffers body
  | .loopBreak ann => clauseBuffers ann.invariants

def taskWrites : Task → List Name
  | .stmt stmt => ordinaryWrites stmt
  | .branch _ yes no => ordinaryWrites yes ++ ordinaryWrites no
  | .loopHead prep _ _ body _ | .loopTest prep _ _ body _ | .loopNext prep _ _ body _ =>
    ordinaryWrites prep ++ ordinaryWrites body
  | .loopBreak _ => []

def TaskOrigin (fn : Function) (task : Task) : Prop :=
  (∀ name ∈ taskBuffers task, name ∈ syntaxBuffers fn.body) ∧
  (∀ name ∈ taskWrites task, name ∈ ordinaryWrites fn.body)

def TasksOrigin (fn : Function) (tasks : List Task) : Prop :=
  ∀ task ∈ tasks, TaskOrigin fn task

def TasksScoped : List Task → Prop
  | [] => True
  | task :: rest => taskScoped (hasLoop rest) task = true ∧ TasksScoped rest

def EndsReturn (tasks : List Task) : Prop :=
  ∃ before task, tasks = before ++ [task] ∧ taskReturns task = true

structure SourceActive (fn : Function) (tasks : List Task) : Prop where
  origin : TasksOrigin fn tasks
  scope : TasksScoped tasks
  returns : EndsReturn tasks

theorem endsReturn_nonempty (ret : EndsReturn tasks) : tasks ≠ [] := by
  obtain ⟨before,task,rfl,_⟩ := ret
  simp

theorem endsReturn_cons (ret : EndsReturn (task :: rest)) :
    (rest = [] ∧ taskReturns task = true) ∨ EndsReturn rest := by
  obtain ⟨before,last,shape,returns⟩ := ret
  cases before with
  | nil => exact Or.inl ⟨(List.cons.inj shape).2,(List.cons.inj shape).1 ▸ returns⟩
  | cons head before => exact Or.inr ⟨before,last,(List.cons.inj shape).2,returns⟩

theorem endsReturn_prepend (ret : EndsReturn tasks) (before : List Task) : EndsReturn (before ++ tasks) := by
  obtain ⟨init,task,rfl,ret⟩ := ret
  exact ⟨before ++ init,task,by simp only [List.append_assoc],ret⟩

theorem endsReturn_tail (ret : EndsReturn (task :: rest)) (ordinary : taskReturns task = false) :
    EndsReturn rest := by
  rcases endsReturn_cons ret with ⟨_,returned⟩ | ret
  · rw [ordinary] at returned
    cases returned
  · exact ret

theorem sourceActive_initial (scope : stmtScoped false fn.body = true)
    (returns : tailReturn fn.body = true) : SourceActive fn [.stmt fn.body] := by
  refine ⟨?_,⟨scope,trivial⟩,⟨[],.stmt fn.body,rfl,returns⟩⟩
  intro task member
  have same := List.mem_singleton.mp member
  subst task
  exact ⟨fun _ h => h,fun _ h => h⟩

theorem tasksOrigin_cons (origin : TasksOrigin fn (task :: rest)) :
    TaskOrigin fn task ∧ TasksOrigin fn rest :=
  ⟨origin task (by simp),fun t member => origin t (by simp [member])⟩

theorem hasLoop_exit (existsLoop : hasLoop rest = true) (mode : Bool) :
    ∃ after_, loopExit mode rest = .ok after_ := by
  induction rest with
  | nil => cases existsLoop
  | cons task rest ih =>
    cases task <;> try {apply ih; simpa [hasLoop,isLoopMarker] using existsLoop}
    case loopNext prep cond ann body rank => exact ⟨_,rfl⟩

#print axioms sourceActive_initial
#print axioms hasLoop_exit
end S4Shape.Callee
