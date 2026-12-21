-- @ref LLP 0049.017.014#chunk-contracts
import SharedPages

-- Finite controls on the external semantics, separate from the proofs.
-- Populate the two regions differently. Leave the lengths' high halves
-- dirty. A perturbed branch may still lead to the correct output store.
namespace InPlace.Probes
open O2.ISA ReaderISA ReaderISA.Sample

def live := uv (seed+1)
def fixture := layout fun p => if p < 28672 then 17 else 34

def run (c : Split.Caller) (i : I) (name : U := live) (m := fixture) : CPU :=
  Images.walk ((callAt m (seed+1) name i).place default (uv c.base)) 24

def result (u : CPU) (v : U) :=
  u.pc == 65536 && u.status == .Running && u.regs.read 0 == 0 && u.regs.read 19 == 91 &&
  u.mem.read64 (uv 40000) == v

def correct (c : Split.Caller) :=
  result (run c 7) 0x11111111 && result (run c 8) 0x22222222 &&
  result (run c 15) 0x22222222 && result (run c 16) miss &&
  result (run c 0xffffffff) miss && result (run c 0 1) miss

def mask (c : Split.Caller) (i n : Nat) :=
  let changed := {c with image := c.image.set i (c.image[i]!.xor n)}
  let m : Mem := ⟨fun p => code p.toNat c.base changed.code <|> fixture.cells p⟩
  run c 8 live m

def detects (c : Split.Caller) :=
  -- Flip which pointer is selected, compare at full width, or transfer
  -- with link. That last change writes the right answer but loses LR.
  !result (mask c 1 4096) 0x22222222 &&
  !result (mask c 0 (2^31)) 0x22222222 &&
  (mask c 7 (2^31)).mem.read64 (uv 40000) == 0x22222222 &&
  !result (mask c 7 (2^31)) 0x22222222

#guard correct Split.indexed
#guard correct Split.unfolded
#guard detects Split.indexed
#guard detects Split.unfolded

def vary (c : Split.Caller) (i : I) (x n y k : U) (m := fixture) :=
  let s := (callAt m (seed+1) live i).set 6 (0xffffffff00000000 ||| widen i)
  let args := (((s.set 0 x).set 1 n).set 2 y).set 3 k
  Images.walk (args.place default (uv c.base)) 24

def absent : Mem := ⟨fun p => if region p.toNat then none else fixture.cells p⟩

def edges (c : Split.Caller) :=
  let changed := {c with image := c.image.set 2 (c.image[2]!.xor 4096)}
  let m : Mem := ⟨fun p => code p.toNat c.base changed.code <|> fixture.cells p⟩
  result (vary c 0xffffffff 0 0xffffffff 28672 1) 0x22222222 &&
  result (vary c 0xffffffff 0 0xffffffff 0 0) miss &&
  result (vary c 16 24576 8 28672 8 absent) miss &&
  (vary c 15 24576 8 28672 8 absent).status == .Exception "permission fault" &&
  result (vary c 0 0 0 28672 8) 0x22222222 &&
  result (vary c 8 24576 8 0 0) miss &&
  result (vary c 4 28672 2 24576 6) 0x11111111 &&
  result (vary c 4 28672 2 24576 6 m) miss

#guard edges Split.indexed
#guard edges Split.unfolded

def nop := {Split.indexed with image := Split.indexed.image.set 7 0xd503201f}

-- Fallthrough has exactly the right observable result at this placement.
-- The instruction demand still fails.
#guard result (run nop 8 live ⟨fun p => code p.toNat nop.base nop.code <|> fixture.cells p⟩) 0x22222222

theorem distinct : ¬Split.Front nop IndexRead.indexed := by
  intro f
  obtain ⟨_,decoded,_⟩ := f.tail
  change some Arm64.Instr.nop = some (.b _) at decoded
  contradiction

-- Even if the host gives the result write permission on a payload,
-- no consecutive-call grant can be constructed at this address.
theorem overlap (t : Arm.S) (m : Mem) :
    ¬Ready {pair with out := uv pair.y} t m := by
  intro ok
  have bad := ok.isolated pair.y (.inr rfl) 0 (by decide)
  exact bad ⟨0,by decide,by rw [Nat.add_zero]; exact (BitVec.add_zero _).symm⟩

#print axioms overlap
#print axioms distinct
end InPlace.Probes
