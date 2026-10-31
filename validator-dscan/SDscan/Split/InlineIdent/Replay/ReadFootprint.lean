import SDscan.Split.InlineIdent.Replay.HomeFlow
import SDscan.Split.InlineIdent.Replay.Incoming
import SDscan.Split.InlineIdent.Replay.Forms.Facts

/-! [inferred] A read byte is retained or belongs to a demanded private word.
-- @ref LLP 0002.003#34-producers — transport both its value and initialized ghost through one explicit footprint.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 100000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

def ReplayReadByte (a : EntryInput) (bits : Nat) (address : Addr) : Prop :=
  ReplayRetained a address ∨ ∃ offset ∈ replayData.homes, ReplayHomeLive bits offset ∧
    ∃ byte, byte < 8 ∧ address = a.frames+BitVec.ofNat 64 (offset+byte)

theorem replay_read_byte (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State)
    (related : ReplayMemory a bits source target) (address : Addr) (inside : ReplayReadByte a bits address) :
    source.machine.mem address = target.machine.mem address ∧ source.initialized address = target.initialized address := by
  rcases inside with retained | ⟨offset,member,needed,byte,bound,rfl⟩
  · exact related.retained address retained
  · exact related.homes offset member needed byte bound

theorem replay_read_value (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State)
    (related : ReplayMemory a bits source target) (address : Addr) (width : Nat)
    (inside : ∀ byte, byte < width → ReplayReadByte a bits (address+BitVec.ofNat 64 byte)) :
    source.machine.mem.readLE address width = target.machine.mem.readLE address width := by
  apply Lower.readLE_congr
  intro byte bound
  exact (replay_read_byte a bits source target related _ (inside byte bound)).1

theorem replay_read_permission (a : EntryInput) (bits : Nat) (source target : FragmentV1Machine.State)
    (related : ReplayMemory a bits source target) (address : Addr) (width : Nat)
    (inside : ∀ byte, byte < width → ReplayReadByte a bits (address+BitVec.ofNat 64 byte))
    (regions : source.entry.regions = target.entry.regions)
    (safe : AccessAllowed source ⟨true,address,width⟩) : AccessAllowed target ⟨true,address,width⟩ := by
  exact replay_access_transfer source target _ regions
    (fun _ byte bound => (replay_read_byte a bits source target related _ (inside byte bound)).2) safe

theorem replay_frame_word_retained (old : SShape.Run) (offset : Nat) (aligned : offset%8 = 0)
    (bounded : offset+8 ≤ 25904) (notHome : offset ∉ replayData.homes) (byte : Nat) (bound : byte < 8) :
    ReplayRetained old.a (old.a.frames+BitVec.ofNat 64 (offset+byte)) := by
  refine ⟨Or.inl ⟨privateFrameRegion lexerS3 old.a,by simp [SPromote.ShiftedRegions.fixedRegions],?_⟩,?_⟩
  · exact Hoare.CoreRules.region_offset_contains (privateFrameRegion lexerS3 old.a) old.entry.frameNoWrap (offset+byte)
      (by change offset+byte < 25904; omega)
  · intro dirty member k kBound
    have valid := replay_homes_valid dirty member
    have different : offset ≠ dirty := by intro equal; exact notHome (equal ▸ member)
    simpa only [BitVec.ofNat_add,BitVec.add_assoc] using relative_word_disjoint old.a.frames offset dirty
      old.entry.frameNoWrap aligned valid.1 bounded valid.2.1 different byte bound k kBound

theorem replay_direct_home_read_live (number : Nat) (facts : ReplayFacts number) (rt : Reg) (off : Addr)
    (helper : (replayRow number).index ≠ 1832) (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory true .x rt (6#5) (.offset off))
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory true .x rt (6#5) (.offset off)) = some (uses,definitions))
    (member : off.toNat ∈ replayData.homes) : ReplayHomeLive (replayRow number).live off.toNat := by
  have extra : replayMemoryExtra (.memory true .x rt (6#5) (.offset off)) = (homeBits [off.toNat],0) := by
    simp only [replayMemoryExtra,List.contains_iff_mem.mpr member,ite_true]
  have computed := replay_hardware_effects _ _ uses definitions helper inlineSite actual raw
  have useEq : (replayRow number).uses = keyBits uses ||| (replayMemoryExtra (.memory true .x rt (6#5) (.offset off))).1 :=
    congrArg Prod.fst (Option.some.inj (facts.effects.symm.trans computed))
  apply facts.input
  rw [useEq,extra,Nat.testBit_or,replay_home_bit_member [off.toNat] off.toNat (List.mem_singleton_self _),Bool.or_true]

theorem replay_frame_read_footprint (old : SShape.Run) (head tail : List Instr) (rt : Reg) (off : Addr)
    (split : old.shaped = head++.memory true .x rt (6#5) (.offset off)::tail)
    (number : Nat) (facts : ReplayFacts number) (helper : (replayRow number).index ≠ 1832)
    (inlineSite : (replayRow number).index ≠ 3360)
    (actual : sourceInstruction (replayRow number).index = .memory true .x rt (6#5) (.offset off))
    (uses definitions : List Nat)
    (raw : SShape.Split.Values.hardwareEffects (.memory true .x rt (6#5) (.offset off)) = some (uses,definitions)) :
    ∀ byte, byte < 8 → ReplayReadByte old.a (replayRow number).live
      ((Arm64.address (Word.execute head old.target).machine (6#5) (.offset off)).1+BitVec.ofNat 64 byte) := by
  have form := replay_source_memory_form (replayRow number).index facts.indexBound
  rw [actual] at form
  obtain ⟨other,_width,address,aligned,bounded⟩ := replay_frame_memory_form true .x rt (.offset off) form
  have same : other = off := by cases address; rfl
  subst other
  have base := origin_prefix_base old head (.memory true .x rt (6#5) (.offset off)::tail) split
  intro byte bound
  have position : (Arm64.address (Word.execute head old.target).machine (6#5) (.offset off)).1+BitVec.ofNat 64 byte =
      old.a.frames+BitVec.ofNat 64 (off.toNat+byte) := by
    change (Word.execute head old.target).machine.x 6+off+BitVec.ofNat 64 byte = _
    rw [base]
    simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
  rw [position]
  by_cases member : off.toNat ∈ replayData.homes
  · exact Or.inr ⟨off.toNat,member,replay_direct_home_read_live number facts rt off helper inlineSite actual uses definitions raw member,
      byte,bound,rfl⟩
  · exact Or.inl (replay_frame_word_retained old off.toNat aligned bounded member byte bound)

#print axioms replay_frame_read_footprint
end SDscan.Split.InlineIdent
