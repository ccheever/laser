import SDscan.Split.InlineIdent.ScalarHelper.Context

/-! [inferred] Numeric cursor bounds make the scalar lookahead active within the padded descriptor.
-- @ref LLP 0002.003#118-s4-the-route — allow a logical limit through n+1 while retaining 64 readable padding bytes.
-/
namespace SDscan.Split.InlineIdent.ScalarHelper
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_context_active (a : EntryInput) (memory : Mem) (limit cursor : Nat)
    (s : FragmentV1Machine.State) (context : ScalarContext a memory limit s cursor) (active : cursor < limit) :
    s.machine.x 11 < s.machine.x 10 := by
  rw [context.position,context.bound]
  simp only [BitVec.lt_def,BitVec.toNat_ofNat]
  rw [Nat.mod_eq_of_lt (by have := context.limitN; have := context.small; omega),
    Nat.mod_eq_of_lt (by have := context.limitN; have := context.small; omega)]
  exact active

theorem scalar_context_step (a : EntryInput) (memory : Mem) (limit cursor : Nat)
    (base : Addr) (s : FragmentV1Machine.State) (context : ScalarContext a memory limit s cursor)
    (pc : s.machine.pc = base+7328) (active : cursor < limit) :
    Nonempty (ScalarStep base s (ScanSpec.identKeep memory a.source cursor)) := by
  have cursorBound : cursor ≤ a.n := by have := context.limitN; omega
  have nextSmall : cursor+1 < a.n+64 := by omega
  have encoded : (BitVec.ofNat 64 cursor : Addr)+1 = BitVec.ofNat 64 (cursor+1) := by bv_omega
  have lookActive : s.machine.x 11+1 < s.machine.mem.readLE (s.machine.x 6+0x20f0) 8 := by
    rw [context.position,context.length,encoded]
    simp only [BitVec.lt_def,BitVec.toNat_ofNat]
    rw [Nat.mod_eq_of_lt (by have := context.small; omega),Nat.mod_eq_of_lt context.small]
    exact nextSmall
  have outside : OutsidePrivate (s.machine.x 6)
      (s.machine.mem.readLE (s.machine.x 6+0x20e8) 8+(s.machine.x 11+1)) := by
    rw [context.source,context.position,encoded,context.frame]
    exact context.outside (cursor+1) nextSmall
  have current : scalarCurrent s = ScanSpec.byteAt memory a.source cursor := by
    unfold scalarCurrent ScanSpec.byteAt
    rw [context.source,context.position]
    exact context.bytes cursor (by omega)
  have next : scalarNextByte s = ScanSpec.byteAt memory a.source (cursor+1) := by
    unfold scalarNextByte ScanSpec.byteAt
    rw [context.source,context.position,encoded]
    exact context.bytes (cursor+1) nextSmall
  have result := scalar_step base s pc (scalar_context_active a memory limit cursor s context active)
    (by rw [context.frame]; exact context.frameNoWrap) lookActive outside
  have keep : Showcase.Spec.continues (scalarCurrent s) (scalarNextByte s) = ScanSpec.identKeep memory a.source cursor := by
    rw [current,next]
    rfl
  rw [keep] at result
  exact result

#print axioms scalar_context_step
end SDscan.Split.InlineIdent.ScalarHelper
