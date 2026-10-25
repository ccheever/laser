import Validator.Showcase.LexerLeaf.Scanners.TemplatePathFacts

/-!
[inferred] Finite checked equations cover the outer scanner's branch paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — template execution certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem template_path_quotenext (a : EntryInput) (snapshot : Mem) (start limit scratch slots frames cursor : Nat) (model : Depths) (depth : Nat)
    (bounds : TemplatePathBounds a start limit scratch slots frames cursor)
    (known : model (frames-1) = some (BitVec.ofNat 32 depth))
    (byte : byteAt a snapshot cursor = 34) (hd : 1 ≤ depth) (hdepth : depth ≤ cursor-start) (more : quoteEnd a snapshot limit (cursor+1) < limit) :
    ∃ env, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok ((env,model),.normal) ∧ TemplateKnown env start limit scratch (frames) (quoteEnd a snapshot limit (cursor+1)+1) := by
  rcases bounds with ⟨hn,hs,hc,hl,hframes,hconsumed,hcap,hcap53,hslots⟩
  template_path_arithmetic a scratch slots frames cursor
  have hdepthZero : depth ≠ 0 := by omega
  have raw_byte : (snapshot (a.source+BitVec.ofNat 64 cursor)).toNat = 34 := byte
  have hquoteCursor : cursor+1 ≤ limit+1 := by omega
  have hnotdone : ¬ limit ≤ quoteEnd a snapshot limit (cursor+1) := by omega
  have qbounds := quote_end_bounds a snapshot limit (cursor+1) (by omega)
  have hsafeQuote := safe_size_add (quoteEnd a snapshot limit (cursor+1)) 1 (by omega)
  have haddQuote : BitVec.ofNat 64 (quoteEnd a snapshot limit (cursor+1)) + BitVec.ofNat 64 1 =
    BitVec.ofNat 64 (quoteEnd a snapshot limit (cursor+1)+1) := (BitVec.ofNat_add _ 1).symm
  refine ⟨_,(by template_cert),?_⟩
  template_known

#print axioms template_path_quotenext
end Validator.Showcase.FragmentV1.Lexer.Scanners
