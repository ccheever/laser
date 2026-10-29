import SClean.Split.Memory.ReplayPureRows

/-!
[inferred] Pure rows preserve the complete source-replay relation.
-- @ref LLP 0002.003#34-producers — combine data interpretation with explicit PC and heap framing.
-/
namespace SClean.Split.Memory.Replay
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source

theorem pure_no_stores (instruction : Arm64.Instr)
    (supported : SPromote.PureSound.supported instruction = true) : noStores instruction = true := by
  cases instruction <;> simp_all [SPromote.PureSound.supported,noStores]

theorem pure_related (a : EntryInput) (leftBase rightBase host : Addr) (index next : Nat)
    (source target : FragmentV1Machine.State) (bound : index < 8985) (nextBound : next < 8985)
    (related : Related a leftBase rightBase host index source target)
    (supported : SPromote.PureSound.supported (Position.source index) = true)
    (destination : (Word.exec (Position.source index) source).machine.pc = leftBase+BitVec.ofNat 64 (4*next)) :
    Related a leftBase rightBase host next
      (Word.exec (Position.source index) source) (Word.exec (Position.source index) target) := by
  obtain ⟨summary,effects⟩ := pure_effects _ supported
  have sequential := pure_sequential _ supported
  have sourceNext : source.machine.pc+4 = leftBase+BitVec.ofNat 64 (4*next) := by
    rw [←Recipe.sequential_pc _ source.machine sequential]
    exact destination
  have nextEq := sequential_index leftBase index next source.machine bound nextBound related.sourcePC sourceNext
  have registers := pure_registers_at index bound source.machine target.machine related.registers supported
  rw [←nextEq] at registers
  have noWriteback : SPromote.SummarySound.NoWriteback (Position.source index) := by
    cases actual : Position.source index <;> simp_all only [SPromote.PureSound.supported,
      SPromote.SummarySound.NoWriteback,Bool.false_eq_true]
  have noLink := (pure_no_link index bound summary supported effects).2
  have linkLeft := SPromote.SummarySound.register_frame _ summary effects noWriteback source.machine 30 noLink
  have linkRight := SPromote.SummarySound.register_frame _ summary effects noWriteback target.machine 30 noLink
  apply related_next a leftBase rightBase host index next source target bound related destination
    (sequential_target leftBase rightBase index next source.machine target.machine
      related.sourcePC related.targetPC _ sequential destination) registers
  · change Tagged _ _ _ ((Arm64.exec _ source.machine).x 30) ((Arm64.exec _ target.machine).x 30)
    rw [linkLeft,linkRight]
    exact related.link
  · exact no_store_fields a leftBase rightBase host source target (related.memoryFields _ _ _ _ _ _ _)
      _ (pure_no_stores _ supported)

#print axioms pure_related
end SClean.Split.Memory.Replay
