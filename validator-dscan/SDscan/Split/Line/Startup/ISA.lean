import SDscan.Split.Line.Startup.Sound

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — interpret each positive startup scratch assignment in the pinned ISA.
namespace SDscan.Split.Line.Startup
open Validator Arm64 Showcase.FragmentV1
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

theorem value_gp (a : EntryInput) (state : Arm64.State) (r : Reg) (physical : r.toNat < 31) :
    value a state r.toNat = rootValue a state r.toNat := by
  simp only [value,rootValue,physical,↓reduceDIte]

theorem dst_assignment (a : EntryInput) (source target : Arm64.State) (rd : Reg) (reference slot ref : Nat)
    (assigned : (if rd.toNat < 31 then some (rd.toNat,reference) else none) = some (slot,ref))
    (bound : reference ≤ 34)
    (output : rd.toNat < 31 → value a target rd.toNat = sourceValue a source reference) :
    slot < 33 ∧ ref ≤ 34 ∧ value a target slot = sourceValue a source ref := by
  by_cases physical : rd.toNat < 31
  · simp only [physical,↓reduceIte] at assigned
    obtain ⟨slotSame,refSame⟩ := Prod.mk.inj (Option.some.inj assigned)
    rw [←slotSame,←refSame]
    exact ⟨by omega,bound,output physical⟩
  · simp only [physical,↓reduceIte] at assigned
    contradiction

theorem add_right_zero (a : EntryInput) (s : Arm64.State) (rd rn rm : Reg) (physical : rd.toNat < 31)
    (zero : s.readX rm = 0) :
    value a (Arm64.exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s) rd.toNat = s.readX rn := by
  change value a (execAdd s .x64 false false rd rn (.shifted rm .lsl 0)) rd.toNat = _
  simp +decide [value,physical,execAdd,Arm64.State.read,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,zero,Lower.add_value]

theorem add_left_zero (a : EntryInput) (s : Arm64.State) (rd rn rm : Reg) (physical : rd.toNat < 31)
    (zero : s.readX rn = 0) :
    value a (Arm64.exec (.addSub .x64 false false rd rn (.shifted rm .lsl 0)) s) rd.toNat = s.readX rm := by
  change value a (execAdd s .x64 false false rd rn (.shifted rm .lsl 0)) rd.toNat = _
  simp +decide [value,physical,execAdd,Arm64.State.read,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,Arm64.shift,zero,Lower.add_value]

theorem add_eight (a : EntryInput) (s : Arm64.State) (rd rn : Reg) (physical : rd.toNat < 31)
    (sourcePhysical : rn.toNat < 31) (pointer : s.readX rn = a.scratch) :
    value a (Arm64.exec (.addSub .x64 false false rd rn (.imm 8)) s) rd.toNat = a.scratch+8 := by
  have readSame : s.readX rn true = s.readX rn := by simp only [State.readX,sourcePhysical,↓reduceDIte]
  change value a (execAdd s .x64 false false rd rn (.imm 8)) rd.toNat = _
  simp +decide [value,physical,execAdd,Arm64.State.read,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,Arm64.operand,readSame,pointer,Lower.add_value]

theorem bitfield_zero (a : EntryInput) (s : Arm64.State) (rd rn : Reg) (physical : rd.toNat < 31)
    (zero : s.readX rn = 0) :
    value a (Arm64.exec (.bitfield .x64 false rd rn 60 59) s) rd.toNat = 0 := by
  change value a (execBitfield s .x64 false rd rn 60 59) rd.toNat = _
  simp +decide [value,physical,execBitfield,Arm64.State.read,Arm64.State.write,Arm64.State.writeX,
    Arm64.Width.bits,zero]

#print axioms add_eight
#print axioms bitfield_zero
end SDscan.Split.Line.Startup
