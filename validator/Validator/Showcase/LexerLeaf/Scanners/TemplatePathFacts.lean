import Validator.Showcase.LexerLeaf.Scanners.TemplateCertificates
import Validator.Showcase.LexerLeaf.Scanners.TemplateQuoteBounds
import Validator.Showcase.FragmentV1Rules.Arithmetic32

/-!
[inferred] Shared arithmetic premises for all outer template paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — finite tail capacity bounds address and counter guards.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
variable {a : EntryInput} {start limit scratch slots frames cursor : Nat}

def TemplatePathBounds (a : EntryInput) (start limit scratch slots frames cursor : Nat) : Prop :=
  a.n ≤ 16777214 ∧ start+1 ≤ cursor ∧ cursor < limit ∧ limit ≤ a.n ∧ 1 ≤ frames ∧ frames ≤ cursor-start ∧
    scratch+slots ≤ a.tokenCapacity ∧ a.tokenCapacity < 2^53 ∧ limit-start ≤ slots

theorem template_path_bounds (source : Source a before) (model : TemplateModel start limit cursor frames depths)
    (tail : TemplateTail a committed scratch slots) (room : limit-start ≤ slots) (more : cursor < limit) (hl : limit ≤ a.n) :
    TemplatePathBounds a start limit scratch slots frames cursor :=
  ⟨source.1.1.1,model.1,more,hl,model.2.2.1,model.2.2.2.2.1,tail.2.1,tail.2.2,room⟩

macro "template_path_arithmetic" a:ident sc:ident sl:ident fr:ident cu:ident : tactic => `(tactic| (
  have hsourceIndex : $cu < ($a).n+64 := by omega
  have hsourceNext : $cu+1 < ($a).n+64 := by omega
  have htopLower : $sc ≤ $sc+$fr-1 := by omega
  have htopUpper : $sc+$fr-1 < $sc+$sl := by omega
  have htopCapacity : $sc+$fr-1 < ($a).tokenCapacity := by omega
  have hpushLower : $sc ≤ $sc+$fr := by omega
  have hpushUpper : $sc+$fr < $sc+$sl := by omega
  have hsafeCursor1 := safe_size_add $cu 1 (by omega)
  have hsafeCursor11 := safe_size_add ($cu+1) 1 (by omega)
  have hplusCursor11 : BitVec.ofNat 64 ($cu+1) + BitVec.ofNat 64 1 = BitVec.ofNat 64 ($cu+2) := (BitVec.ofNat_add ($cu+1) 1).symm
  have hsafeCursor2 := safe_size_add $cu 2 (by omega)
  have hsafeScratch := safe_size_add $sc $fr (by omega)
  have hsafeTop := safe_size_sub ($sc+$fr) 1 (by omega) (by omega)
  have hsafeFramesDown := safe_size_sub $fr 1 (by omega) (by omega)
  have hsafeFramesUp := safe_size_add $fr 1 (by omega)
  have hplusCursor1 : BitVec.ofNat 64 $cu + BitVec.ofNat 64 1 = BitVec.ofNat 64 ($cu+1) := (BitVec.ofNat_add $cu 1).symm
  have hplusCursor2 : BitVec.ofNat 64 $cu + BitVec.ofNat 64 2 = BitVec.ofNat 64 ($cu+2) := (BitVec.ofNat_add $cu 2).symm
  have hplusScratch : BitVec.ofNat 64 $sc + BitVec.ofNat 64 $fr = BitVec.ofNat 64 ($sc+$fr) := (BitVec.ofNat_add $sc $fr).symm
  have hminusTop := ofNat64_sub ($sc+$fr) 1 (by omega) (by omega)
  have hminusFrame := ofNat64_sub $fr 1 (by omega) (by omega)
  have hplusFrame : BitVec.ofNat 64 $fr + BitVec.ofNat 64 1 = BitVec.ofNat 64 ($fr+1) := (BitVec.ofNat_add $fr 1).symm
  have hkey : $sc+$fr-1-$sc = $fr-1 := by omega))

end Validator.Showcase.FragmentV1.Lexer.Scanners
