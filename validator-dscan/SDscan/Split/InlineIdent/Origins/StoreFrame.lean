import SDscan.Split.InlineIdent.Origins.Homes
import SDscan.Split.InlineIdent.Origins.Shaped

/-! [inferred] Indirect writes preserve retained homes after borrowed cells are forgotten.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — use actual shaped-store provenance.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem origin_classified_store_word (a : EntryInput) (s : Arm64.State) (size : Arm64.Size)
    (rt rn : Reg) (mode : Address) (classified : FrameClass a.frames (Arm64.address s rn mode).1 size.bytes)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (home : Nat)
    (aligned : home%8 = 0) (bounded : home+8 ≤ 25904)
    (retained : size.bytes = 8 → home ∉ SPromote.Context.proposal.taken) :
    (Arm64.exec (.memory false size rt rn mode) s).mem.readLE (a.frames+BitVec.ofNat 64 home) 8 =
      s.mem.readLE (a.frames+BitVec.ofNat 64 home) 8 := by
  let slot : Fin 3238 := ⟨home/8,by omega⟩
  have numeric : 8*slot.val = home := by dsimp [slot]; omega
  have scope : SPromote.Scope.Outside a.frames [home] (Arm64.address s rn mode).1 size.bytes := by
    by_cases word : size.bytes = 8
    · have outside := frame_class_outside a.frames nowrap slot (by rw [numeric]; exact retained word)
        _ _ classified
      simpa only [numeric] using outside
    · rcases classified with external | borrowed
      · intro byte small off member k kSmall equal
        have offEq : off = home := List.mem_singleton.mp member
        subst off
        have value := Lower.add_toNat a.frames (home+k) (by omega)
        have inside : a.frames.toNat ≤ (a.frames+BitVec.ofNat 64 (home+k)).toNat ∧
            (a.frames+BitVec.ofNat 64 (home+k)).toNat < a.frames.toNat+25904 := by rw [value]; omega
        apply external byte small
        rw [equal]
        exact inside
      · exact False.elim (word borrowed.1)
  apply Lower.readLE_congr
  intro byte byteBound
  apply Arm64.Conformance.exec_frame
  intro address width member
  have equal : (address,width) = ((Arm64.address s rn mode).1,size.bytes) := List.mem_singleton.mp member
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj equal
  intro index small same
  apply scope index small home (List.mem_singleton_self home) byte byteBound
  rw [←same]
  simp only [BitVec.ofNat_add,BitVec.add_assoc]

theorem origin_forget_borrowed_homes (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : Arm64.State) (holds : OriginHomesHold a host facts s.mem)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904)
    (rt rn : Reg) (mode : Address) (classified : FrameClass a.frames (Arm64.address s rn mode).1 8)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) :
    OriginHomesHold a host {facts with homes := facts.homes.filter (fun pair => !SPromote.Context.proposal.taken.contains pair.1)}
      (Arm64.exec (.memory false .x rt rn mode) s).mem := by
  intro home information member
  have members := List.mem_filter.mp member
  have notTaken : home ∉ SPromote.Context.proposal.taken := by simpa using members.2
  obtain ⟨aligned,bounded⟩ := valid home information members.1
  rw [origin_classified_store_word a s .x rt rn mode classified nowrap home aligned bounded (fun _ => notTaken)]
  exact holds home information members.1

theorem origin_word_store_memory (s : Arm64.State) (rt rn : Reg) (offset : Addr) :
    (Arm64.exec (.memory false .x rt rn (.offset offset)) s).mem =
      s.mem.writeLE (s.readX rn true+offset) 8 (s.readX rt) := by
  change (Arm64.execMemory s false .x rt rn (.offset offset)).mem = _
  simp [Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.Size.bytes]

theorem origin_scope_store_word (a : EntryInput) (s : Arm64.State) (rt rn : Reg) (offset : Addr) (home : Nat)
    (outside : SPromote.Scope.Outside a.frames [home] (s.readX rn true+offset) 8) :
    (Arm64.exec (.memory false .x rt rn (.offset offset)) s).mem.readLE (a.frames+BitVec.ofNat 64 home) 8 =
      s.mem.readLE (a.frames+BitVec.ofNat 64 home) 8 := by
  apply Lower.readLE_congr
  intro byte byteBound
  apply Arm64.Conformance.exec_frame
  intro address width member
  have equal : (address,width) = (s.readX rn true+offset,8) := List.mem_singleton.mp member
  obtain ⟨rfl,rfl⟩ := Prod.mk.inj equal
  intro index small same
  apply outside index small home (List.mem_singleton_self home) byte byteBound
  rw [←same]
  simp only [BitVec.ofNat_add,BitVec.add_assoc]

