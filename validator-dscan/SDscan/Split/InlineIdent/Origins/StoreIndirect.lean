import SDscan.Split.InlineIdent.Origins.StoreDirect

/-! [inferred] Indirect frame pointers update tracked words at their actual relative address.
-- @ref LLP 0002.003#34-producers — a frame-origin fact is used only through its semantic equality.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_indirect_store_homes (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : Arm64.State) (homes : OriginHomesHold a host facts s.mem) (registers : OriginRegistersHold a host facts s)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904)
    (index : Nat) (rt rn : Reg) (offset : Addr) (start : Nat) (nonframe : rn ≠ 6)
    (known : (originGP facts rn).exact = some (.frame start))
    (aligned : offset.toNat%8 = 0) (startAligned : start%8 = 0)
    (small : start+offset.toNat < 2^64) :
    OriginHomesHold a host (originTransfer index (.memory false .x rt rn (.offset offset)) facts)
      (Arm64.exec (.memory false .x rt rn (.offset offset)) s).mem := by
  have registerBound : rn.toNat < 31 := by
    by_cases bound : rn.toNat < 31
    · exact bound
    · simp [originGP,bound,originLiteral] at known
  have pointer : s.readX rn = a.frames+BitVec.ofNat 64 start :=
    (origin_gp_holds a host facts s registers rn).1 (.frame start) known
  have pointerSP : s.readX rn true = a.frames+BitVec.ofNat 64 start := by
    simpa only [Arm64.State.readX,registerBound,↓reduceDIte] using pointer
  have memory : (Arm64.exec (.memory false .x rt rn (.offset offset)) s).mem =
      s.mem.writeLE (a.frames+BitVec.ofNat 64 (start+offset.toNat)) 8 (s.readX rt) := by
    rw [origin_word_store_memory,pointerSP]
    simp only [BitVec.ofNat_add,BitVec.ofNat_toNat,BitVec.setWidth_eq,BitVec.add_assoc]
  have result := origin_write_home_cyclic a host
    (originDefault facts (.memory false .x rt rn (.offset offset))) s.mem
    (by simpa only [OriginHomesHold,origin_default_homes] using homes) (start+offset.toNat) (originGP facts rt) (s.readX rt)
    (origin_gp_holds a host facts s registers rt) (by omega) small
    (fun home fact member => by
      rw [origin_default_homes] at member
      have checked := valid home fact member
      exact ⟨checked.1,by omega⟩)
  rw [originTransfer.eq_11 index facts rt rn offset (fun h => nonframe h),known,memory]
  exact result

#print axioms origin_indirect_store_homes
end SDscan.Split.InlineIdent
