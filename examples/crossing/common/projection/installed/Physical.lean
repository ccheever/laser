-- @ref LLP 0049.017.014#chunk-contracts
import InstallISA

namespace ReaderISA
open O2.ISA LaserP.Settlement
set_option maxHeartbeats 2000000

-- The host supplies the same correspondence as before, now on bytes
-- from CPU memory. Only the requested in-bounds word needs permission.
structure Grant (s : K) (base : Nat) (data : ByteArray) : Prop where
  reply : s.mem.canRead (s.x 5) 8
  write : s.mem.canWrite (s.x 5) 8
  read : s.x 2 = s.x 3 → AccessAt.offset (regs s) + 4 ≤ data.size →
    s.mem.canRead (uv (base + AccessAt.offset (regs s))) 4

def expected (s : K) (data : ByteArray) :=
  if s.x 2 = s.x 3 ∧ AccessAt.offset (regs s) + 4 ≤ data.size
  then AccessAt.payload data (AccessAt.offset (regs s)) else IndexRead.missed

def Joint (a : IndexRead.Code) (s : K) (base : Nat) (data : ByteArray) :=
  AccessAt.Reads a (regs s) (view s) base data ∧ Installed a s (expected s data)

variable {a : IndexRead.Code} {s : K} {t : Pins.Table} {i : Nat} {snap : Snapshot}
  {whereAt : AccessAt.Location}

-- Prove the reply directly from the retained bytes, without assuming
-- an execution of the K model or equality of the interpreters.
theorem physical (arm : Executes (words a) a.scratch)
    (resident : AccessAt.Resident t whereAt (regs s) (view s))
    (link : AccessAt.Bound t i whereAt (regs s))
    (owner : t.heap.data i = some snap) (valid : Pins.Valid t)
    (rights : Grant s (whereAt i) (Receipt.joined snap.pair)) :
    Installed a s (expected s (Receipt.joined snap.pair)) := by
  let data := Receipt.joined snap.pair
  have nz : s.x 2 ≠ 0 := by
    have pos : 0 < (s.x 2).toNat := ((valid i).2 _ link.live).1
    intro eq
    rw [eq] at pos
    exact Nat.lt_irrefl 0 pos
  have len : data.size = 4 * Staging.count (s.x 1) := link.length _ owner
  have off : AccessAt.offset (regs s) = 4 * Staging.count (s.x 4) := rfl
  have yes : pass s ↔ s.x 2 = s.x 3 ∧ AccessAt.offset (regs s)+4 ≤ data.size := by
    rw [pass,width,width,off,len]
    exact ⟨fun h => ⟨h.2.1,by omega⟩,fun h => ⟨nz,h.1,by omega⟩⟩
  change Installed a s (expected s data)
  by_cases ok : pass s
  · obtain ⟨same,inside⟩ := yes.mp ok
    have mem := resident.image i snap owner
    have size : whereAt i + data.size < 2^64 := mem.2.1
    have addr := location s (base := whereAt i) link.base (by omega)
    have rd := rights.read same inside
    rw [← addr,uv,BitVec.ofNat_toNat] at rd
    have e := installed (a := a) arm (s := s) ⟨rights.write,fun _ => rd⟩
    have inMem := AccessAt.value (b := data) (m := bytes s.mem) mem.2.2.2 inside
    rw [value,ite_eq_left ok,read,loadValue _ _ (by omega),addr,inMem] at e
    rw [expected,ite_eq_left ⟨same,inside⟩]
    exact e
  have e := installed (a := a) arm (s := s) ⟨rights.write,fun h => (ok h).elim⟩
  rw [value,ite_eq_right ok] at e
  rw [expected,ite_eq_right (fun h => ok (yes.mpr h))]
  exact e

theorem joint (proof : Checked a)
    (resident : AccessAt.Resident t whereAt (regs s) (view s))
    (link : AccessAt.Bound t i whereAt (regs s))
    (owner : t.heap.data i = some snap) (valid : Pins.Valid t)
    (rights : Grant s (whereAt i) (Receipt.joined snap.pair)) :
    Joint a s (whereAt i) (Receipt.joined snap.pair) :=
  ⟨AccessAt.project proof.laser resident link valid owner,
   physical proof.arm resident link owner valid rights⟩

end ReaderISA
