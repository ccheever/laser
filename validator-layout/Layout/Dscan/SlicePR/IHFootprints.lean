import Layout.Dscan.SlicePR.IHPaths
import SDscan.Split.InlineIdent.Replay.Helper.Step

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Recover the actual descriptor and cursor context from the
shared replay relation, then identify the instrumented and existing paths.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — no arbitrary target reachability or data-domain premise.
-/
namespace Layout.Dscan.SlicePR.IH
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem replayed_footprints (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (slots : List Nat) (head tail code : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+7328)
    (live : ReplayLive (replayRow 4420).live
      (Word.execute head old.target).machine (Word.execute code run.target).machine)
    (memory : ReplayMemory old.a (replayRow 4420).live
      (Word.execute head old.target) (Word.execute code run.target))
    (targetPC : (Word.execute code run.target).machine.pc = old.a.imageBase+7328)
    (witness : HelperReplayed old (Word.execute head old.target) (Word.execute code run.target)
      ((Word.execute head old.target).machine.x 11).toNat
      (max ((Word.execute head old.target).machine.x 11).toNat
        ((Word.execute head old.target).machine.x 10).toNat) (instruction::tail)) :
    PolicyPath (NativeFootprint old.a slots)
      (witness.pair.targetPath.indices.map Helper.atTarget) (Word.execute code run.target) := by
  let source := Word.execute head old.target
  let target := Word.execute code run.target
  have equal (r : Fin 31) (member : r.val ∈ [6,11,10]) : source.machine.x r = target.machine.x r :=
    replay_live_register _ source.machine target.machine live r
      (replay_helper_input_live 4420 (by decide) (by decide +kernel) r member)
  by_cases active : source.machine.x 11 < source.machine.x 10
  · have sourceBase := origin_prefix_base old head (instruction::tail) split
    have targetBase : target.machine.x 6 = old.a.frames := (equal 6 (by decide)).symm.trans sourceBase
    have regions : source.entry.regions = target.entry.regions := by
      dsimp only [source,target]
      rw [Word.execute_entry,Word.execute_entry,old.entry.canonical,run.entry.canonical,input]
      rfl
    have addressEq (byte : Nat) : (old.a.frames+(0x20e8 : Addr))+BitVec.ofNat 64 byte =
        old.a.frames+BitVec.ofNat 64 (0x20e8+byte) := by bv_omega
    have descriptor : target.machine.mem.readLE (target.machine.x 6+0x20e8) 8 = old.a.source := by
      have words : source.machine.mem.readLE (old.a.frames+0x20e8) 8 =
          target.machine.mem.readLE (old.a.frames+0x20e8) 8 := by
        apply Lower.readLE_congr
        intro byte byteBound
        rw [addressEq]
        exact (memory.retained _ (replay_helper_descriptor_byte_retained old byte byteBound)).1
      have origin := (origin_helper_prefix old head tail instruction split sourcePC).source
      rw [sourceBase] at origin
      rw [targetBase,←words]
      exact origin
    have home : AccessAllowed target ⟨true,target.machine.x 6+0x20e8,8⟩ := by
      have allowed := helper_scalar_descriptor_read_allowed old head tail instruction split sourcePC active
      rw [sourceBase] at allowed
      rw [targetBase]
      apply replay_load_access old.a (replayRow 4420).live source target memory _ 8 _ regions allowed
      intro byte byteBound
      rw [addressEq]
      exact replay_helper_descriptor_byte_retained old byte byteBound
    have bytes (offset : Nat) (inside : offset < old.a.n+64) :
        target.machine.mem (old.a.source+BitVec.ofNat 64 offset) =
          source.machine.mem (old.a.source+BitVec.ofNat 64 offset) :=
      (memory.retained _ (replay_source_byte_retained old offset inside)).1.symm
    have padding : ∀ i, i < 64 → ScanSpec.byteAt target.machine.mem old.a.source (old.a.n+i) = 10 := by
      intro i iBound
      rw [ScanSpec.byteAt,bytes (old.a.n+i) (by change old.a.n+i < old.a.n+64; omega)]
      exact replay_original_padding old head (instruction::tail) split i iBound
    have context := ScalarHelper.scalar_context_initial old head tail instruction split sourcePC
    let start := (source.machine.x 11).toNat
    let limit := (source.machine.x 10).toNat
    have ordered : start ≤ limit := Nat.le_of_lt active
    have limitBound : limit ≤ old.a.n+1 := context.limitN
    have startBound : start ≤ old.a.n+47 := by omega
    have cursor : target.machine.x 11 = BitVec.ofNat 64 start := by
      rw [←equal 11 (by decide)]
      simp only [start,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    have bound : target.machine.x 10 = BitVec.ofNat 64 limit := by
      rw [←equal 10 (by decide)]
      simp only [limit,BitVec.ofNat_toNat,BitVec.setWidth_eq]
    obtain ⟨cert⟩ := policy_scan_padding run slots old.a.imageBase target start limit ordered
      (by rw [←input]; exact startBound)
      (source.machine.x 10).isLt (by rw [←input]; exact context.small) cursor bound
      (by rw [←input]; exact descriptor) home (Helper.target_readable run code)
      (by rw [←input]; exact padding) (by rw [←input]; exact targetBase) targetPC
    have same := follows_unique old.a.imageBase witness.pair.targetPath.indices cert.indices target.machine
      witness.pair.targetPath.bounds cert.bounds witness.pair.targetPath.follows cert.follows
      (by simpa only [target,Word.execute_machine] using witness.pair.targetPath.pc)
      (by simpa only [target,Word.execute_machine] using cert.pc)
    rw [same]
    simpa only [←input,target] using cert.footprints
  · have inactive : target.machine.x 10 ≤ target.machine.x 11 := by
      rw [←equal 10 (by decide),←equal 11 (by decide)]
      exact Nat.le_of_not_gt active
    simpa only [←input,target] using
      inactive_footprints run slots old.a.imageBase target witness.pair.targetPath.indices
        witness.pair.targetPath.bounds witness.pair.targetPath.follows targetPC witness.pair.targetPath.pc inactive

end Layout.Dscan.SlicePR.IH
