import Validator.Showcase.LexerCore.TemplateCall

/-!
[inferred] The template callee receives exactly the two forwarded descriptors
and inherited constant pools. Entry memory and initialization are unchanged.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — preserve descriptor provenance across template preparation.
-/
namespace Validator.Showcase.FragmentV1.Lexer
open Hoare.CoreRules
set_option maxRecDepth 4096

 theorem template_context (src : Source a c) (tokens : Tokens a c) :
    Context a (templateCallee a c dst0 dst1 begin finish scratch) := by
  have unique := nodup_of_distinct src.1.2.1
  have poolsUnique : ((c.frame.buffers.filter (·.role == .constant)).map (·.name)).Nodup :=
    List.Sublist.nodup (List.Sublist.map (fun b : Buffer => b.name) List.filter_sublist) unique
  have notB : "b" ∉ (c.frame.buffers.filter (·.role == .constant)).map (·.name) := by
    intro member
    obtain ⟨b,hb,hn⟩ := List.mem_map.mp member
    exact constant_name_ne_source src b (List.mem_filter.mp hb).1
      (role_constant_of_beq (List.mem_filter.mp hb).2) hn
  have notToks : "toks" ∉ (c.frame.buffers.filter (·.role == .constant)).map (·.name) := by
    intro member
    obtain ⟨b,hb,hn⟩ := List.mem_map.mp member
    exact constant_name_ne_tokens tokens b (List.mem_filter.mp hb).1
      (role_constant_of_beq (List.mem_filter.mp hb).2) hn
  refine ⟨src.1.1,?_,?_,src.1.2.2.2⟩
  · apply distinct_of_nodup
    change ("b" :: "toks" :: _).Nodup
    exact List.nodup_cons.mpr ⟨by simpa using notB,List.nodup_cons.mpr ⟨notToks,poolsUnique⟩⟩
  · intro b hb
    change b ∈ _ :: _ :: c.frame.buffers.filter (·.role == .constant) at hb
    rcases List.mem_cons.mp hb with rfl | hb
    · exact src.1.2.2.1 _ (buffer_member src.2)
    · rcases List.mem_cons.mp hb with rfl | hb
      · exact tokens.1.2.2.1 _ (buffer_member tokens.2)
      · exact src.1.2.2.1 _ (List.mem_filter.mp hb).1

 theorem template_source (src : Source a c) (tokens : Tokens a c) :
    Source a (templateCallee a c dst0 dst1 begin finish scratch) := by
  refine ⟨template_context src tokens,?_⟩
  simp [templateCallee,templateFrame,templateBuffers,Frame.buffer,Option.toExcept]

 theorem template_tokens (src : Source a c) (tokens : Tokens a c) :
    Tokens a (templateCallee a c dst0 dst1 begin finish scratch) := by
  refine ⟨template_context src tokens,?_⟩
  simp [templateCallee,templateFrame,templateBuffers,Frame.buffer,Option.toExcept]

 theorem template_prefix (h : TokenPrefix a c count) :
    TokenPrefix a (templateCallee a c dst0 dst1 begin finish scratch) count := h

#print axioms template_context
end Validator.Showcase.FragmentV1.Lexer
