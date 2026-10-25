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

theorem template_path_braceup (a : EntryInput) (snapshot : Mem) (start limit scratch slots frames cursor : Nat) (model : Depths) (depth : Nat)
    (bounds : TemplatePathBounds a start limit scratch slots frames cursor)
    (known : model (frames-1) = some (BitVec.ofNat 32 depth))
    (byte : byteAt a snapshot cursor = 123) (hd : 1 ≤ depth) (hdepth : depth ≤ cursor-start) :
    ∃ env, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok ((env,setDepth model (frames-1) (BitVec.ofNat 32 (depth+1))),.normal) ∧ TemplateKnown env start limit scratch (frames) (cursor+1) := by
  rcases bounds with ⟨hn,hs,hc,hl,hframes,hconsumed,hcap,hcap53,hslots⟩
  template_path_arithmetic a scratch slots frames cursor
  have hdepthZero : depth ≠ 0 := by omega
  have raw_byte : (snapshot (a.source+BitVec.ofNat 64 cursor)).toNat = 123 := byte
  have hdepthsafe := safe_u32_add depth 1 (by omega)
  have hdepthadd : BitVec.ofNat 32 depth + BitVec.ofNat 32 1 = BitVec.ofNat 32 (depth+1) := (BitVec.ofNat_add depth 1).symm
  refine ⟨_,(by template_cert),?_⟩
  template_known

#print axioms template_path_braceup
end Validator.Showcase.FragmentV1.Lexer.Scanners
