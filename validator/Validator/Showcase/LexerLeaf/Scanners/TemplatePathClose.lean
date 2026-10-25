import Validator.Showcase.LexerLeaf.Scanners.TemplatePathFacts

/-!
[inferred] Finite checked equations cover the outer scanner's branch paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — template execution certificates.
-/
namespace Validator.Showcase.FragmentV1.Lexer.Scanners
open Hoare Hoare.Symbolic Simple
set_option maxRecDepth 65536
set_option maxHeartbeats 8000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

theorem template_path_close (a : EntryInput) (snapshot : Mem) (start limit scratch slots frames cursor : Nat) (model : Depths)
    (bounds : TemplatePathBounds a start limit scratch slots frames cursor)
    (known : model (frames-1) = some (0))
    (byte : byteAt a snapshot cursor = 96) (one : frames = 1) :
    ∃ env, templateExec a snapshot start limit scratch slots (quoteEnv start limit scratch frames cursor,model) templateBodyCode =
      .ok ((env,model),.returned [.bool true,u64 (cursor+1)]) := by
  subst frames
  rcases bounds with ⟨hn,hs,hc,hl,hframes,hconsumed,hcap,hcap53,hslots⟩
  let oneFrame : Nat := 1
  have hOneFrame : oneFrame = 1 := rfl
  template_path_arithmetic a scratch slots oneFrame cursor
  simp only [oneFrame] at *
  have knownZero : model 0 = some 0 := by simpa only [Nat.sub_self] using known
  have slotsPositive : 0 < slots := by omega
  have scratchRoom : scratch < scratch+slots := by omega
  have scratchCap : scratch < a.tokenCapacity := by omega
  have raw_byte : (snapshot (a.source+BitVec.ofNat 64 cursor)).toNat = 96 := byte
  refine ⟨_,(by template_cert)⟩

#print axioms template_path_close
end Validator.Showcase.FragmentV1.Lexer.Scanners
