import S4Shape.V2.RootMemory.InitialExecution

-- @ref LLP 0002.003#118-s4-the-route — canonical paired entry supplies every literal initialization premise without a stronger caller contract.
namespace S4Shape.V2.RootMemory.InitialExecution
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem at_entries : AtRootEntries fun af av c d _ => Prepared d →
    ∃ t, Nonempty (ByteLockstep.Prefix (rootWrites af) d t) ∧ LiveFrame shapeRoot t ∧ t.frame = d.frame ∧
      Symbolic.Agrees t.frame t.state (InitialScalar.headerEnv af) ∧ t.todo = Stages.headTasks none ∧
      t.state.mem = (RootSplit.Init.model af d.state).mem ∧
      t.state.initialized = (RootSplit.Init.model af d.state).initialized := by
  intro af av c d pre entries same contract pools prepared
  have buffers := InitialLookup.buffers_at_entry pre
  have descriptors := InitialLookup.root_descriptors entries
  have lengths := InitialLookup.lengths buffers descriptors
  have lookup := InitialLookup.lookup buffers (descriptors "levels" (by simp))
  have nowrap : af.scratch.toNat+5793*16 ≤ 2^64 := RootSplit.Init.level_nowrap buffers
  obtain ⟨_,m,valid,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have inputsF : Lexer.Inputs c (RootSplit.Init.env af) := by
    rw [canonical]
    exact RootSplit.Init.inputs af m
  have inputsV : Lexer.Inputs d (RootSplit.Init.env af) := by
    intro nv member
    simp only [RootSplit.Init.env,List.mem_cons,List.not_mem_nil,or_false] at member
    rcases member with rfl | rfl
    · rw [← entries.formals "n@4773" (by decide +kernel)]
      exact inputsF ("n@4773",u64 af.n) (by simp [RootSplit.Init.env])
    · rw [← entries.formals "tok_cap@4807" (by decide +kernel)]
      exact inputsF ("tok_cap@4807",u64 af.tokenCapacity) (by simp [RootSplit.Init.env])
  exact initialized af d entries.variantReady.live (agrees_of_inputs inputsV) lengths lookup nowrap
    valid.1 valid.2.1 valid.2.2.1 prepared

theorem header_inputs (reads : Symbolic.Agrees d.frame d.state (InitialScalar.headerEnv af)) :
    Lexer.Inputs d (RootSplit.Init.zero.values "s@5117" ++
      [("count@5214",u64 1),("n@4773",u64 af.n),("tok_cap@4807",u64 af.tokenCapacity),
       ("consumed@5293",u64 af.n)]) := by
  apply inputs_of_agrees reads
  simp [InitialScalar.headerEnv,InitialScalar.resultEnv,InitialScalar.assertEnv,RootSplit.Init.env,
    RootSplit.Init.zero,LexState.values,Symbolic.read,List.find?,Option.toExcept]

#print axioms at_entries
#print axioms header_inputs
end S4Shape.V2.RootMemory.InitialExecution
