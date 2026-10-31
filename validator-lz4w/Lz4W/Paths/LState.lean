import Lz4W.Paths.LCopyMemory

/-! [inferred] Internal literal-loop state: the copied physical prefix and the
live scalars needed to restore the one frozen invariant.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — local copy-loop invariant.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 4000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

structure LiteralState (c : Context) (a : Abstract.State) (original s : State)
    (copied : Nat) : Prop where
  frame : MemoryFrame c.args c.entry s
  memory : LiteralMemory c a s.mem copied
  x0 : s.x 0 = ptr c.args.src (a.pos+copied)
  x2 : s.x 2 = ptr c.args.dst (a.out.size+copied)
  stable : LiteralStable original s

theorem LiteralState.image {c : Context} {a : Abstract.State} {original s : State}
    {copied : Nat} (h : LiteralState c a original s copied) : Placed c.base s.mem :=
  placed_of_frame c.contract.imageNoWrap c.contract.outputImageDisjoint c.contract.placed h.frame

theorem LiteralState.transfer {c : Context} {a : Abstract.State} {original s : State}
    {copied : Nat} (h : LiteralState c a original s copied) (size : Size)
    (hin : a.pos+copied+size.bytes ≤ c.args.n)
    (hout : a.out.size+copied+size.bytes ≤ c.args.cap) :
    LiteralState c a original (literalTransfer size s) (copied+size.bytes) := by
  have hs : MemoryFrame c.args s (literalTransfer size s) := by
    intro p hp
    apply literalTransfer_frame
    intro i hi he
    apply hp
    rw [he, h.x2]
    exact contains_range _ _ _ _ c.contract.dstNoWrap hout i hi
  exact ⟨frame_trans h.frame hs,
    literalMemory_transfer c a size s copied h.memory h.frame h.x0 h.x2 hin hout,
    by simp [h.x0, Nat.add_assoc], by simp [h.x2, Nat.add_assoc],
    literalStable_trans h.stable (literalTransfer_stable size s)⟩

theorem LiteralState.forward {c : Context} {a : Abstract.State} {original s t : State}
    {copied k : Nat} (h : LiteralState c a original s copied) (hs : Segment c s t k)
    (hm : t.mem = s.mem) (hx0 : t.x 0 = s.x 0) (hx2 : t.x 2 = s.x 2)
    (hr : LiteralStable s t) : LiteralState c a original t copied :=
  ⟨frame_trans h.frame hs.frame, hm ▸ h.memory,
    hx0.trans h.x0, hx2.trans h.x2, literalStable_trans h.stable hr⟩

end Lz4W.Paths.L
