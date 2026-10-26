import S4Homes.R4.IngressSyntax
import S4Homes.R4.ReturnSyntax

/-!
[inferred] S3's saved-link argument still identifies the terminal frame as
the root. The proved ingress syntax supplies its actual checked metadata.
-- @ref LLP 0002.003#118-s4-the-route — reuse root identification without HomeStorage.
-/
namespace Validator.Lower.FragmentV1.S4Homes.R4
open Showcase.FragmentV1
set_option Elab.async false

theorem terminal_root (p : Program) (image : Image) (a : EntryInput) (ir : Config)
    (s : FragmentV1Machine.State) (h : S4Homes.StateRel p image a ir s)
    (hc : ir.callers = []) : ir.frame.function = p.entry.function := by
  have saved := h.savedLinks
  simp only [hc,List.map_nil,SavedLinkRel] at saved
  exact saved.1

theorem terminal_context (p : Program) (candidate : AllocationCandidate) (image : Image)
    (compiled : (compiler nozeroWide).compile_with p candidate = .ok image)
    (a : EntryInput) (ir : Config) (s : FragmentV1Machine.State)
    (relation : S4Homes.StateRel p image a ir s) (hc : ir.callers = []) :
    ∃ ctx, ContextAt p image ir ctx := by
  have h := static_of_compiled p candidate image compiled
  obtain ⟨entry⟩ := ingress_syntax p candidate image compiled
  have root := terminal_root p image a ir s relation hc
  refine ⟨entry.ctx,entry.program,entry.allocation.trans h.allocationIdentity.symm,?_,?_,
    entry.frameMember,?_,entry.types,entry.locations⟩
  · rw [root]
    exact entry.root
  · exact entry.rootName.trans root.symm
  · exact entry.frameName.trans (entry.rootName.trans root.symm)

#print axioms terminal_root
#print axioms terminal_context
end Validator.Lower.FragmentV1.S4Homes.R4
