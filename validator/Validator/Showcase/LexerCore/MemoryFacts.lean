import Validator.Showcase.LexerCore.Contracts
import Validator.Showcase.LexerCore.Rules.Immutable

/-!
[inferred] Helper writes may alter tokens or template scratch while preserving
the contractual source, padding and pools. Initialization grows monotonically.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — retain caller context across bounded mutable effects.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
variable {a : EntryInput} {before after : Config}

theorem context_of_immutable (context : Context a before) (frame : after.frame = before.frame)
    (initialized : ∀ addr, before.state.initialized addr = true → after.state.initialized addr = true)
    (immutable : ImmutablePreserved lexerS3 a before.state.mem after.state.mem) : Context a after := by
  refine ⟨input_contract_preserved context.1 (by decide) immutable,
    by simpa only [frame] using context.2.1,
    by simpa only [frame] using context.2.2.1,?_⟩
  intro addr entry
  exact initialized addr (context.2.2.2 addr entry)

theorem source_of_immutable (source : Source a before) (frame : after.frame = before.frame)
    (initialized : ∀ addr, before.state.initialized addr = true → after.state.initialized addr = true)
    (immutable : ImmutablePreserved lexerS3 a before.state.mem after.state.mem) : Source a after :=
  ⟨context_of_immutable source.1 frame initialized immutable,by simpa only [frame] using source.2⟩

theorem tokens_of_immutable (tokens : Tokens a before) (frame : after.frame = before.frame)
    (initialized : ∀ addr, before.state.initialized addr = true → after.state.initialized addr = true)
    (immutable : ImmutablePreserved lexerS3 a before.state.mem after.state.mem) : Tokens a after :=
  ⟨context_of_immutable tokens.1 frame initialized immutable,by simpa only [frame] using tokens.2⟩

theorem pool_of_immutable (pool : Pool a before) (frame : after.frame = before.frame)
    (initialized : ∀ addr, before.state.initialized addr = true → after.state.initialized addr = true)
    (immutable : ImmutablePreserved lexerS3 a before.state.mem after.state.mem) : Pool a after :=
  ⟨context_of_immutable pool.1 frame initialized immutable,by simpa only [frame] using pool.2⟩

#print axioms context_of_immutable
#print axioms source_of_immutable
#print axioms tokens_of_immutable
#print axioms pool_of_immutable
end Validator.Showcase.FragmentV1.Lexer
