import SDscan.Split.InlineIdent.Replay.Continue
import SDscan.Split.InlineIdent.Replay.MacroMemory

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

theorem replay_runtime_after (image : Image) (s : FragmentV1Machine.State) (code : List Instr)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 image s) (safe : Word.Safe code s) :
    SClean.ExecutablePath.Runtime lexerS3 image (Word.execute code s) := by
  induction code generalizing s with
  | nil => exact runtime
  | cons instruction rest ih => exact ih (Word.exec instruction s) (runtime.after instruction safe.1) safe.2

structure InlineReplayed (old : SShape.Run) (source target : FragmentV1Machine.State)
    (start limit : Nat) (remaining : List Instr) where
  pair : InlinePair old.a old.a.imageBase source target start limit remaining
  decoded : Word.Decodes (pair.targetPath.indices.map atTarget) target
  inCode : Word.InCode (after 1).toArtifact (pair.targetPath.indices.map atTarget) target
  reserved : ∀ instruction ∈ pair.targetPath.indices.map atTarget, ReservedInstruction instruction
  runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1)
    (Word.execute (pair.targetPath.indices.map atTarget) target)
  live : ReplayLive (replayRow 1989).live (Word.execute (pair.sourcePath.indices.map scalarGet) source).machine
    (Word.execute (pair.targetPath.indices.map atTarget) target).machine
  memory : ReplayMemory old.a (replayRow 1989).live (Word.execute (pair.sourcePath.indices.map scalarGet) source)
    (Word.execute (pair.targetPath.indices.map atTarget) target)
  continuation : OriginReplayBoundary old 1989 (Word.execute (pair.sourcePath.indices.map scalarGet) source)

theorem inline_replay_step (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (head tail code : List Instr) (instruction : Instr) (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (targetPC : (Word.execute code run.target).machine.pc = old.a.imageBase+13440)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) (Word.execute code run.target))
    (live : ReplayLive (replayRow 1988).live (Word.execute head old.target).machine (Word.execute code run.target).machine)
    (memory : ReplayMemory old.a (replayRow 1988).live (Word.execute head old.target) (Word.execute code run.target)) :
    Nonempty (InlineReplayed old (Word.execute head old.target) (Word.execute code run.target)
      ((Word.execute head old.target).machine.x 5).toNat
      (max ((Word.execute head old.target).machine.x 5).toNat ((Word.execute head old.target).machine.x 7).toNat)
      (instruction::tail)) := by
  have site : (replayRow 1988).index = 3360 := by decide +kernel
  have edge : 1989 ∈ (replayRow 1988).next := by decide +kernel
  obtain ⟨pair⟩ := inline_pair_from_replay run old input head tail code instruction split sourcePC targetPC
    1988 (by decide) site live memory
  have entryBase : (Word.execute code run.target).entry.input.imageBase = old.a.imageBase := by
    rw [Word.execute_entry,run.entry.canonical,input]
    rfl
  have fetched := pair.targetPath.decoded runtime entryBase
  exact ⟨⟨pair,fetched.1,fetched.2,path_reserved pair.targetPath.indices pair.targetPath.bounds,
    replay_runtime_after (after 1) _ _ runtime pair.targetPath.safe,
    replay_inline_live 1988 1989 (by decide) site edge old.a old.a.imageBase _ _ _ _ _
      pair.sourcePath pair.targetPath pair.sameResult live,
    replay_inline_memory 1988 1989 (by decide) site edge old.a old.a.imageBase _ _ _ _ _
      pair.sourcePath pair.targetPath memory (origin_prefix_base old head (instruction::tail) split) old.entry.frameNoWrap,
    inline_pair_continuation old head tail instruction split _ _ _ pair⟩⟩

#print axioms inline_replay_step
end SDscan.Split.InlineIdent
