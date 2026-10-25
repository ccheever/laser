import Validator.Showcase.LexerLeaf.Scanners.TemplateCertificates

/-!
[inferred] A backslash skips two bytes and transfers to the real outer-loop marker.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — checked template escape path.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 16384
set_option maxHeartbeats 6000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem template_escape (a : EntryInput) (snapshot : Mem) (start limit scratch slots frames cursor : Nat) (model : Depths)
    (hn : a.n ≤ 16777214) (hc : cursor < limit) (hl : limit ≤ a.n)
    (byte : byteAt a snapshot cursor = 92) :
    ∃ env, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok ((env,model),.continueLoop) ∧ TemplateKnown env start limit scratch frames (cursor+2) := by
  have rawByte : (snapshot (a.source+BitVec.ofNat 64 cursor)).toNat = 92 := byte
  have hindex : cursor < a.n+64 := by omega
  have hsafe := safe_size_add cursor 2 (by omega)
  have hadd : BitVec.ofNat 64 cursor + BitVec.ofNat 64 2 = BitVec.ofNat 64 (cursor+2) := (BitVec.ofNat_add cursor 2).symm
  refine ⟨_,(by template_cert),?_⟩
  template_known

#print axioms template_escape
end Validator.Showcase.FragmentV1.Lexer.Scanners
