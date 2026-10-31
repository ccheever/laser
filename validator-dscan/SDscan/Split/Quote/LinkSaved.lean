import SDscan.Split.Quote.LinkActions
import SShape.Split.Control.Saved

/-! [inferred] Actual saved-LR stores establish a typed initialized word;
the actual load's access permission activates that word's origin assertion.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — use initialized real saved-link payloads.
-/
namespace SDscan.Split.Quote
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem LinkState.saved_store (run : Run 2) (state : FragmentV1Machine.State)
    (before : LinkState run state) (frame : state.machine.x 6 = run.a.frames) (off : Addr)
    (alignment : off.toNat%8 = 0) (bound : off.toNat+8 ≤ 25904) :
    LinkState run (Word.exec (.memory false .x 30 6 (.offset off)) state) := by
  let slot : Fin 3238 := ⟨off.toNat/8,by omega⟩
  have numeric : 8*slot.val = off.toNat := by dsimp only [slot]; omega
  have encoding : BitVec.ofNat 64 (8*slot.val) = off := by rw [numeric,BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have words := STune.Split.Control.link_words_store run.a.frames (fun value _ => ReturnOrigin run value)
    state state slot frame frame run.entry.frameNoWrap before.words before.link
  rw [encoding] at words
  exact ⟨before.link,words⟩

theorem LinkState.saved_load (run : Run 2) (state : FragmentV1Machine.State)
    (before : LinkState run state) (frame : state.machine.x 6 = run.a.frames) (off : Addr)
    (member : off.toNat ∈ SPromote.Context.links)
    (safe : Word.Safe [.memory true .x 30 6 (.offset off)] state) :
    ReturnOrigin run ((Word.exec (.memory true .x 30 6 (.offset off)) state).machine.x 30) := by
  have permission := safe.1 ⟨true,state.machine.x 6+off,8⟩ (by simp [Lower.accesses,Arm64.address,Arm64.State.readX,Arm64.Size.bytes])
  obtain ⟨_nowrap,_region,_found,_regionNoWrap,_start,_end,initialized⟩ := permission
  have first : state.initialized (state.machine.x 6+off) = true := by
    simpa only [BitVec.add_zero] using initialized 0 (by change (0 : Nat) < 8; decide)
  rw [frame] at first
  have encoded : BitVec.ofNat 64 off.toNat = off := by rw [BitVec.ofNat_toNat,BitVec.setWidth_eq]
  have known := before.words off.toNat member (by rw [encoded]; exact first)
  change ReturnOrigin run ((Arm64.exec (.memory true .x 30 6 (.offset off)) state.machine).x 30)
  rw [SShape.Split.Control.saved_load_value state.machine run.a.frames frame off]
  simpa only [encoded] using known

#print axioms LinkState.saved_store
#print axioms LinkState.saved_load
end SDscan.Split.Quote
