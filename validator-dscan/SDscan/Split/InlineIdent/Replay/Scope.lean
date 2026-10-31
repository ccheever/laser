import SDscan.Split.InlineIdent.Replay.Bits

/-! [observed] Atomic replay nodes omit every internal scalar scan instruction.
-- @ref LLP 0002.003#34-producers — whole local scans, not their interior PCs, form the replay graph boundaries.
-/
namespace SDscan.Split.InlineIdent
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def replayScopeCheck (number : Nat) : Bool :=
  let index := (replayRow number).index
  decide (index = 1832 ∨ index = 3360 ∨ (¬(1832 ≤ index ∧ index < 1889) ∧ ¬(3360 ≤ index ∧ index < 3446)))

theorem replay_scope_all : (List.range 4669).all replayScopeCheck = true := by decide +kernel

theorem replay_regular_scope (number : Nat) (bound : number < 4669)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360) :
    ¬(1832 ≤ (replayRow number).index ∧ (replayRow number).index < 1889) ∧
      ¬(3360 ≤ (replayRow number).index ∧ (replayRow number).index < 3446) := by
  have checked := of_decide_eq_true (List.all_eq_true.mp replay_scope_all number (List.mem_range.mpr bound))
  rcases checked with first | second | ordinary
  · contradiction
  · contradiction
  · exact ordinary

#print axioms replay_regular_scope
end SDscan.Split.InlineIdent
