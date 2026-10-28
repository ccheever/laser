import SClean.PoolConfig

/-!
[inferred] Whole call preparation commutes with pool relocation and an explicit
heap replacement. This includes recursion checks, frame allocation, argument
reservations, implicit constant forwarding, and the suspended caller record.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — lift constant-pool address transport through actual call preparation.
-/
namespace SClean.PoolCallPreparation
open Validator Showcase.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem prepare (move : Addr → Addr) (memory : Mem) (initialized : Addr → Bool) (accesses : List Access)
    (p : Program) (c : Config) (destinations : List Name) (name : Name) (arguments : List CallArg) :
    prepareCall p (config move memory initialized accesses c) destinations name arguments =
      (prepareCall p c destinations name arguments).map (config move memory initialized accesses) := by
  simp only [prepareCall,config,caller,frame,List.any_map,Function.comp_def]
  split
  · rfl
  · cases found : p.function name with
    | error message => rfl
    | ok fn =>
      simp only [found,Bind.bind,Except.bind]
      split
      · rfl
      · have bindings : (destinations.mapM (frame move c.frame).binding : EvalM (List Binding)) = destinations.mapM c.frame.binding := rfl
        unfold frame at bindings
        rw [bindings]
        cases targets : (destinations.mapM c.frame.binding : EvalM (List Binding)) with
        | error message => rfl
        | ok targets =>
          simp only [targets,Bind.bind,Except.bind]
          split
          · rfl
          · rw [PoolFrames.allocate move fn c.state memory initialized accesses]
            cases allocated : allocateFrame fn c.state with
            | error message => rfl
            | ok pair =>
              obtain ⟨newFrame,newState⟩ := pair
              simp only [allocated,Except.map,Bind.bind,Except.bind]
              have args := PoolCalls.args move c.frame ({callee := newFrame,state := newState} : Prepared)
                memory initialized accesses fn.params arguments
              rw [show ({callee := frame move newFrame,state := heap newState memory initialized accesses} : Prepared) =
                PoolCalls.prepared move memory initialized accesses {callee := newFrame,state := newState} from rfl]
              unfold frame at args
              rw [args]
              cases prepared : prepareArgs c.frame {callee := newFrame,state := newState} fn.params arguments with
              | error message => rfl
              | ok ready =>
                simp only [prepared,Except.map,Bind.bind,Except.bind,PoolCalls.prepared,PoolFrames.constant_filter]
                simp only [frame,List.filter_map,List.any_map,Function.comp_def,buffer]
                split
                · rfl
                · simp only [Pure.pure,Except.pure,config,frame,caller,List.map_append,List.map_cons,List.map_nil]

#print axioms prepare
end SClean.PoolCallPreparation
