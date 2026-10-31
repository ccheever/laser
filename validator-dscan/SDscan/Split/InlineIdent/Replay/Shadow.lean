import SDscan.Split.InlineIdent.Replay.ReadFootprint
import SDscan.Split.InlineIdent.Replay.Incoming

/-! [inferred] The source-image shadow can run its unchanged inline scalar loop from replay equality.
This constructs a local path and cursor equality; it asserts no safety monitor for the shadow path.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — observation uniqueness can use a fetched returning shadow without inventing its complete data-safety proof.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure ScalarShadowPair (base : Addr) (source target : FragmentV1Machine.State) (remaining : List Instr) where
  finish : Nat
  targetFinish : Nat
  sourcePath : ScalarLoopWitness base source finish
  targetPath : ScalarLoopWitness base target targetFinish
  same : targetFinish = finish
  tail : List Instr
  sourceSplit : remaining = sourcePath.indices.map scalarGet++tail
  sourceSafe : Word.Safe (sourcePath.indices.map scalarGet) source

theorem replay_frame_descriptor_value (old : SShape.Run) (bits : Nat) (source target : FragmentV1Machine.State)
    (memory : ReplayMemory old.a bits source target) (offset : Nat) (aligned : offset%8 = 0)
    (bounded : offset+8 ≤ 25904) (notHome : offset ∉ replayData.homes) :
    source.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 offset) 8 =
      target.machine.mem.readLE (old.a.frames+BitVec.ofNat 64 offset) 8 := by
  apply replay_read_value old.a bits source target memory _ 8
  intro byte bound
  have addressEq : (old.a.frames+BitVec.ofNat 64 offset)+BitVec.ofNat 64 byte =
      old.a.frames+BitVec.ofNat 64 (offset+byte) := by simp only [BitVec.ofNat_add,BitVec.add_assoc]
  rw [addressEq]
  exact Or.inl (replay_frame_word_retained old offset aligned bounded notHome byte bound)

theorem scalar_shadow_pair (old : SShape.Run) (head tail : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (target : FragmentV1Machine.State) (targetPC : target.machine.pc = old.a.imageBase+13440)
    (ordered : ((Word.execute head old.target).machine.x 5).toNat ≤ ((Word.execute head old.target).machine.x 7).toNat)
    (live : ReplayLive (replayRow 1988).live (Word.execute head old.target).machine target.machine)
    (memory : ReplayMemory old.a (replayRow 1988).live (Word.execute head old.target) target) :
    Nonempty (ScalarShadowPair old.a.imageBase (Word.execute head old.target) target (instruction::tail)) := by
  let source := Word.execute head old.target
  let start := (source.machine.x 5).toNat
  let limit := (source.machine.x 7).toNat
  have initial := scalar_context_initial old head tail instruction split sourcePC
  have equal (r : Fin 31) (member : r.val ∈ [6,5,7]) : source.machine.x r = target.machine.x r :=
    replay_live_register _ source.machine target.machine live r (replay_inline_input_live 1988 (by decide) (by decide +kernel) r member)
  have sourceBase : source.machine.x 6 = old.a.frames := initial.frame
  have targetBase : target.machine.x 6 = old.a.frames := (equal 6 (by decide)).symm.trans sourceBase
  have descriptorWords := replay_frame_descriptor_value old (replayRow 1988).live source target memory 0x47c8 (by decide) (by decide) (by decide +kernel)
  have lengthWords := replay_frame_descriptor_value old (replayRow 1988).live source target memory 0x47d0 (by decide) (by decide) (by decide +kernel)
  change source.machine.mem.readLE (old.a.frames+0x47c8) 8 = target.machine.mem.readLE (old.a.frames+0x47c8) 8 at descriptorWords
  change source.machine.mem.readLE (old.a.frames+0x47d0) 8 = target.machine.mem.readLE (old.a.frames+0x47d0) 8 at lengthWords
  have descriptor : target.machine.mem.readLE (target.machine.x 6+0x47c8) 8 = old.a.source := by
    rw [targetBase,←descriptorWords]
    have actual := initial.source
    rw [sourceBase] at actual
    exact actual
  have length : target.machine.mem.readLE (target.machine.x 6+0x47d0) 8 = BitVec.ofNat 64 (old.a.n+64) := by
    rw [targetBase,←lengthWords]
    have actual := initial.length
    rw [sourceBase] at actual
    exact actual
  have targetContext : ScalarContext old.a target.machine.mem limit target start := {
    small := initial.small
    limitN := initial.limitN
    frameNoWrap := old.entry.frameNoWrap
    frame := targetBase
    position := (equal 5 (by decide)).symm.trans initial.position
    bound := (equal 7 (by decide)).symm.trans initial.bound
    source := descriptor
    length := length
    bytes := by intros; rfl
    outside := scalar_source_outside old.a old.memory old.contract }
  obtain ⟨left⟩ := scalar_scan old.a old.a.imageBase source start limit initial ordered sourcePC
  obtain ⟨right⟩ := scalar_scan old.a old.a.imageBase target start limit targetContext ordered targetPC
  have byteEq (offset : Nat) (inside : offset < old.a.n+64) :
      target.machine.mem (old.a.source+BitVec.ofNat 64 offset) = source.machine.mem (old.a.source+BitVec.ofNat 64 offset) :=
    (memory.retained _ (replay_source_byte_retained old offset inside)).1.symm
  have keepEq (index : Nat) (inside : index < limit) :
      ScanSpec.identKeep target.machine.mem old.a.source index = ScanSpec.identKeep source.machine.mem old.a.source index := by
    have bound : limit ≤ old.a.n+1 := initial.limitN
    unfold ScanSpec.identKeep ScanSpec.byteAt
    rw [byteEq index (by omega),byteEq (index+1) (by omega)]
  have rightLeast : ScanSpec.LeastBoundary (ScanSpec.identKeep source.machine.mem old.a.source) start limit right.finish := by
    refine ⟨right.least.1,right.least.2.1,?_,?_⟩
    · intro index lo hi
      rw [←keepEq index (by have := right.least.2.1; omega)]
      exact right.least.2.2.1 index lo hi
    · intro inside
      rw [←keepEq right.finish inside]
      exact right.least.2.2.2 inside
  have same := least_unique (ScanSpec.identKeep source.machine.mem old.a.source) start limit right.finish left.finish rightLeast left.least
  obtain ⟨remaining,sourceSplit,sourceSafe⟩ := scalar_actual_segment old head (instruction::tail) split left.path.indices left.path.checked left.path.follows
  exact ⟨⟨left.finish,right.finish,left.path,right.path,same,remaining,sourceSplit,sourceSafe⟩⟩

#print axioms scalar_shadow_pair
end SDscan.Split.InlineIdent
