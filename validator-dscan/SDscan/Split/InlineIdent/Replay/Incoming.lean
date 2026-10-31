import SDscan.Split.InlineIdent.Replay.DescriptorRead
import SDscan.Split.InlineIdent.Replay.JoinHomes
import SDscan.Split.InlineIdent.TotalLocal

/-! [inferred] Discharge every inline scan entry fact from an actual source prefix and replay equality.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — descriptor initialization comes from its actual load, and padding from admission plus source safety.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem replay_source_byte_retained (old : SShape.Run) (offset : Nat) (bound : offset < old.a.n+64) :
    ReplayRetained old.a (old.a.source+BitVec.ofNat 64 offset) := by
  refine ⟨Or.inl ⟨Contract.sourceRegion old.a,List.mem_cons_self ..,
    Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap old.a old.memory old.contract) offset bound⟩,?_⟩
  have nowrap : old.a.frames.toNat+25904 ≤ 2^64 := old.entry.frameNoWrap
  have external := scalar_source_outside old.a old.memory old.contract offset bound
  intro dirty member byte byteBound equal
  apply external
  have valid := replay_homes_valid dirty member
  have numeric := Lower.add_toNat old.a.frames (dirty+byte) (by omega)
  rw [equal,numeric]
  omega

theorem replay_descriptor_byte_retained (old : SShape.Run) (byte : Nat) (bound : byte < 8) :
    ReplayRetained old.a (old.a.frames+BitVec.ofNat 64 (0x47c8+byte)) := by
  refine ⟨Or.inl ⟨privateFrameRegion lexerS3 old.a,by simp [SPromote.ShiftedRegions.fixedRegions],?_⟩,?_⟩
  · exact Hoare.CoreRules.region_offset_contains (privateFrameRegion lexerS3 old.a) old.entry.frameNoWrap (0x47c8+byte) (by change 0x47c8+byte < 25904; omega)
  · intro dirty member k kBound
    have valid := replay_homes_valid dirty member
    have different : 0x47c8 ≠ dirty := by
      have checked : ∀ offset ∈ replayData.homes, 0x47c8 ≠ offset := by decide +kernel
      exact checked dirty member
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using relative_word_disjoint old.a.frames 0x47c8 dirty
      old.entry.frameNoWrap (by decide) valid.1 (by decide) valid.2.1 different byte bound k kBound

theorem replay_original_padding (old : SShape.Run) (head tail : List Instr) (split : old.shaped = head++tail)
    (i : Nat) (bound : i < 64) :
    (Word.execute head old.target).machine.mem (old.a.source+BitVec.ofNat 64 (old.a.n+i)) = 10 := by
  have safe := SShape.Split.Safety.proof old
  rw [split,Word.safe_append] at safe
  have admitted := SPromote.ContractMemory.machine old.a old.memory old.target old.contract old.machine
  have runtime := SClean.ExecutablePath.Runtime.entry lexerS3 SShape.shapedImage old.a old.target admitted old.entry
  have unchanged : (Word.execute head old.target).machine.mem (old.a.source+BitVec.ofNat 64 (old.a.n+i)) =
      old.target.machine.mem (old.a.source+BitVec.ofNat 64 (old.a.n+i)) := by
    apply Word.execute_immutable head old.target runtime.compatible safe.1 (Contract.sourceRegion old.a)
    · rw [old.entry.canonical]; exact Contract.source_member old.a
    · rfl
    · exact Hoare.CoreRules.region_offset_contains _ (Contract.source_noWrap old.a old.memory old.contract) (old.a.n+i) (by change old.a.n+i < old.a.n+64; omega)
  rw [unchanged]
  exact Contract.machine_padding SShape.shapedImage old.a old.memory old.target old.contract old.machine i bound

theorem replay_inline_input_live (number : Nat) (bound : number < 4669)
    (site : (replayRow number).index = 3360) (r : Fin 31) (member : r.val ∈ [6,5,7]) :
    (replayRow number).live.testBit r.val = true := by
  have facts := replay_facts number bound
  have effects : replayEffects (replayRow number).index =
      some (keyBits [6,5,7],keyBits [0,1,4,5,8,17,30,32] ||| homeBits replayData.inlineHomes) := by rw [site]; rfl
  have useEq : (replayRow number).uses = keyBits [6,5,7] :=
    congrArg Prod.fst (Option.some.inj (facts.effects.symm.trans effects))
  apply facts.input r.val
  rw [useEq,keyBits_bit]
  exact List.contains_iff_mem.mpr member

theorem inline_pair_from_replay (run : Run 1) (old : SShape.Run) (input : old.a = run.a)
    (head tail code : List Instr) (instruction : Instr) (split : old.shaped = head++instruction::tail)
    (sourcePC : (Word.execute head old.target).machine.pc = old.a.imageBase+13440)
    (targetPC : (Word.execute code run.target).machine.pc = old.a.imageBase+13440)
    (number : Nat) (bound : number < 4669) (site : (replayRow number).index = 3360)
    (live : ReplayLive (replayRow number).live (Word.execute head old.target).machine (Word.execute code run.target).machine)
    (memory : ReplayMemory old.a (replayRow number).live (Word.execute head old.target) (Word.execute code run.target)) :
    Nonempty (InlinePair old.a old.a.imageBase (Word.execute head old.target) (Word.execute code run.target)
      ((Word.execute head old.target).machine.x 5).toNat
      (max ((Word.execute head old.target).machine.x 5).toNat ((Word.execute head old.target).machine.x 7).toNat)
      (instruction::tail)) := by
  let source := Word.execute head old.target
  let target := Word.execute code run.target
  have equal (r : Fin 31) (member : r.val ∈ [6,5,7]) : source.machine.x r = target.machine.x r :=
    replay_live_register _ source.machine target.machine live r (replay_inline_input_live number bound site r member)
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
  apply inline_pair_total old head tail instruction split sourcePC target targetPC
    (equal 5 (by decide)).symm (equal 7 (by decide)).symm descriptor
  · intro active
    have allowed := scalar_descriptor_read_allowed old head tail instruction split sourcePC active
    rw [sourceBase] at allowed
    rw [targetBase]
    apply replay_load_access old.a (replayRow number).live source target memory _ 8 _ regions allowed
    intro byte byteBound
    rw [addressEq]
    exact replay_descriptor_byte_retained old byte byteBound
  · rw [input]
    exact target_readable run code
  · exact bytes
  · intro i iBound
    rw [ScanSpec.byteAt,bytes (old.a.n+i) (by change old.a.n+i < old.a.n+64; omega)]
    exact replay_original_padding old head (instruction::tail) split i iBound

#print axioms inline_pair_from_replay
end SDscan.Split.InlineIdent
