import Validator.Showcase.LexerCore.Rules.Locals

/-!
[inferred] Forget protected names when composing a more precise scalar prefix
with a function's public parameter footprint.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — compositional local read preservation.
-/
namespace Validator.Showcase.FragmentV1.Hoare.CoreRules
 theorem LocalEffect.restrict (h : LocalEffect f larger s t)
    (subset : ∀ n ∈ smaller, n ∈ larger) : LocalEffect f smaller s t :=
  ⟨h.1,h.2.1,h.2.2.1,h.2.2.2.1,h.2.2.2.2.1,fun n member => h.2.2.2.2.2 n (subset n member)⟩
end Validator.Showcase.FragmentV1.Hoare.CoreRules
