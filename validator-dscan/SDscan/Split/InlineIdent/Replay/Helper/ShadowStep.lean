import SDscan.Split.InlineIdent.Replay.Helper.Continue
import SDscan.Split.InlineIdent.Replay.Helper.ShadowFetch
import SDscan.Split.InlineIdent.Replay.InlineStep
import SDscan.Split.InlineIdent.Replay.Helper.MacroMemory

/-! [inferred] One complete inline replacement preserves the replay boundary and has actual safe fetched words.
This is a local step; a whole-program induction is still required for `InlineIdentRow`.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — keep local execution and universal completion distinct.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure HelperShadowReplayed (old : SShape.Run) (source target : FragmentV1Machine.State)
    (start limit : Nat) (remaining : List Instr) where
  pair : ScalarHelper.HelperPair old.a old.a.imageBase source target start limit remaining
  decoded : Word.Decodes (pair.targetPath.indices.map Helper.atTarget) target
  inCode : Word.InCode (before 1).toArtifact (pair.targetPath.indices.map Helper.atTarget) target
  reserved : ∀ instruction ∈ pair.targetPath.indices.map Helper.atTarget, ReservedInstruction instruction
  runtime : SClean.ExecutablePath.Runtime lexerS3 (before 1)
    (Word.execute (pair.targetPath.indices.map Helper.atTarget) target)
  live : ReplayLive (replayRow 4421).live (Word.execute (pair.sourcePath.indices.map ScalarHelper.scalarGet) source).machine
    (Word.execute (pair.targetPath.indices.map Helper.atTarget) target).machine
  memory : ReplayMemory old.a (replayRow 4421).live (Word.execute (pair.sourcePath.indices.map ScalarHelper.scalarGet) source)
    (Word.execute (pair.targetPath.indices.map Helper.atTarget) target)
  continuation : OriginReplayBoundary old 4421 (Word.execute (pair.sourcePath.indices.map ScalarHelper.scalarGet) source)

theorem helper_shadow_replay_step (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (head tail code : List Instr) (instruction : Instr) (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+7328)
    (targetPC : (Word.execute code (Reference.state 1 run.a run.target)).machine.pc = old.a.imageBase+7328)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (before 1) (Word.execute code (Reference.state 1 run.a run.target)))
    (live : ReplayLive (replayRow 4420).live (Word.execute head old.target).machine (Word.execute code (Reference.state 1 run.a run.target)).machine)
    (memory : ReplayMemory old.a (replayRow 4420).live (Word.execute head old.target) (Word.execute code (Reference.state 1 run.a run.target))) :
    Nonempty (HelperShadowReplayed old (Word.execute head old.target) (Word.execute code (Reference.state 1 run.a run.target))
      ((Word.execute head old.target).machine.x 11).toNat
      (max ((Word.execute head old.target).machine.x 11).toNat ((Word.execute head old.target).machine.x 10).toNat)
      (instruction::tail)) := by
  have site : (replayRow 4420).index = 1832 := by decide +kernel
  have edge : 4421 ∈ (replayRow 4420).next := by decide +kernel
  obtain ⟨pair⟩ := helper_shadow_pair_from_replay run old input head tail code instruction split sourcePC targetPC
    4420 (by decide) site live memory
  have entryBase : (Word.execute code (Reference.state 1 run.a run.target)).entry.input.imageBase = old.a.imageBase := by
    rw [Word.execute_entry]
    change run.a.imageBase = old.a.imageBase
    rw [input]
  have fetched := helper_shadow_fetched pair.targetPath.indices _ runtime old.a.imageBase entryBase
    pair.targetPath.bounds pair.targetPath.follows pair.targetPath.safe
  exact ⟨⟨pair,fetched.1,fetched.2,Helper.path_reserved pair.targetPath.indices pair.targetPath.bounds,
    replay_runtime_after (before 1) _ _ runtime pair.targetPath.safe,
    replay_helper_live 4420 4421 (by decide) site edge old.a old.a.imageBase _ _ _ _ _
      pair.sourcePath pair.targetPath pair.sameResult live,
    replay_helper_memory 4420 4421 (by decide) site edge old.a old.a.imageBase _ _ _ _ _
      pair.sourcePath pair.targetPath memory (origin_prefix_base old head (instruction::tail) split) old.entry.frameNoWrap,
    helper_pair_continuation old head tail instruction split _ _ _ pair⟩⟩

#print axioms helper_shadow_replay_step
end SDscan.Split.InlineIdent
