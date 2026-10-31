import SDscan.Split.Quote.CallGraph.Meaning

/-! [inferred] Saved LR stores replace one typed word and frame every other
saved slot; loads use the actual source access permission.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — exact caller context travels in initialized machine words.
-/
namespace SDscan.Split.Quote.CallGraph
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem store_homes (run : Run 2) (facts : Abs) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) (bounded : Bounded facts)
    (before : Meaning run facts state) (off : Addr) (alignment : off.toNat%8 = 0) (extent : off.toNat+8 ≤ 25904) :
    HomesKnown run (store facts off.toNat) (Word.exec (.memory false .x 30 6 (.offset off)) state) := by
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have old (offset : Nat) (tag : Tag) (member : (offset,tag) ∈ facts.homes) (different : offset ≠ off.toNat) :
      (Word.exec (.memory false .x 30 6 (.offset off)) state).initialized (run.a.frames+BitVec.ofNat 64 offset) = true →
      (Word.exec (.memory false .x 30 6 (.offset off)) state).machine.mem.readLE (run.a.frames+BitVec.ofNat 64 offset) 8 = value run tag := by
    have framed := STune.Split.Control.link_store_other run.a.frames state slot frame run.entry.frameNoWrap
      offset (bounded offset tag member) (by simpa only [numeric] using different)
    rw [encoding] at framed
    intro initialized
    have first : (Word.exec (.memory false .x 30 6 (.offset off)) state).initialized (run.a.frames+BitVec.ofNat 64 offset) = state.initialized (run.a.frames+BitVec.ofNat 64 offset) := by
      simpa only [BitVec.add_zero] using (framed 0 (by decide)).2
    have known := before.homes offset tag member (first.symm.trans initialized)
    have equal := Lower.readLE_congr (Word.exec (.memory false .x 30 6 (.offset off)) state).machine.mem state.machine.mem
      (run.a.frames+BitVec.ofNat 64 offset) 8 (fun byte small => (framed byte small).1)
    exact equal.trans known
  intro offset tag member initialized
  cases lr : facts.lr with
  | none =>
    have parts : (offset,tag) ∈ facts.homes ∧ offset ≠ off.toNat := by
      simpa [store,lr,List.mem_filter,bne_iff_ne] using member
    exact old offset tag parts.1 parts.2 initialized
  | some actual =>
    have parts : (offset = off.toNat ∧ tag = actual) ∨ ((offset,tag) ∈ facts.homes ∧ offset ≠ off.toNat) := by
      simpa [store,lr,List.mem_append,List.mem_filter,bne_iff_ne] using member
    rcases parts with ⟨rfl,rfl⟩ | ⟨member,different⟩
    · have payload := before.lr tag lr
      have spilled := SPromote.Ghost.spilled_value state.machine (30 : Fin 31) off.toNat
      have encoded : BitVec.ofNat 64 off.toNat = off := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
      rw [frame,encoded] at spilled
      simpa only [Word.exec,encoded,show Recipe.reg (30 : Fin 31) = (30 : Reg) from rfl] using spilled.trans payload
    · exact old offset tag member different initialized

theorem load_lr (run : Run 2) (facts : Abs) (state : FragmentV1Machine.State)
    (frame : state.machine.x 6 = run.a.frames) (before : Meaning run facts state) (off : Addr)
    (safe : Word.Safe [.memory true .x 30 6 (.offset off)] state) :
    LRKnown run {facts with lr := home facts off.toNat} (Word.exec (.memory true .x 30 6 (.offset off)) state) := by
  intro tag known
  have permission := safe.1 ⟨true,state.machine.x 6+off,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
  have first : state.initialized (state.machine.x 6+off) = true := by
    simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
  rw [frame] at first
  have encoded : BitVec.ofNat 64 off.toNat = off := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have word := before.homes off.toNat tag (lookup_member facts off.toNat tag known) (by simpa only [encoded] using first)
  change ((Arm64.exec (.memory true .x 30 6 (.offset off)) state.machine).x 30) = _
  rw [SShape.Split.Control.saved_load_value state.machine run.a.frames frame off]
  simpa only [encoded] using word

end SDscan.Split.Quote.CallGraph
