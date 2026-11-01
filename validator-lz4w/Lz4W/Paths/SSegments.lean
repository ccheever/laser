import Lz4W.Paths.SCheck

/-! [observed] Safe actual runs through the shortcut's scalar-only blocks.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — exact words, no shadow execution.
-/
namespace Lz4W.Paths.S
open Validator Arm64 Machine Split
set_option backward.isDefEq.respectTransparency false
set_option maxRecDepth 16384
set_option maxHeartbeats 2000000
set_option linter.unusedSimpArgs false

theorem guard_segment (c : Context) (s : State) (hp : Placed c.base s.mem)
    (loc : s.pc = pc c 32) : Segment c s (guardExec s) 3 := by
  apply words_segment c guardWords s hp
  simp only [guardWords, WordsSafe, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, loc, access_none rfl, by decide, ?_, access_none rfl,
    by decide, ?_, access_none rfl, trivial⟩
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]
  · s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]

theorem setup_segment (c : Context) (s : State) (hp : Placed c.base s.mem)
    (loc : s.pc = pc c 35) : Segment c s (setupExec s) 5 := by
  apply words_segment c setupWords s hp
  simp only [setupWords, WordsSafe, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, loc, access_none rfl, by decide, ?_, access_none rfl,
    by decide, ?_, access_none rfl, by decide, ?_, access_none rfl,
    by decide, ?_, access_none rfl, trivial⟩
  all_goals s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]

theorem short_segment (c : Context) (s : State) (hp : Placed c.base s.mem)
    (loc : s.pc = pc c 40) : Segment c s (shortExec s) 4 := by
  apply words_segment c shortWords s hp
  simp only [shortWords, WordsSafe, Machine.WordsSafe, and_assoc]
  refine ⟨by decide, loc, access_none rfl, by decide, ?_, access_none rfl,
    by decide, ?_, access_none rfl, by decide, ?_, access_none rfl, trivial⟩
  all_goals s_effect; rw [loc]; simp [pc, ptr, BitVec.add_assoc]

end Lz4W.Paths.S
