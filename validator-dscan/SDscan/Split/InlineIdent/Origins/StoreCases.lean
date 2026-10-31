import SDscan.Split.InlineIdent.Origins.StoreIndirect
import SDscan.Split.InlineIdent.Origins.Forms

/-! [inferred] The checked hardware forms have only scalar stores.
-- @ref LLP 0002.003#34-producers — expose each actual memory case before interpreting home updates.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_storing_cases (instruction : Instr)
    (hardware : originHardwareForm instruction = true)
    (nonstore : SShape.Split.Control.nonStoring instruction ≠ true) :
    ∃ size rt rn mode, instruction = .memory false size rt rn mode := by
  cases instruction <;> try exact False.elim (nonstore rfl)
  case memory load size rt rn mode =>
    cases load
    · exact ⟨size,rt,rn,mode,rfl⟩
    · exact False.elim (nonstore rfl)
  case pair load width rt rt2 rn mode =>
    simp [originHardwareForm,scalarIsCall,SPromote.Static.effects] at hardware

theorem origin_frame_nonword_homes (index : Nat) (facts : OriginState) (size : Arm64.Size) (rt : Reg) (mode : Address)
    (notWord : size ≠ .x) : (originTransfer index (.memory false size rt 6 mode) facts).homes = [] := by
  have equal : originTransfer index (.memory false size rt (6 : Reg) mode) facts =
      {originDefault facts (.memory false size rt (6 : Reg) mode) with homes := []} :=
    originTransfer.eq_9 index facts size rt mode (fun _ same _ => notWord same)
  rw [equal]

theorem origin_external_nonword_homes (index : Nat) (facts : OriginState) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (notWord : size ≠ .x) (notFrame : rn ≠ 6) :
    (originTransfer index (.memory false size rt rn mode) facts).homes = facts.homes := by
  have canonical : rn ≠ 6#5 := notFrame
  unfold originTransfer
  split <;> simp_all [origin_default_homes]

theorem origin_external_nonword_holds (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : Arm64.State) (homes : OriginHomesHold a host facts s.mem)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904)
    (index : Nat) (size : Arm64.Size) (rt rn : Reg) (mode : Address)
    (notWord : size ≠ .x) (notFrame : rn ≠ 6)
    (classified : FrameClass a.frames (Arm64.address s rn mode).1 size.bytes)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) :
    OriginHomesHold a host (originTransfer index (.memory false size rt rn mode) facts)
      (Arm64.exec (.memory false size rt rn mode) s).mem := by
  intro home information member
  rw [origin_external_nonword_homes index facts size rt rn mode notWord notFrame] at member
  obtain ⟨aligned,bounded⟩ := valid home information member
  rw [origin_classified_store_word a s size rt rn mode classified nowrap home aligned bounded]
  · exact homes home information member
  · intro width
    cases size <;> simp_all [Arm64.Size.bytes]

#print axioms origin_external_nonword_holds
end SDscan.Split.InlineIdent
