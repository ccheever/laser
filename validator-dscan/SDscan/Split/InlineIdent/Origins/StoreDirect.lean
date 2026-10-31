import SDscan.Split.InlineIdent.Origins.HomeView
import SDscan.Split.InlineIdent.Origins.StoreFrame

/-! [inferred] Direct private stores update exactly their aligned relative word.
-- @ref LLP 0002.003#34-producers — maintain home facts without equating dead scalar spill values.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_direct_store_homes (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : Arm64.State) (homes : OriginHomesHold a host facts s.mem) (registers : OriginRegistersHold a host facts s)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904)
    (base : s.x 6 = a.frames) (index : Nat) (rt : Reg) (offset : Addr)
    (aligned : offset.toNat%8 = 0) :
    OriginHomesHold a host (originTransfer index (.memory false .x rt 6 (.offset offset)) facts)
      (Arm64.exec (.memory false .x rt 6 (.offset offset)) s).mem := by
  have baseRead : s.readX (6#5) true = a.frames := base
  have memory := origin_word_store_memory s rt 6 offset
  change (Arm64.exec (.memory false .x rt 6 (.offset offset)) s).mem =
    s.mem.writeLE (s.x 6+offset) 8 (s.readX rt) at memory
  rw [base] at memory
  have transferred : originTransfer index (.memory false .x rt (6 : Reg) (.offset offset)) facts =
      if (offset.toNat%8 = 0 && offset.toNat+8 ≤ 25904) then
        originWriteHome (originDefault facts (.memory false .x rt (6 : Reg) (.offset offset))) offset.toNat (originGP facts rt)
      else originDefault facts (.memory false .x rt (6 : Reg) (.offset offset)) := originTransfer.eq_8 index facts rt offset
  rw [transferred]
  split
  · rename_i inside
    have result := origin_write_home_cyclic a host
      (originDefault facts (.memory false .x rt 6 (.offset offset))) s.mem
      (by simpa only [OriginHomesHold,origin_default_homes] using homes) offset.toNat (originGP facts rt) (s.readX rt)
      (origin_gp_holds a host facts s registers rt) aligned offset.isLt
      (fun home fact member => by
        rw [origin_default_homes] at member
        have checked := valid home fact member
        exact ⟨checked.1,by omega⟩)
    simpa only [memory,BitVec.ofNat_toNat,BitVec.setWidth_eq] using result
  · rename_i outside
    intro home information member
    rw [origin_default_homes] at member
    obtain ⟨homeAligned,homeBound⟩ := valid home information member
    have different : offset.toNat ≠ home := by
      intro same
      apply outside
      simp [same,homeAligned,homeBound]
    rw [memory]
    have word := origin_word_read_write s.mem a.frames offset.toNat home (s.readX rt)
      offset.isLt (by omega) aligned homeAligned
    simp only [BitVec.ofNat_toNat,BitVec.setWidth_eq] at word
    rw [word,if_neg different]
    exact homes home information member

#print axioms origin_direct_store_homes
end SDscan.Split.InlineIdent
