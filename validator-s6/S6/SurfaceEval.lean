import S6.SurfaceMachine

namespace S6.Surface
open Validator.Showcase.FragmentV1

/-- Invariant/rank annotations are printed but erased for runtime meaning.
No correspondence is claimed for IR annotation failures. -/
inductive Exec (layouts : List Layout) (p : Program) : List Stmt → Context → Flow → Context → Prop where
  | machineNormal (run : MachineExec layouts p pre c .normal middle)
      (rest : Exec layouts p ss middle flow t) : Exec layouts p (pre ++ ss) c flow t
  | machineExit (run : MachineExec layouts p pre c flow t) (exit_ : flow ≠ .normal) :
      Exec layouts p pre c flow t
  | invokeRoots (arguments : CallReady layouts p fn args c caller bindings copies)
      (body : Exec layouts p fn.body (callEntry caller bindings) .normal middle)
      (copy : copyOut caller middle copies = .ok afterCall)
      (rest : Exec layouts p ss afterCall flow t) :
      Exec layouts p (.invoke fn.name args :: ss) c flow t
  | invokeRootsReturn (arguments : CallReady layouts p fn args c caller bindings copies)
      (body : Exec layouts p fn.body (callEntry caller bindings) (.returned .unit) middle)
      (copy : copyOut caller middle copies = .ok afterCall)
      (rest : Exec layouts p ss afterCall flow t) :
      Exec layouts p (.invoke fn.name args :: ss) c flow t
  | bindingCall (arguments : CallReady layouts p fn args c caller bindings copies)
      (body : Exec layouts p fn.body (callEntry caller bindings) (.returned v) middle)
      (copy : copyOut caller middle copies = .ok afterCall)
      (rest : Exec layouts p ss (afterCall.set n v) flow t) :
      Exec layouts p (.binding mutable_ n ty (.call fn.name args) :: ss) c flow t
  | letMutCall (arguments : CallReady layouts p fn args c caller bindings copies)
      (body : Exec layouts p fn.body (callEntry caller bindings) (.returned v) middle)
      (copy : copyOut caller middle copies = .ok afterCall)
      (rest : Exec layouts p ss (afterCall.set n v) flow t) :
      Exec layouts p (.letMut n (.call fn.name args) :: ss) c flow t
  | setLocalCall (arguments : CallReady layouts p fn args c caller bindings copies)
      (body : Exec layouts p fn.body (callEntry caller bindings) (.returned v) middle)
      (copy : copyOut caller middle copies = .ok afterCall)
      (rest : Exec layouts p ss (afterCall.set n v) flow t) :
      Exec layouts p (.set (.local n) (.call fn.name args) :: ss) c flow t
  | nil : Exec layouts p [] c .normal c
  | letMut (value : eval layouts p fuel c e = .ok v)
      (rest : Exec layouts p ss (c.set n v) flow t) :
      Exec layouts p (.letMut n e :: ss) c flow t
  | set (target : place layouts p fuel c pl = .ok dst)
      (value : eval layouts p fuel c e = .ok v)
      (write : dst.write c v = .ok middle)
      (rest : Exec layouts p ss middle flow t) : Exec layouts p (.set pl e :: ss) c flow t
  | addAssign (target : place layouts p fuel c pl = .ok dst)
      (lhs : dst.read c = .ok x) (rhs : eval layouts p fuel c e = .ok y)
      (sum : checkedBinary .add x y = .ok v) (write : dst.write c v = .ok middle)
      (rest : Exec layouts p ss middle flow t) : Exec layouts p (.addAssign pl e :: ss) c flow t
  | branch (test : eval layouts p fuel c e = .ok (.bool b))
      (body : Exec layouts p ((if b then yes else no) ++ ss) c flow t) :
      Exec layouts p (.branch e yes no :: ss) c flow t
  | loopFalse (test : eval layouts p fuel c e = .ok (.bool false))
      (rest : Exec layouts p ss c flow t) : Exec layouts p (.loop e inv rank body :: ss) c flow t
  | loopTrue (test : eval layouts p fuel c e = .ok (.bool true))
      (bodyRun : Exec layouts p body c .normal middle)
      (rest : Exec layouts p (.loop e inv rank body :: ss) middle flow t) :
      Exec layouts p (.loop e inv rank body :: ss) c flow t
  | binding (value : eval layouts p fuel c e = .ok v)
      (rest : Exec layouts p ss (c.set n v) flow t) :
      Exec layouts p (.binding mutable_ n type e :: ss) c flow t
  | subAssign (target : place layouts p fuel c pl = .ok dst)
      (lhs : dst.read c = .ok x) (rhs : eval layouts p fuel c e = .ok y)
      (difference : checkedBinary .sub x y = .ok v) (write : dst.write c v = .ok middle)
      (rest : Exec layouts p ss middle flow t) : Exec layouts p (.subAssign pl e :: ss) c flow t
  | earlyReturn (value : eval layouts p fuel c e = .ok v) :
      Exec layouts p (.earlyReturn e :: ss) c (.returned v) c
  | breakLoop : Exec layouts p (.breakLoop :: ss) c .breakLoop c
  | continueLoop : Exec layouts p (.continueLoop :: ss) c .continueLoop c
  | loopContinue (test : eval layouts p fuel c e = .ok (.bool true))
      (bodyRun : Exec layouts p body c .continueLoop middle)
      (rest : Exec layouts p (.loop e inv rank body :: ss) middle flow t) :
      Exec layouts p (.loop e inv rank body :: ss) c flow t
  | loopBreak (test : eval layouts p fuel c e = .ok (.bool true))
      (bodyRun : Exec layouts p body c .breakLoop middle)
      (rest : Exec layouts p ss middle flow t) :
      Exec layouts p (.loop e inv rank body :: ss) c flow t
  | loopReturn (test : eval layouts p fuel c e = .ok (.bool true))
      (bodyRun : Exec layouts p body c (.returned v) t) :
      Exec layouts p (.loop e inv rank body :: ss) c (.returned v) t
  | eraseLoopAnnotations (run : Exec layouts p (.annotatedLoop e invariants rank body :: ss) c flow t) :
      Exec layouts p (.loop e (invariants.foldr (.binary .andThen) (.num .size 0)) rank body :: ss) c flow t
  | annotatedLoop (run : Exec layouts p
      (.loop e (invariants.foldr (.binary .andThen) (.num .size 0)) rank body :: ss) c flow t) :
      Exec layouts p (.annotatedLoop e invariants rank body :: ss) c flow t
  | elseIf (run : Exec layouts p (.branch e yes [next] :: ss) c flow t) :
      Exec layouts p (.elseIf e yes next :: ss) c flow t
  | invoke (lookup : p.find? (·.name == name) = some fn)
      (arguments : capture layouts p fuel c fn.params args = .ok bindings)
      (body : Exec layouts p fn.body (callEntry c bindings) .normal middle)
      (rest : Exec layouts p ss (callExit c middle) flow t) :
      Exec layouts p (.invoke name args :: ss) c flow t
  | invokeReturn (lookup : p.find? (·.name == name) = some fn)
      (arguments : capture layouts p fuel c fn.params args = .ok bindings)
      (body : Exec layouts p fn.body (callEntry c bindings) (.returned .unit) middle)
      (rest : Exec layouts p ss (callExit c middle) flow t) :
      Exec layouts p (.invoke name args :: ss) c flow t
  | result (value : eval layouts p fuel c e = .ok v) :
      Exec layouts p [.result e] c (.returned v) c

end S6.Surface
