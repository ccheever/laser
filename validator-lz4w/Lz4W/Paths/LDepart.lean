import Lz4W.Paths.LPrologue
import Lz4W.Paths.LState

/-! [inferred] Exact literals depart to final checks precisely at source end.
The token nibble restores the final-literal scalar after the tail consumes x7.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — final versus offset.
-/
namespace Lz4W.Paths.L
open Validator Arm64 Split Machine
set_option maxRecDepth 16384
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option linter.unusedSimpArgs false

def nibbleValue (token : Nat) : Addr :=
  (((BitVec.ofNat 32 token).rotateRight 4 &&& 0xffffffff#32) &&& 0x0fffffff#32).setWidth 64

theorem nibbleValue_eq (token : Nat) (ht : token < 256) :
    nibbleValue token = BitVec.ofNat 64 (token/16) := by
  have h : ∀ t : Fin 256, nibbleValue t.val = BitVec.ofNat 64 (t.val/16) := by decide
  exact h ⟨token,ht⟩

theorem literal_shift_eq (s : State) (token : Nat) (ht : token < 256)
    (hx6 : s.x 6 = BitVec.ofNat 64 token) :
    exec (word 105) s = {s.writeX 7 (BitVec.ofNat 64 (token/16)) with pc := s.pc+4} := by
  have masks : (decodeBitMasks .w32 false 31 4 false).getD (0,0) =
      (0xffffffff#64,0x0fffffff#64) := by decide
  rw [word_105]
  simp only [Lower.exec_bitfield,execBitfield,show (.w32 == Width.x64) = false from rfl,masks]
  simp [State.read,State.readX,State.write,Width.bits,hx6,←nibbleValue_eq token ht,nibbleValue]

theorem literal_depart_eq (s : State) (token : Nat) (ht : token < 256)
    (hx6 : s.x 6 = BitVec.ofNat 64 token) :
    execute [105,106,107] s =
      {s.writeX 7 (BitVec.ofNat 64 (token/16)) with
        flags := cmpFlags (s.x 0) (s.x 1),
        pc := if s.x 0 = s.x 1 then s.pc+524 else s.pc+12} := by
  simp only [execute, Machine.execWords,literal_shift_eq s token ht hx6,word_106,word_107,exec_cmp,Lower.exec_branchCond]
  simp [operandSP,operand,shift,State.read,State.readX,State.writeX,Width.bits,
    BitVec.add_assoc]

theorem literal_depart_segment (c : Context) (s : State)
    (hp : Placed c.base s.mem) (hpc : s.pc = pc c 105) :
    Segment c s (execute [105,106,107] s) 3 := by
  apply follows_segment c [105,106,107] s hp
  simp [Follows, Machine.WordsSafe, and_assoc,exec_cmp,Lower.exec_bitfield,hpc,AccessSafe,accesses,pc,ptr,BitVec.add_assoc]

theorem literal_exact_depart (c : Context) (a : Abstract.State) (original s : State)
    (len token : Nat) (h : LiteralState c a original s len)
    (hpc : s.pc = pc c 105) (hx1 : s.x 1 = ptr c.args.src c.args.n)
    (hx6 : s.x 6 = BitVec.ofNat 64 token) (htoken : tokenLength token len)
    (hin : a.pos+len ≤ c.args.n) :
    ∃ t, Segment c s t 3 ∧ LiteralState c a original t len ∧
      t.pc = (if a.pos+len = c.args.n then pc c 236 else pc c 108) ∧
      t.x 7 = BitVec.ofNat 64 (min 15 len) := by
  let t := execute [105,106,107] s
  have hs := literal_depart_segment c s h.image hpc
  have he := literal_depart_eq s token htoken.1 hx6
  refine ⟨t,hs,?_,?_,?_⟩
  · apply h.forward hs
    · rw [he]; rfl
    · rw [he]; rfl
    · rw [he]; rfl
    · intro r hr
      rw [he]
      have hn : r.val ≠ 7 := by simp only [List.mem_cons,List.not_mem_nil,or_false] at hr; omega
      simp [State.writeX,hn]
  · change (execute _ s).pc = _
    rw [he]
    have hc : s.x 0 = s.x 1 ↔ a.pos+len = c.args.n := by
      rw [h.x0,hx1]
      exact ptr_eq_ptr c.args.src c.args.n _ _ c.contract.srcNoWrap hin (Nat.le_refl _)
    simp [hc,hpc,pc,ptr,BitVec.add_assoc]
  · change (execute _ s).x 7 = _
    rw [he]
    change BitVec.ofNat 64 (token/16) = _
    rw [htoken.2]

end Lz4W.Paths.L