theorem origin_classified_same_value (a : EntryInput) (host : Addr) (s : Arm64.State) (rt rn : Reg) (offset : Addr)
    (classified : FrameClass a.frames (s.readX rn true+offset) 8)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) (home : Nat) (aligned : home%8 = 0) (bounded : home+8 ≤ 25904)
    (fact : OriginFact) (oldHolds : fact.Holds a host (s.mem.readLE (a.frames+BitVec.ofNat 64 home) 8))
    (valueHolds : fact.Holds a host (s.readX rt)) :
    fact.Holds a host ((Arm64.exec (.memory false .x rt rn (.offset offset)) s).mem.readLE
      (a.frames+BitVec.ofNat 64 home) 8) := by
  rcases classified with external | ⟨_,writeOffset,member,address⟩
  · rw [origin_scope_store_word a s rt rn offset home]
    · exact oldHolds
    · intro byte small off singleton k kSmall equal
      have offEq : off = home := List.mem_singleton.mp singleton
      subst off
      have numeric := Lower.add_toNat a.frames (home+k) (by omega)
      apply external byte small
      rw [equal,numeric]
      omega
  · obtain ⟨slot,encoding,_value,_notLink⟩ := SPromote.BorrowedFacts.slot writeOffset member
    have slotBound := slot.isLt
    have homeSmall : home < 2^64 := by omega
    have writeSmall : 8*slot.val < 2^64 := by omega
    have writeValue : (BitVec.ofNat 64 (8*slot.val)).toNat = 8*slot.val := by
      rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt writeSmall]
    have homeValue : (BitVec.ofNat 64 home).toNat = home := by
      rw [BitVec.toNat_ofNat,Nat.mod_eq_of_lt homeSmall]
    rw [origin_word_store_memory,address,encoding,
      private_read_write s.mem a.frames (BitVec.ofNat 64 (8*slot.val)) (BitVec.ofNat 64 home) (s.readX rt) nowrap
        (by rw [writeValue]; omega) (by rw [homeValue]; exact aligned)
        (by rw [writeValue]; omega) (by rw [homeValue]; exact bounded)]
    split
    · exact valueHolds
    · exact oldHolds

theorem origin_store_retained_homes (a : EntryInput) (host : Addr) (facts : OriginState)
    (s : Arm64.State) (homes : OriginHomesHold a host facts s.mem) (registers : OriginRegistersHold a host facts s)
    (valid : ∀ home fact, (home,fact) ∈ facts.homes → home%8 = 0 ∧ home+8 ≤ 25904)
    (rt rn : Reg) (offset : Addr) (classified : FrameClass a.frames (s.readX rn true+offset) 8)
    (nowrap : a.frames.toNat+25904 ≤ 2^64) :
    OriginHomesHold a host {facts with homes := facts.homes.filter fun pair =>
      !SPromote.Context.proposal.taken.contains pair.1 || originEntails (originGP facts rt) pair.2}
      (Arm64.exec (.memory false .x rt rn (.offset offset)) s).mem := by
  intro home information member
  have members := List.mem_filter.mp member
  obtain ⟨aligned,bounded⟩ := valid home information members.1
  rcases Bool.or_eq_true_iff.mp members.2 with outside | value
  · have notTaken : home ∉ SPromote.Context.proposal.taken := by simpa using outside
    rw [origin_classified_store_word a s .x rt rn (.offset offset) classified nowrap home aligned bounded (fun _ => notTaken)]
    exact homes home information members.1
  · exact origin_classified_same_value a host s rt rn offset classified nowrap home aligned bounded information
      (homes home information members.1)
      (origin_entails_sound a host (s.readX rt) _ information value (origin_gp_holds a host facts s registers rt))

#print axioms origin_store_retained_homes

#print axioms origin_forget_borrowed_homes
end SDscan.Split.InlineIdent
