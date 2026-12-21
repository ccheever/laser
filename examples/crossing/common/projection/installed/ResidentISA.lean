-- @ref LLP 0049.017.014#chunk-contracts
import Physical

namespace ReaderISA
open O2.ISA
set_option maxHeartbeats 1800000

def returned (f : CPU) : K := ⟨f.regs,f.sp,f.pstate,f.mem⟩

-- Retain *every* allocation, even one unrelated to this request.
-- Writable does not itself imply disjoint from the resident data.
def SafeReturn (a : IndexRead.Code) (s : K) (expect : U)
    (t : Pins.Table) (whereAt : AccessAt.Location) :=
  Installed a s expect ∧ ∀ q b final, Post a s q b expect final →
    let u := returned final
    u.mem.canRead (u.x 5) 8 ∧ u.mem.read64 (u.x 5) = expect ∧
      AccessAt.Resident t whereAt (regs u) (view u)

variable {a : IndexRead.Code} {s : K} {expect : U} {t : Pins.Table}
  {whereAt : AccessAt.Location}

theorem safe (ready : Installed a s expect)
    (res : AccessAt.Resident t whereAt (regs s) (view s))
    (rd : s.mem.canRead (s.x 5) 8) : SafeReturn a s expect t whereAt := by
  refine ⟨ready,?_⟩
  rintro q b final ⟨u,rfl,endState,_,answer,access,_,_,frame⟩
  have same := endState.regs 5 (by decide) (by decide) (Or.inl (by decide))
  change u.mem.canRead (u.x 5) 8 ∧ u.mem.read64 (u.x 5) = expect ∧
    AccessAt.Resident t whereAt (regs u) (view u)
  rw [same]
  have ptr : (regs u).r 5 = (regs s).r 5 := same
  refine ⟨access rd,answer,⟨by rw [ptr]; exact res.result,res.separated,?_⟩⟩
  intro j snap live
  obtain ⟨aligned,size,apart,stored⟩ := res.image j snap live
  rw [ptr]
  refine ⟨aligned,size,apart,?_⟩
  intro k inside
  have room : (s.x 5).toNat+8 < 2^64 := res.result.1
  change Octets.Apart _ _ (s.x 5).toNat 8 at apart
  unfold Octets.Apart at apart
  have away : ¬Within (s.x 5) 8 (uv (whereAt j+k)) := by
    rintro ⟨i,hi,eq⟩
    have offset := congrArg BitVec.toNat eq
    rw [uv,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega),Octets.plus _ i (by omega)] at offset
    omega
  change UInt8.ofBitVec (u.mem.read8 (uv (whereAt j+k))) = _
  rw [read8Same _ (frame _ away)]
  exact stored k inside

end ReaderISA
