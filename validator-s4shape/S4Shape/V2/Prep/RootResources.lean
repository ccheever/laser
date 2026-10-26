import S4Shape.V2.Prep.Footprints
import Validator.Showcase.LexerCore.RootInit.EntryFacts
import Validator.Showcase.LexerCore.RootIndentScan.Descriptors

-- @ref LLP 0002.003#118-s4-the-route — retain root source and token views at every synchronized call cut.
namespace S4Shape.Callee
open Validator Showcase.FragmentV1 Showcase.FragmentV1.Lexer Hoare
set_option backward.isDefEq.respectTransparency false

theorem root_entry_buffers (pre : RootPre a c) : RootBuffers a c := by
  obtain ⟨_,m,contract,entry⟩ := pre
  rw [RootSplit.Init.entry_config entry]
  exact RootSplit.Init.buffers contract

theorem sync_root_resources
    (i : Invocation q LaserFragment.fn_935 LaserFragment.fn_935 RootPre)
    (paired : Sync (fun a _ => rootWrites a) [] i c d) :
    RootBuffers i.af c ∧ Source i.af c ∧ Tokens i.af c ∧ Pool i.af c := by
  have initial := root_entry_buffers i.pre
  have capacity := initial.1.1.2.1
  have footprint := root_writable_footprint (p := lexerS3) ⟨rfl,rfl,rfl⟩ capacity
  have buffers : RootBuffers i.af c := ⟨context_of_effect initial.1 footprint paired.frozenEffect,
    by simpa only [paired.frozenEffect.1] using initial.2⟩
  exact ⟨buffers,RootSplit.IndentScan.root_source buffers,RootSplit.IndentScan.root_tokens buffers,
    RootSplit.IndentScan.root_pool buffers⟩

#print axioms sync_root_resources
end S4Shape.Callee
