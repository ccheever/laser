import SDscan.Split.InlineIdent.ScalarHelper.SourcePath

/-! [inferred] Actual inline prefixes provide the complete scalar scan context.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — derive frame separation and descriptor bounds from the admitted original execution.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_source_outside (a : EntryInput) (memory : Mem) (contract : InputContract lexerS3 a memory)
    (offset : Nat) (bound : offset < a.n+64) : OutsidePrivate a.frames (a.source+BitVec.ofNat 64 offset) := by
  have separate := privateFrameRegion_disjoint contract (SDscan.Contract.source_member a)
    (by change BufferRole.source ≠ .frames; decide)
  have nowrap := SDscan.Contract.source_noWrap a memory contract
  change a.source.toNat+(a.n+64) ≤ 2^64 at nowrap
  have numeric := Lower.add_toNat a.source offset (by omega)
  change a.frames.toNat+25904 ≤ a.source.toNat ∨ a.source.toNat+(a.n+64) ≤ a.frames.toNat at separate
  intro inside
  rw [numeric] at inside
  rcases separate with first | last <;> omega

theorem scalar_context_initial (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (pc : (Word.execute head old.target).machine.pc = old.a.imageBase+7328) :
    ScalarContext old.a (Word.execute head old.target).machine.mem
      ((Word.execute head old.target).machine.x 10).toNat (Word.execute head old.target)
      ((Word.execute head old.target).machine.x 11).toNat := by
  have facts := origin_helper_prefix old head tail instruction split pc
  have base := origin_prefix_base old head (instruction::tail) split
  refine ⟨?_,facts.limitBound,old.entry.frameNoWrap,base,?_,?_,facts.source,facts.length,?_,?_⟩
  · have maximum : old.a.n ≤ 16777214 := old.contract.1
    omega
  · simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  · simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  · intros; rfl
  · exact scalar_source_outside old.a old.memory old.contract

#print axioms scalar_context_initial
end SDscan.Split.InlineIdent.ScalarHelper
