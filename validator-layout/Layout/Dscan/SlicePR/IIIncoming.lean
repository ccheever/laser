import Layout.Dscan.SlicePR.IIScan
import SDscan.Split.InlineIdent.Replay.InlineStep

/-! [inferred] Adapted locally from the dscan native policy traversal; its read field now retains Domain.

[inferred] Obtain the policy-carrying native path from the same live
registers, retained descriptor bytes and actual scalar origin as the row proof.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — discharge local inputs from the shared replay relation.
-/
namespace Layout.Dscan.SlicePR.II
open SDscan SDscan.Split SDscan.Split.Bridge
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
open InlineIdent
set_option autoImplicit false
set_option Elab.async false
set_option maxRecDepth 10000
set_option maxHeartbeats 2000000
set_option backward.isDefEq.respectTransparency false

theorem scan_from_replay (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (slots : List Nat) (head tail code : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (targetPC : (Word.execute code run.target).machine.pc = old.a.imageBase+13440)
    (live : ReplayLive (replayRow 1988).live (Word.execute head old.target).machine (Word.execute code run.target).machine)
    (memory : ReplayMemory old.a (replayRow 1988).live (Word.execute head old.target) (Word.execute code run.target)) :
    ∃ witness : ScanWitness old.a old.a.imageBase (Word.execute code run.target)
      ((Word.execute head old.target).machine.x 5).toNat
      (max ((Word.execute head old.target).machine.x 5).toNat ((Word.execute head old.target).machine.x 7).toNat),
      PolicyPath (NativeFootprint old.a slots) (witness.indices.map atTarget) (Word.execute code run.target) := by
  let source := Word.execute head old.target
  let target := Word.execute code run.target
  let start := (source.machine.x 5).toNat
  let limit := (source.machine.x 7).toNat
  have equal (r : Fin 31) (member : r.val ∈ [6,5,7]) : source.machine.x r = target.machine.x r :=
    replay_live_register _ source.machine target.machine live r
      (replay_inline_input_live 1988 (by decide) (by decide +kernel) r member)
  have sourceBase := origin_prefix_base old head (instruction::tail) split
  have targetBase : target.machine.x 6 = old.a.frames := (equal 6 (by decide)).symm.trans sourceBase
  have regions : source.entry.regions = target.entry.regions := by
    dsimp only [source,target]
    rw [Word.execute_entry,Word.execute_entry,old.entry.canonical,run.entry.canonical,input]
    rfl
  have addressEq (byte : Nat) : (old.a.frames+(0x47c8 : Addr))+BitVec.ofNat 64 byte =
      old.a.frames+BitVec.ofNat 64 (0x47c8+byte) := by bv_omega
  have descriptor : target.machine.mem.readLE (target.machine.x 6+0x47c8) 8 = old.a.source := by
    have words : source.machine.mem.readLE (old.a.frames+0x47c8) 8 = target.machine.mem.readLE (old.a.frames+0x47c8) 8 := by
      apply Lower.readLE_congr
      intro byte byteBound
      rw [addressEq]
      exact (memory.retained _ (replay_descriptor_byte_retained old byte byteBound)).1
    have origin := (origin_inline_prefix old head tail instruction split sourcePC).source
    rw [sourceBase] at origin
    rw [targetBase,←words]
    exact origin
  have bytes (offset : Nat) (inside : offset < old.a.n+64) :
      target.machine.mem (old.a.source+BitVec.ofNat 64 offset) = source.machine.mem (old.a.source+BitVec.ofNat 64 offset) :=
    (memory.retained _ (replay_source_byte_retained old offset inside)).1.symm
  have cursor : target.machine.x 5 = BitVec.ofNat 64 start := by
    rw [←equal 5 (by decide)]
    simp only [start,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have bound : target.machine.x 7 = BitVec.ofNat 64 limit := by
    rw [←equal 7 (by decide)]
    simp only [limit,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  by_cases active : source.machine.x 5 < source.machine.x 7
  · have ordered : start ≤ limit := Nat.le_of_lt active
    have maximum : max start limit = limit := Nat.max_eq_right ordered
    change ∃ witness : ScanWitness old.a old.a.imageBase target start (max start limit), _
    rw [maximum]
    have home : AccessAllowed target ⟨true,target.machine.x 6+0x47c8,8⟩ := by
      have allowed := scalar_descriptor_read_allowed old head tail instruction split sourcePC active
      rw [sourceBase] at allowed
      rw [targetBase]
      apply replay_load_access old.a (replayRow 1988).live source target memory _ 8 _ regions allowed
      intro byte byteBound
      rw [addressEq]
      exact replay_descriptor_byte_retained old byte byteBound
    have readable : SourceReadable old.a target := by
      rw [input]
      exact target_readable run code
    have padding (i : Nat) (iBound : i < 64) :
        ScanSpec.byteAt target.machine.mem old.a.source (old.a.n+i) = 10 := by
      rw [ScanSpec.byteAt,bytes (old.a.n+i) (by change old.a.n+i < old.a.n+64; omega)]
      exact replay_original_padding old head (instruction::tail) split i iBound
    have context := origin_inline_prefix old head tail instruction split sourcePC
    apply scan_padding_with_policy old slots old.a.imageBase target start limit ordered
      (by have := context.cursorBound; change start ≤ old.a.n+1 at this; omega)
      (source.machine.x 7).isLt (by have small := old.contract.1; change old.a.n ≤ 16777214 at small; omega)
      cursor bound descriptor home readable padding targetBase targetPC
  · have inactive : source.machine.x 7 ≤ source.machine.x 5 := Nat.le_of_not_gt active
    have targetInactive : target.machine.x 7 ≤ target.machine.x 5 := by
      rw [←equal 7 (by decide),←equal 5 (by decide)]
      exact inactive
    have maximum : max start limit = start := Nat.max_eq_left inactive
    refine ⟨{
      result := start
      least := by
        change ScanSpec.LeastBoundary _ start (max start limit) start
        rw [maximum]
        exact ⟨Nat.le_refl _,Nat.le_refl _,by intros; omega,by omega⟩
      indices := doneIndices
      bounds := done_bounds
      follows := done_follows old.a.imageBase target targetPC targetInactive
      safe := done_safe target
      cursor := (done_gp target 5).trans cursor
      pc := ?_
      gp := ?_ },free_policy old.a slots (doneIndices.map atTarget) target (by decide +kernel)⟩
    · change (Word.execute doneCode target).machine.pc = _
      rw [done_pc target targetInactive,targetPC]
      bv_omega
    · intro r _ _ _ _ _
      exact done_gp target r

theorem inline_replay_with_policy (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (slots : List Nat) (head tail code : List Instr) (instruction : Instr)
    (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (targetPC : (Word.execute code run.target).machine.pc = old.a.imageBase+13440)
    (runtime : SClean.ExecutablePath.Runtime lexerS3 (after 1) (Word.execute code run.target))
    (live : ReplayLive (replayRow 1988).live (Word.execute head old.target).machine (Word.execute code run.target).machine)
    (memory : ReplayMemory old.a (replayRow 1988).live (Word.execute head old.target) (Word.execute code run.target)) :
    ∃ replayed : InlineReplayed old (Word.execute head old.target) (Word.execute code run.target)
      ((Word.execute head old.target).machine.x 5).toNat
      (max ((Word.execute head old.target).machine.x 5).toNat ((Word.execute head old.target).machine.x 7).toNat)
      (instruction::tail),
      PolicyPath (NativeFootprint old.a slots) (replayed.pair.targetPath.indices.map atTarget) (Word.execute code run.target) := by
  obtain ⟨original⟩ := inline_replay_step run old input head tail code instruction split sourcePC targetPC runtime live memory
  obtain ⟨neon,policy⟩ := scan_from_replay run old input slots head tail code instruction split sourcePC targetPC live memory
  have same : neon.result = original.pair.finish :=
    (least_unique _ _ _ _ _ neon.least original.pair.targetPath.least).trans original.pair.sameResult
  let pair : InlinePair old.a old.a.imageBase (Word.execute head old.target) (Word.execute code run.target)
      ((Word.execute head old.target).machine.x 5).toNat
      (max ((Word.execute head old.target).machine.x 5).toNat ((Word.execute head old.target).machine.x 7).toNat)
      (instruction::tail) := {
    finish := original.pair.finish
    sourcePath := original.pair.sourcePath
    targetPath := neon
    sameResult := same
    tail := original.pair.tail
    sourceSplit := original.pair.sourceSplit
    sourceSafe := original.pair.sourceSafe }
  have entryBase : (Word.execute code run.target).entry.input.imageBase = old.a.imageBase := by
    rw [Word.execute_entry,run.entry.canonical,input]
    rfl
  have fetched := neon.decoded runtime entryBase
  refine ⟨⟨pair,fetched.1,fetched.2,path_reserved neon.indices neon.bounds,
    replay_runtime_after (after 1) _ _ runtime neon.safe,?_,?_,original.continuation⟩,policy⟩
  · exact replay_inline_live 1988 1989 (by decide) (by decide +kernel) (by decide +kernel)
      old.a old.a.imageBase _ _ _ _ _ original.pair.sourcePath neon same live
  · exact replay_inline_memory 1988 1989 (by decide) (by decide +kernel) (by decide +kernel)
      old.a old.a.imageBase _ _ _ _ _ original.pair.sourcePath neon memory
      (origin_prefix_base old head (instruction::tail) split) old.entry.frameNoWrap

end Layout.Dscan.SlicePR.II
