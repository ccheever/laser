import STune.Split.Control.Replay

/-!
[observed] These are kernel evaluations of the proposed actual-call replay,
not native execution or the elaborator's analysis result.
-- @ref LLP 0002.003#34-producers — close the finite replay certificate with the kernel.
-/
namespace STune.Split.Control
open Validator Showcase.FragmentV1 Lower.FragmentV1 Certificate
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def replayChunk (chunk : Nat) : Bool :=
  (List.range (min 8 (964-8*chunk))).all (fun offset => replayCheck (blockAt (8*chunk+offset)))

theorem replay_0 : replayChunk 0 = true := by decide +kernel
theorem replay_1 : replayChunk 1 = true := by decide +kernel
theorem replay_2 : replayChunk 2 = true := by decide +kernel
theorem replay_3 : replayChunk 3 = true := by decide +kernel
theorem replay_4 : replayChunk 4 = true := by decide +kernel
theorem replay_5 : replayChunk 5 = true := by decide +kernel
theorem replay_6 : replayChunk 6 = true := by decide +kernel
theorem replay_7 : replayChunk 7 = true := by decide +kernel

end STune.Split.Control
