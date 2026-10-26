import S4Shape.V2.RootJoint.Safety
import S4Shape.V2.RootMemory.SuccessAssembly
import S4Shape.V2.Root.ProgressLiteralBody

-- @ref LLP 0002.003#118-s4-the-route — close joint descriptor authority at the existing prepared root entry.
namespace S4Shape.V2.RootJoint
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
open Hoare.CoreRules
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem literal_buffer_syntax :
    shapeProgram.functions.all (fun fn => Authority.stmtSafe fn.body) = true := by
  decide +kernel

theorem bodies_safe : Authority.BodiesSafe shapeProgram := by
  intro callee fn found
  exact List.all_eq_true.mp literal_buffer_syntax fn
    (Lower.FragmentV1.Simulation.Frames.function_lookup shapeProgram callee fn found).1

theorem authority_program (authority : S4Shape.Callee.BufferAuthority lexerS3 a b) :
    S4Shape.Callee.BufferAuthority shapeProgram a b := by
  simpa only [S4Shape.Callee.BufferAuthority,Program.layout,layouts_eq,regions_eq] using authority

theorem entry_named (af av : EntryInput) (c d : Config) (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d) :
    Authority.Named shapeProgram av d.frame := by
  have input : InputContract lexerS3 av d.state.mem := by rw [← input_contract_eq]; exact contract
  have authorized : ∀ b ∈ entryBuffers lexerS3 av, S4Shape.Callee.BufferAuthority shapeProgram av b := by
    intro b member
    exact authority_program (S4Shape.Callee.entry_buffer_authority lexerS3_programContract
      (fun r member => (input.2.2.2.2.2.2.1 r member).1) member)
  have descriptors := RootMemory.InitialLookup.root_descriptors entries
  obtain ⟨_,m,valid,start⟩ := pre
  have canonical := RootSplit.Init.entry_config start
  have sourceFrame : c.frame = RootSplit.Init.frame af := by rw [canonical]; rfl
  intro b member named
  have found := buffer_of_mem (Hoare.distinct_nodup entries.variantBufferDistinct) member
  simp only [Authority.names,List.mem_cons,List.not_mem_nil,or_false] at named
  rcases named with named | named | named | named | named | named
  all_goals rw [named] at found
  · have source : c.frame.buffer "b" = .ok ⟨"b","b",.source,af.source,af.n+64,"u8",false⟩ := by rw [sourceFrame]; rfl
    have equal := found.symm.trans ((descriptors "b" (by simp)).symm.trans source)
    have bEq := Except.ok.inj equal
    rw [bEq,same.1,same.2.2.2.2.1]
    apply authorized
    simp [entryBuffers] <;> decide +kernel
  · have source : c.frame.buffer "toks" = .ok ⟨"toks","toks",.tokens,af.tokens,af.tokenCapacity,"Token",true⟩ := by rw [sourceFrame]; rfl
    have bEq := Except.ok.inj (found.symm.trans ((descriptors "toks" (by simp)).symm.trans source))
    rw [bEq,same.2.1,same.2.2.2.2.2.1]
    apply authorized
    simp [entryBuffers] <;> decide +kernel
  · have source : c.frame.buffer "refs" = .ok ⟨"refs","refs",.refusals,af.refusals,20,"Refusal",true⟩ := by rw [sourceFrame]; rfl
    have bEq := Except.ok.inj (found.symm.trans ((descriptors "refs" (by simp)).symm.trans source))
    rw [bEq,same.2.2.1]
    apply authorized
    simp [entryBuffers] <;> decide +kernel
  · have source : c.frame.buffer "levels" = .ok ⟨"levels","levels",.levels,af.scratch,5793,"Level",true⟩ := by rw [sourceFrame]; rfl
    have bEq := Except.ok.inj (found.symm.trans ((descriptors "levels" (by simp)).symm.trans source))
    rw [bEq,same.2.2.2.1]
    apply authorized
    simp [entryBuffers] <;> decide +kernel
  · have source : c.frame.buffer "saved" = .ok ⟨"saved","saved",.saved,savedBase af,5793,"Level",true⟩ := by rw [sourceFrame]; rfl
    have bEq := Except.ok.inj (found.symm.trans ((descriptors "saved" (by simp)).symm.trans source))
    rw [bEq]
    simp only [savedBase,same.2.2.2.1]
    apply authorized
    simp [entryBuffers] <;> decide +kernel
  · have poolMember : Simple.thresholdPool ∈ shapeProgram.constants := by rw [constants_eq,Simple.threshold_constants]; simp
    obtain ⟨placement,selected,descriptor,_⟩ := pools Simple.thresholdPool poolMember
    change d.frame.buffer "$threshold" = .ok ⟨"$threshold","$threshold",.constant,placement.base,309,"u8",false⟩ at descriptor
    have bEq := Except.ok.inj (found.symm.trans descriptor)
    rw [bEq]
    apply authorized
    apply List.mem_append_right
    apply List.mem_map.mpr
    refine ⟨⟨Simple.thresholdPool.name,.constant,placement.base,Simple.thresholdPool.bytes.length,
      Simple.thresholdPool.alignment,false⟩,?_,rfl⟩
    unfold poolRegions
    rw [Simple.threshold_constants]
    simp only [List.filterMap_cons,List.filterMap_nil,selected,Option.map_some,List.mem_cons,List.not_mem_nil,or_false]

theorem entry_invariant (af av : EntryInput) (c d : Config) (pre : RootPre af c)
    (entries : EntryPair LaserFragment.fn_935 shapeRoot (Public af) c d)
    (same : FragmentV1Machine.SameCaller lexerS3 af av c.state.mem d.state.mem)
    (contract : InputContract shapeProgram av d.state.mem) (pools : PoolsReady av d)
    (prepared : RootMemory.Prepared d) : Authority.Invariant shapeProgram av d := by
  refine ⟨entry_named af av c d pre entries same contract pools,?_,?_⟩
  · rw [prepared]
    intro task member
    have equal := List.mem_singleton.mp member
    subst task
    exact bodies_safe _ _ root_exact
  · rw [RootMemory.root_callers_nil entries.variantReady]
    simp

#print axioms entry_invariant
end S4Shape.V2.RootJoint
