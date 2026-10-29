import SClean.PureTasks
import SClean.RelocatedHeap

/-!
[inferred] Extract heap purity from the already proved arbitrary-heap transport
law at identity relocation. This reuses call/return allocation proofs instead
of duplicating their memory framing one constructor at a time.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — maintain the relocated heap across non-memory IR transitions.
-/
namespace SClean.PureMemory
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem framed (c next : Config) (fixed : next = config id c.state.mem c.state.initialized c.state.accesses next) :
    next.state.mem = c.state.mem ∧ next.state.initialized = c.state.initialized ∧ next.state.accesses = c.state.accesses := by
  have memory := congrArg (fun r : Config => r.state.mem) fixed
  have initialized := congrArg (fun r : Config => r.state.initialized) fixed
  have accesses := congrArg (fun r : Config => r.state.accesses) fixed
  change next.state.mem = c.state.mem at memory
  change next.state.initialized = c.state.initialized at initialized
  change next.state.accesses = c.state.accesses at accesses
  exact ⟨memory,initialized,accesses⟩

theorem statement (p : Program) (c next : Config) (statement : Stmt)
    (eligible : PureStatements.supported statement = true) (performed : performStmt p c statement = .ok (.next next)) :
    next.state.mem = c.state.mem ∧ next.state.initialized = c.state.initialized ∧ next.state.accesses = c.state.accesses := by
  have transported := PureStatements.transport id c.state.mem c.state.initialized c.state.accesses p c statement eligible
  rw [PoolIdentity.config,performed] at transported
  have fixed : next = config id c.state.mem c.state.initialized c.state.accesses next :=
    Transition.next.inj (Except.ok.inj transported)
  exact framed c next fixed

theorem task (p : Program) (c next : Config) (item : Showcase.FragmentV1.Task)
    (eligible : PureTasks.supported item = true) (performed : perform p {c with todo := item::c.todo} = .ok (.next next)) :
    next.state.mem = c.state.mem ∧ next.state.initialized = c.state.initialized ∧ next.state.accesses = c.state.accesses := by
  have transported := PureTasks.task id c.state.mem c.state.initialized c.state.accesses p c item eligible
  rw [PoolIdentity.config {c with todo := item::c.todo},performed] at transported
  have fixed : next = config id c.state.mem c.state.initialized c.state.accesses next :=
    Transition.next.inj (Except.ok.inj transported)
  exact framed c next fixed

theorem heap (a : EntryInput) (sourcePool targetPool : Addr) (source target next : State)
    (related : RelocatedHeap.Related a sourcePool targetPool source target)
    (memory : next.mem = source.mem) (initialized : next.initialized = source.initialized) (accesses : List Access) :
    RelocatedHeap.Related a sourcePool targetPool next (PoolFrames.heap next target.mem target.initialized accesses) := by
  refine ⟨rfl,rfl,?_,related.sourceNoWrap,related.targetNoWrap,?_,related.targetInit,?_⟩
  · intro address visible
    exact ⟨(congrFun memory address).trans (related.publicBytes address visible).1,
      (congrFun initialized address).trans (related.publicBytes address visible).2⟩
  · simpa only [initializedRange,initialized] using related.sourceInit
  · simpa only [memory,PoolFrames.heap] using related.poolBytes

#print axioms statement
#print axioms task
#print axioms heap
end SClean.PureMemory
