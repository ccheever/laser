import Validator.Showcase.LexerLeaf.Scanners.TemplateEnv

/-!
[inferred] The nested quote scan preserves the outer scratch model and parameter reads.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — composition of nested checked loops.
-/
namespace Validator.Showcase.FragmentV1.Hoare

theorem ReadEffect.protect (h : ReadEffect names f s t) (subset : ∀ name ∈ small, name ∈ names) : ReadEffect small f s t :=
  ⟨⟨h.1.1,h.1.2.1,h.1.2.2.1,h.1.2.2.2.1,h.1.2.2.2.2.1,
    fun name hn => h.1.2.2.2.2.2 name (subset name hn)⟩,h.2⟩

end Validator.Showcase.FragmentV1.Hoare

namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
variable {start limit scratch slots committed frames cursor : Nat} {a : EntryInput} {before c : Config} {model : Depths}

theorem template_quote_step (source : Source a before) (live : Live before)
    (shape : c.frame.bindings.map (·.decl) = LaserFragment.fn_947.locals) (distinct : CellDistinct c.frame)
    (rel : TemplateRelation a before scratch slots c.frame c.state model) (scope : c.callers = before.callers)
    (input : Inputs c (quoteEnv start limit scratch frames cursor))
    (hc : cursor ≤ limit+1) (hl : limit ≤ a.n) :
    ∃ t, Checked lexerS3 a templateQuoteLoopCode c .normal [] t ∧ t.frame = c.frame ∧
      TemplateRelation a before scratch slots t.frame t.state model ∧
      Agrees t.frame t.state (quoteEnv start limit scratch frames (quoteEnd a before.state.mem limit cursor)) := by
  have facts : QuoteFrame a before.state.mem start limit scratch frames c cursor :=
    ⟨template_relation_source source rel,shape,distinct,template_relation_live live scope rel,input,
      template_relation_source_same source rel⟩
  obtain ⟨t,path,hframe,effect,result,_⟩ := quote_loop c facts hc hl
  have weaker : ReadEffect templateProtected c.frame c.state t.state := effect.protect (by
    intro name hn
    simp only [templateProtected,List.mem_cons,List.mem_nil_iff,or_false] at hn
    rcases hn with rfl|rfl|rfl <;> simp [quoteProtected])
  exact ⟨t,path,hframe,template_relation_of_read rel hframe weaker,agrees_of_inputs result.inputs⟩

#print axioms template_quote_step
end Validator.Showcase.FragmentV1.Lexer.Scanners
