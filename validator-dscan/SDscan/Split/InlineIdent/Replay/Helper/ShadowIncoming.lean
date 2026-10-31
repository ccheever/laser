import SDscan.Split.InlineIdent.Replay.Helper.Incoming
import SDscan.Split.InlineIdent.Replay.Helper.DescriptorRead
import SDscan.Split.InlineIdent.Replay.Incoming
import SDscan.Split.InlineIdent.Replay.Helper.JoinHomes
import SDscan.Split.InlineIdent.Replay.Helper.TotalLocal

/-! [inferred] Discharge every inline scan entry fact from an actual source prefix and replay equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — descriptor initialization comes from its actual load, and padding from admission plus source safety.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem helper_shadow_pair_from_replay (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (head tail code : List Instr) (instruction : Instr) (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+7328)
    (targetPC : (Word.execute code (Reference.state 1 run.a run.target)).machine.pc = old.a.imageBase+7328)
    (number : Nat) (bound : number < 4669) (site : (replayRow number).index = 1832)
    (live : ReplayLive (replayRow number).live (Word.execute head old.target).machine (Word.execute code (Reference.state 1 run.a run.target)).machine)
    (memory : ReplayMemory old.a (replayRow number).live (Word.execute head old.target) (Word.execute code (Reference.state 1 run.a run.target))) :
    Nonempty (ScalarHelper.HelperPair old.a old.a.imageBase (Word.execute head old.target) (Word.execute code (Reference.state 1 run.a run.target))
      ((Word.execute head old.target).machine.x 11).toNat
      (max ((Word.execute head old.target).machine.x 11).toNat ((Word.execute head old.target).machine.x 10).toNat)
      (instruction::tail)) := by
  let source := Word.execute head old.target
  let target := Word.execute code (Reference.state 1 run.a run.target)
  have equal (r : Fin 31) (member : r.val ∈ [6,11,10]) : source.machine.x r = target.machine.x r :=
    replay_live_register _ source.machine target.machine live r (replay_helper_input_live number bound site r member)
  have sourceBase := origin_prefix_base old head (instruction::tail) split
  have targetBase : target.machine.x 6 = old.a.frames := (equal 6 (by decide)).symm.trans sourceBase
  have regions : source.entry.regions = target.entry.regions := by
    dsimp only [source,target]
    rw [Word.execute_entry,Word.execute_entry,old.entry.canonical]
    change entryRegions lexerS3 old.a = entryRegions lexerS3 run.a
    rw [input]
  have addressEq (byte : Nat) : (old.a.frames+(0x20e8 : Addr))+BitVec.ofNat 64 byte =
      old.a.frames+BitVec.ofNat 64 (0x20e8+byte) := by bv_omega
  have descriptor : target.machine.mem.readLE (target.machine.x 6+0x20e8) 8 = old.a.source := by
    have words : source.machine.mem.readLE (old.a.frames+0x20e8) 8 = target.machine.mem.readLE (old.a.frames+0x20e8) 8 := by
      apply Lower.readLE_congr
      intro byte byteBound
      rw [addressEq]
      exact (memory.retained _ (replay_helper_descriptor_byte_retained old byte byteBound)).1
    have origin := (origin_helper_prefix old head tail instruction split sourcePC).source
    rw [sourceBase] at origin
    rw [targetBase,←words]
    exact origin
  have bytes (offset : Nat) (inside : offset < old.a.n+64) :
      target.machine.mem (old.a.source+BitVec.ofNat 64 offset) = source.machine.mem (old.a.source+BitVec.ofNat 64 offset) :=
    (memory.retained _ (replay_source_byte_retained old offset inside)).1.symm
  apply ScalarHelper.helper_pair_total old head tail instruction split sourcePC target targetPC
    (equal 11 (by decide)).symm (equal 10 (by decide)).symm descriptor
  · intro active
    have allowed := helper_scalar_descriptor_read_allowed old head tail instruction split sourcePC active
    rw [sourceBase] at allowed
    rw [targetBase]
    apply replay_load_access old.a (replayRow number).live source target memory _ 8 _ regions allowed
    intro byte byteBound
    rw [addressEq]
    exact replay_helper_descriptor_byte_retained old byte byteBound
  · rw [input]
    exact source_prefix_read run code
  · exact bytes
  · intro i iBound
    rw [ScanSpec.byteAt,bytes (old.a.n+i) (by change old.a.n+i < old.a.n+64; omega)]
    exact replay_original_padding old head (instruction::tail) split i iBound

#print axioms helper_shadow_pair_from_replay
end SDscan.Split.InlineIdent
