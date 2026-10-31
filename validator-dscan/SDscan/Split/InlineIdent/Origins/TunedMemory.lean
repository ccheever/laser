import SDscan.Split.InlineIdent.Origins.Parity
import SDscan.Split.InlineIdent.Origins.CleanMemory
import SShape.Split.Control.Witness
import SShape.Split.Control.ReadDomain

/-! [inferred] The tuned-prefix witness retains full indirect-access provenance.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use the reached clean source and its admitted scope.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] STune.Certificate.proposal STune.bundle SClean.bundle
  SPromote.Context.proposal

theorem tuned_memory_class (old : STune.Run) (state : FragmentV1Machine.State)
    (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (witness : SShape.Split.Control.TunedWitness old (.memory load size rt rn mode) state)
    (ordinary : rt.toNat ≠ 30) (nonframe : rn.toNat ≠ 6) :
    FrameClass old.a.frames (Arm64.address state.machine rn mode).1 size.bytes := by
  obtain ⟨src,base,off,actual,scalar,notLink,address⟩ :=
    SShape.Split.Control.witness_memory old state load size rt rn mode witness ordinary
  have parity := frame_parity_checked witness.cursor.index witness.cursor.bounds.2.2
  simp only [frameParityAt,actual,witness.chosen,decide_eq_true_eq] at parity
  have sourceNonframe : base.val ≠ 6 := by
    intro same
    have sourceReg : Recipe.reg base = 6 := by apply BitVec.eq_of_toNat_eq; simpa using same
    have targetReg := parity.mp sourceReg
    apply nonframe
    rw [targetReg]
    rfl
  have history := witness.history
  have typedHistory : history.old.cleaned = history.head++STune.Certificate.source witness.cursor.index::witness.rest := history.split
  have classified := clean_indirect_memory_class history.old history.head witness.rest witness.source
    witness.cursor.index witness.cursor.bounds.2.2 load size src base off scalar notLink sourceNonframe
    actual typedHistory history.atState
  rw [history.input] at classified
  have sourceAddress : (Arm64.address witness.source.machine (Recipe.reg base) (.offset off)).1 =
      witness.source.machine.x base+off := by simp only [Arm64.address,Recipe.read_reg]
  rw [sourceAddress] at address
  rw [←address]
  exact classified

theorem tuned_history_memory_class (run : SShape.Run) (rest : List Instr)
    (state : FragmentV1Machine.State) (load : Bool) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (history : SShape.Split.Control.History run (.memory load size rt rn mode::rest) state)
    (ordinary : rt.toNat ≠ 30) (nonframe : rn.toNat ≠ 6) :
    FrameClass run.a.frames (Arm64.address state.machine rn mode).1 size.bytes := by
  obtain ⟨old,input,⟨witness⟩⟩ := SShape.Split.Control.history_witness run _ rest state history
  rw [←input]
  exact tuned_memory_class old state load size rt rn mode witness ordinary nonframe

#print axioms tuned_memory_class
end SDscan.Split.InlineIdent
