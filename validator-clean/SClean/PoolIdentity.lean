import SClean.PoolConfig

/-! [inferred] Identity relocation is literally the original frame/config.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — extract heap purity from generic relocation laws.
-/
namespace SClean.PoolIdentity
open Validator Showcase.FragmentV1 PoolExpressions PoolFrames PoolConfig
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000

theorem buffer (b : Buffer) : PoolExpressions.buffer id b = b := by cases b; simp [PoolExpressions.buffer]
theorem frame (f : Frame) : PoolExpressions.frame id f = f := by
  cases f
  have identity : PoolExpressions.buffer id = id := funext buffer
  simp [PoolExpressions.frame,identity]
theorem caller (c : Caller) : PoolConfig.caller id c = c := by
  cases c
  simp [PoolConfig.caller,frame]
theorem config (c : Config) : PoolConfig.config id c.state.mem c.state.initialized c.state.accesses c = c := by
  cases c
  have identity : PoolConfig.caller id = id := funext caller
  simp [PoolConfig.config,frame,identity,heap]
end SClean.PoolIdentity
