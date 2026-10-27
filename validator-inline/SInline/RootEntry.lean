import SInline.RootInitial
import SInline.EntryProjection

-- @ref LLP 0002.003#118-s4-the-route — obtain the inlined initialization premises from the unchanged public root entry.
namespace SInline.RootEntry
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare.CoreRules
open S4Shape.V2.RootMemory
set_option maxRecDepth 32768
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false

 theorem at_entries (af : EntryInput) (c d : Config) (pre : S4Shape.RootPre af c)
    (entries : S4Shape.EntryPair LaserFragment.fn_935 inlineRoot (S4Shape.Public af) c d)
    (prepared : d.todo = [.stmt inlineRoot.body]) :
    ∃ t, Nonempty (RootPath.Prefix (rootWrites af) d t) ∧ LiveFrame inlineRoot t ∧ t.frame = d.frame ∧
      Symbolic.Agrees t.frame t.state (InitialScalar.headerEnv af) ∧ t.todo = RootCode.headTasks none ∧
      t.state.mem = (RootSplit.Init.model af d.state).mem ∧
      t.state.initialized = (RootSplit.Init.model af d.state).initialized := by
  have oldEntries := EntryProjection.root c d (S4Shape.Public af) entries
  have buffers := InitialLookup.buffers_at_entry pre
  have descriptorsOld := InitialLookup.root_descriptors oldEntries
  have descriptors : ∀ name ∈ ["b","toks","refs","levels","saved"],
      c.frame.buffer name = d.frame.buffer name := descriptorsOld
  have lengths := InitialLookup.lengths buffers descriptors
  have lookupOld := InitialLookup.lookup buffers (descriptors "levels" (by simp))
  have lookup : Hoare.StoreLookupSound inlineProgram af d.frame (RootSplit.Init.levelLookup af) := by
    refine ⟨?_,?_,?_⟩
    · simpa only [accessAddress,Program.layout,layouts_eq,S4Shape.V2.layouts_eq] using lookupOld.address
    · simpa only [AccessAllowed,RootPath.regions] using lookupOld.allowed
    · simpa only [ImmutablePreserved,RootPath.regions] using lookupOld.immutable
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
  exact RootInitial.initialized af d entries.variantReady.live (agrees_of_inputs inputsV) lengths lookup nowrap
    valid.1 valid.2.1 valid.2.2.1 prepared

#print axioms at_entries
end SInline.RootEntry
