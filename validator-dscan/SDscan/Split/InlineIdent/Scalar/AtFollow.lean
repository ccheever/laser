import SDscan.Split.InlineIdent.Scalar.AtCall
import SDscan.Split.InlineIdent.Scalar.FollowRead

/-! [inferred] Actual PCs through the active bounded-byte helper.
-- @ref LLP 0002.003#34-producers — source call summaries include the concrete branch decisions.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

theorem scalar_at_body_follows (base : Addr) (s : Arm64.State) (pc : s.pc = base+5072)
    (active : s.mem.readLE (s.x 6+0x8b0) 8 < s.mem.readLE (s.x 6+0x8e8) 8) :
    Follows atScalarAt base scalarAtBodyIndices s := by
  have activeNat : (s.mem.readLE (s.x 6+2224#64) 8).toNat < (s.mem.readLE (s.x 6+2280#64) 8).toNat := active
  have inactiveNat : ¬(s.mem.readLE (s.x 6+2280#64) 8).toNat ≤ (s.mem.readLE (s.x 6+2224#64) 8).toNat := by
    have order := active
    simp only [BitVec.lt_def] at order
    omega
  simp [Follows,SShape.Split.Control.machineFollows,scalarAtBodyIndices,atScalarAt,scalarAtCode,
    Arm64.execMemory,Arm64.address,Arm64.writeback,Arm64.execAdd,Arm64.execLogical,
    Arm64.State.read,Arm64.State.write,Arm64.Width.bits,Arm64.State.readX,Arm64.State.writeX,
    Arm64.operand,Arm64.shift,Arm64.Size.bytes,Arm64.condition,Lower.sub_carry,
    BitVec.ule_eq_decide,BitVec.le_def,inactiveNat,activeNat,BitVec.add_assoc,pc]

#print axioms scalar_at_body_follows
end SDscan.Split.InlineIdent
