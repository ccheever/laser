import SClean.AccessComputations
import SClean.PoolGeometry
import Validator.Showcase.LaneLemmas

/-!
[inferred] A successful canonical byte-pool access transports to a different
pool base with the same index and byte value. Source success supplies the
index bound; target extent and initialized bytes are explicit heap obligations.
-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — close the positive canonical-pool address/read adapter.
-/
namespace SClean.PoolAccess
open Validator Showcase.FragmentV1 Lower.FragmentV1 PoolExpressions AccessComputations
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

def byteField : Field := ⟨"value",0,.int .w8 .unsigned⟩

theorem address_byte (b : Buffer) (index : Nat) : address b sourceLayout byteField index = b.base+BitVec.ofNat 64 index := by
  simp [address,sourceLayout,byteField,BitVec.ofNat_add,BitVec.ofNat_toNat]

theorem read_byte (memory : Mem) (addr : Addr) : byteField.ty.read memory addr = .bits .w8 (memory addr) := by
  have byte := Showcase.readLE_byte memory addr 1 0 (by decide)
  have single : memory.readLE addr 1 = memory addr := by
    change (memory.readLE addr 1).extractLsb' 0 (8*1) = memory (addr+0#64) at byte
    simpa only [BitVec.extractLsb'_eq_self,BitVec.add_zero] using byte
  simp only [byteField,Ty.read,Width.bits,show 8/8 = 1 from rfl,single,BitVec.setWidth_eq]

theorem replay_pool (move : Addr → Addr) (p : Program) (program : ProgramContract p) (f : Frame) (s t : State)
    (cells : s.cells = t.cells) (name fieldName : Name) (index : Expr) (b : Buffer) (field : Field) (addr : Addr)
    (role : b.role = .constant) (layout : b.layout = "u8") (length : b.length = 309)
    (access : accessAddress p f s name index fieldName false = .ok (b,field,addr,true))
    (targetNoWrap : (move b.base).toNat+309 ≤ 2^64)
    (initialized : ∀ i, i < 309 → initializedRange t (move b.base+BitVec.ofNat 64 i) 1 = true)
    (bytes : ∀ i, i < 309 → s.mem (b.base+BitVec.ofNat 64 i) = t.mem (move b.base+BitVec.ofNat 64 i)) :
    ∃ i, i < 309 ∧ addr = b.base+BitVec.ofNat 64 i ∧
      accessAddress p (frame move f) t name index fieldName false =
        .ok (buffer move b,field,move b.base+BitVec.ofNat 64 i,true) ∧
      field.ty.read s.mem addr = field.ty.read t.mem (move b.base+BitVec.ofNat 64 i) := by
  obtain ⟨selected,width,bits,found,layoutFound,valid,fieldFound,evaluated,addrEq,accepted⟩ :=
    AccessComputations.parts p f s name fieldName index false b field addr access
  have actualLayout : p.layout b.layout = .ok sourceLayout := by rw [layout]; exact program.2.2.2.2.2.2.2.1
  have sameLayout := Except.ok.inj (layoutFound.symm.trans actualLayout)
  subst selected
  have fieldMember := List.mem_of_find?_eq_some fieldFound
  have sameField : field = byteField := by simpa only [sourceLayout,byteField,List.mem_singleton] using fieldMember
  subst field
  have indexBound : bits.toNat < 309 := by
    simp only [checked,Bool.and_eq_true,decide_eq_true_eq] at accepted
    rw [length] at accepted
    exact accepted.1.1.1.1
  have moved : (frame move f).buffer name = .ok (buffer move b) := by rw [PoolExpressions.lookup,found]; rfl
  have targetLayout : p.layout (buffer move b).layout = .ok sourceLayout := actualLayout
  have targetEval := (PoolExpressions.expression move f s t cells index).trans evaluated
  have targetChecked : checked (buffer move b) sourceLayout byteField bits.toNat t false = true := by
    have init := initialized bits.toNat indexBound
    simp only [BitVec.ofNat_toNat] at init
    have endBound : (move b.base).toNat+bits.toNat+1 ≤ 2^64 := by omega
    unfold checked
    rw [address_byte]
    simp [sourceLayout,byteField,buffer,role,length,Ty.bytes,Width.bits,indexBound,targetNoWrap,endBound,init,Nat.mod_one]
  have targetAccess := AccessComputations.replay p (frame move f) t name fieldName index false
    (buffer move b) sourceLayout byteField width bits moved targetLayout valid fieldFound targetEval
  rw [targetChecked,address_byte] at targetAccess
  have pointer : (buffer move b).base = move b.base := by simp [buffer,role]
  rw [pointer] at targetAccess
  have sourceAddress : addr = b.base+BitVec.ofNat 64 bits.toNat := addrEq.trans (address_byte b bits.toNat)
  refine ⟨bits.toNat,indexBound,sourceAddress,targetAccess,?_⟩
  rw [sourceAddress,read_byte,read_byte,bytes bits.toNat indexBound]

#print axioms replay_pool
end SClean.PoolAccess
