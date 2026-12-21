-- @ref LLP 0049.017.014#chunk-contracts
import PathsISA
import Across

namespace ReaderISA
open O2.ISA Arm64
set_option maxHeartbeats 2000000

def words (a : IndexRead.Code) := a.words.map iv

-- All word and register claims refer to the same body. Refuse a
-- truncating projection from a K natural to a 32-bit instruction.
structure Checked (a : IndexRead.Code) : Prop where
  fits : ∀ w ∈ a.words, w < 2^32
  arm : Executes (words a) a.scratch
  laser : IndexRead.Implements a

-- Capture the actual entry registers and byte memory at the caller.
def regs (s : K) : Route.State := { r := fun n => s.x (BitVec.ofNat 5 n) }
def bytes (m : O2.ISA.Mem) : Octets.Mem := fun j => UInt8.ofBitVec (m.read8 (uv j))
def view (s : K) : Octets.View := ⟨bytes s.mem,[]⟩

-- No memory projection at the exit. Use the CPU model's own readback,
-- exact write, exterior cells and mapping preservation.
def Post (a : IndexRead.Code) (s : K) (q : CPU) (b expect : U) (final : CPU) : Prop :=
  ∃ t, final = K.place t q (s.x 30) ∧ EndState a.scratch s t ∧
    t.mem = s.mem.write64 (s.x 5) expect ∧ t.mem.read64 (s.x 5) = expect ∧
    (s.mem.canRead (s.x 5) 8 → t.mem.canRead (s.x 5) 8) ∧
    Stable s.mem t.mem ∧ Loaded (words a) t.mem b ∧
    ∀ p, ¬Within (s.x 5) 8 p → t.mem.cells p = s.mem.cells p

def Installed (a : IndexRead.Code) (s : K) (expect : U) : Prop :=
  ∀ (q : CPU) (prog : Program) (b : U), Loaded (words a) s.mem b →
    (∃ final, Path prog (s.place q b) final ∧ Post a s q b expect final) ∧
    StepReaches prog (Post a s q b expect) (s.place q b)

variable {a : IndexRead.Code} {s : K}

-- Both a finite executing path and reachability along every successor.
-- This derivation is independent of the K interpreter and its fuel.
theorem installed (arm : Executes (words a) a.scratch) (rights : Allowed s) :
    Installed a s (value s) := by
  intro q prog b code
  obtain ⟨t,body,done⟩ := arm s rights
  have ret := done.regs 30 (by decide) (by decide) (Or.inl (by decide))
  have path := body q prog b code
  rw [show loc b 0 = b from BitVec.add_zero _,target,ret] at path
  have stable : Stable s.mem t.mem := done.image.symm ▸ stable64 _ _ (value s) rights.1
  have post : Post a s q b (value s) (t.place q (s.x 30)) := by
    refine ⟨t,rfl,done,done.image,?_,?_,stable,stable.loaded b code,?_⟩
    · rw [done.image,read64Write]
    · rw [stable.read]; exact id
    intro p h
    rw [done.image,cell64 _ _ _ _ h]
  exact ⟨⟨_,path,post⟩,path.reaches (.here post)⟩

theorem width (s : K) (n : R) :
    (s.w n).toNat = Staging.count (s.x n) := by
  rw [Staging.width]
  rfl

theorem loadValue (m : O2.ISA.Mem) (p : U) (space : p.toNat+4 < 2^64) :
    widen (m.read32 p) = IndexRead.readAt (bytes m) p.toNat := by
  have atByte (j : Nat) (ok : j < 4) :
      (bytes m (p.toNat+j)).toBitVec = m.read8 (p+uv j) := by
    rw [← Octets.plus p j (by omega)]
    unfold bytes uv
    rw [BitVec.ofNat_toNat]
    rfl
  have first := atByte 0 (by decide)
  simp only [Nat.add_zero] at first
  unfold AsmCore.Mem.read32 IndexRead.readAt Octets.get4
  rw [first,atByte 1 (by decide),atByte 2 (by decide),atByte 3 (by decide)]
  change widen _ = narrow (widen _)
  rw [narrow,lowWiden]

theorem location (s : K) {base : Nat} (addr : (s.x 0).toNat = base)
    (limit : base + AccessAt.offset (regs s) + 4 < 2^64) :
    (address s).toNat = base + AccessAt.offset (regs s) := by
  have eq : AccessAt.offset (regs s) = 4 * Staging.count (s.x 4) := rfl
  rw [eq] at limit ⊢
  unfold address
  rw [BitVec.shiftLeft_eq_mul_twoPow,BitVec.toNat_add,addr,BitVec.toNat_mul]
  change (base + (Staging.count (s.x 4) * 4) % 2^64) % 2^64 = _
  omega

end ReaderISA
