-- @ref LLP 0049.017.014#chunk-contracts
import InPlaceRelay

-- Finite controls on the external semantics, separate from the proofs.
-- Populate the two regions differently. Leave the lengths' high halves
-- dirty. A perturbed branch may still lead to the correct output store.
namespace InPlace.Probes
open O2.ISA ReaderISA ReaderISA.Sample

def live := uv (seed+1)
def fixture := layout fun p => if p < 28672 then 17 else 34

def run (c : Split.Caller) (i : I) (name : U := live) (m := fixture) : CPU :=
  Images.walk ((callAt m (seed+1) name i).place default (uv c.base)) 32

def result (u : CPU) (v : U) :=
  u.pc == 65536 && u.status == .Running && u.regs.read 0 == 0 && u.regs.read 19 == 91 &&
  u.mem.read64 (uv 40000) == v

def correct (c : Split.Caller) :=
  result (run c 7) 0x11111111 && result (run c 8) 0x22222222 &&
  result (run c 15) 0x22222222 && result (run c 16) miss &&
  result (run c 0xffffffff) miss && result (run c 0 1) miss

def alter (c : Split.Caller) (i bits : Nat) :=
  {c with image := c.image.set i (c.image[i]!.xor bits)}

def patch (c : Split.Caller) : Mem :=
  ⟨fun p => code p.toNat c.base c.code <|> fixture.cells p⟩

def mask (c : Split.Caller) (i n : Nat) :=
  run c 8 live (patch (alter c i n))

def detects (c : Split.Caller) (ptr flip compare steps : Nat) :=
  -- Flip which pointer is selected, compare at full width, or transfer
  -- with link. Stop after the helper returns, before a neighboring entry
  -- can overwrite the right answer in the last probe.
  let m := patch (alter c c.last (2^31))
  let bad := Images.walk ((callAt m (seed+1) live 8).place default (uv c.base)) steps
  !result (mask c ptr flip) 0x22222222 &&
  !result (mask c compare (2^31)) 0x22222222 &&
  bad.mem.read64 (uv 40000) == 0x22222222 &&
  bad.regs.read 30 == uv (c.base+4*c.image.length) &&
  bad.pc == bad.regs.read 30 && !result bad 0x22222222

#guard correct Split.indexed
#guard correct Split.unfolded
#guard correct Split.swap
#guard correct Split.forked
#guard detects Split.indexed 1 4096 0 17
#guard detects Split.unfolded 1 4096 0 18
#guard detects Split.swap 2 4096 0 18
#guard detects Split.forked 3 0x20000 1 21

def vary (c : Split.Caller) (i : I) (x n y k : U) (m := fixture) :=
  let s := (callAt m (seed+1) live i).set 6 (0xffffffff00000000 ||| widen i)
  let args := (((s.set 0 x).set 1 n).set 2 y).set 3 k
  Images.walk (args.place default (uv c.base)) 32

def absent : Mem := ⟨fun p => if region p.toNat then none else fixture.cells p⟩

def edges (c : Split.Caller) (i flip : Nat) :=
  let m := patch (alter c i flip)
  result (vary c 0xffffffff 0 0xffffffff 28672 1) 0x22222222 &&
  result (vary c 0xffffffff 0 0xffffffff 0 0) miss &&
  result (vary c 16 24576 8 28672 8 absent) miss &&
  (vary c 15 24576 8 28672 8 absent).status == .Exception "permission fault" &&
  result (vary c 0 0 0 28672 8) 0x22222222 &&
  result (vary c 8 24576 8 0 0) miss &&
  result (vary c 4 28672 2 24576 6) 0x11111111 &&
  result (vary c 4 28672 2 24576 6 m) miss

#guard edges Split.indexed 2 4096
#guard edges Split.unfolded 2 4096
#guard edges Split.swap 1 4096
#guard edges Split.forked 4 0x20000

-- Reject wrong width, condition, operand, scratch budget, one wrong arm,
-- branches past the cut, cycles and an implicit write to a saved register.
def accepts (c : Split.Caller) (scratch := true) :=
  decide (Wires.Checks c.code c.last (Split.demand scratch))

#guard !accepts (alter Split.swap 0 (2^31))
#guard !accepts (alter Split.swap 2 4096)
#guard !accepts (alter Split.swap 6 (2^5))
#guard !accepts Split.swap false
#guard !accepts (alter Split.forked 7 (2^16))
#guard !accepts (alter Split.forked 6 8)
#guard !accepts {Split.forked with image := Split.forked.image.set 6 0x14000000}
-- Move the subtraction result to w19 and read it there as well.
-- Only the frame check should object. Relaxing just x19 must suffice.
def spills := alter (alter Split.swap 0 (9 ^^^ 19)) 6 ((9 ^^^ 19)*32)
def relaxed : Wires.Demand := fun i => if i = 19 then none else Split.demand true i

#guard !accepts spills
#guard decide (Wires.Checks spills.code spills.last relaxed)
#guard let t := run spills 8 live (patch spills)
       t.pc == 65536 && t.regs.read 0 == 0 && t.mem.read64 (uv 40000) == 0x22222222 &&
       t.regs.read 19 == 0 && !result t 0x22222222

-- The answers are already in place before this branch. Disallow both
-- escape and nontermination even when every register passes.
def complete (c : Split.Caller) :=
  decide (Wires.Checks c.code c.image.length (Split.demand false))
#guard complete Split.indexed
#guard !complete {Split.indexed with image := Split.indexed.image.set 7 0x14000002}
#guard !complete {Split.indexed with image := Split.indexed.image.set 7 0x14000000}

-- Exercise the second calling convention with unequal lengths. At
-- index 3 an incorrect second length reads one extra word. At index 2
-- the correct answer comes from the other allocation.
def chained (c : Split.Caller) (i : I) :=
  let s := callAt (patch c) (seed+1) live i
  let args := (((s.set 0 28672).set 1 1).set 2 24576).set 3 2
  Images.walk (args.place default (uv c.base)) 36

def truncated := alter Split.relay 1 (2^31)
def wrongSize := alter Split.relay 5 ((8 ^^^ 1)*65536)
def wrongBase := alter Split.relay 1 (2*65536)

#guard result (chained Split.relay 0) 0x11111111 && result (chained Split.relay 2) 0x22222222 &&
       result (chained Split.relay 3) miss
-- The low fixture addresses hide the truncation from the result.
#guard !decide (Wires.Checks truncated.code truncated.last Relay.inputs) &&
       result (chained truncated 0) 0x11111111 && result (chained truncated 2) 0x22222222
#guard !decide (Wires.Checks wrongSize.code wrongSize.last Relay.inputs) &&
       result (chained wrongSize 3) 0x22222222
#guard !decide (Wires.Checks wrongBase.code wrongBase.last Relay.inputs) &&
       result (chained wrongBase 0) 0x22222222
#guard !decide (Wires.Checks Split.forked.code Split.forked.last Relay.inputs)
#guard !accepts Split.relay

def weakPointer : Wires.Demand := fun i =>
  if i = 0 then some (.word (.input 2)) else Relay.inputs i

#guard decide (Wires.Checks truncated.code truncated.last weakPointer)
#guard !decide (Wires.Checks wrongBase.code wrongBase.last weakPointer)

-- Both addresses are readable. Truncation reads the other slice.
def distant (c : Split.Caller) :=
  let high := 2^32 + 24576
  let m : Mem := ⟨fun p => if high ≤ p.toNat ∧ p.toNat < high+32 then
    some (some (.ro,()),51) else (patch c).cells p⟩
  let s := (callAt m (seed+1) live 0).set 2 (uv high)
  Images.walk (s.place default (uv c.base)) 36

#guard result (distant Split.relay) 0x33333333
#guard result (distant truncated) 0x11111111
#guard result (run Split.relay 0 1 absent) miss &&
       (run Split.relay 0 live absent).status == .Exception "permission fault" &&
       result (Images.walk ((callAt absent 0 0 0).place default (uv Split.relay.base)) 36) miss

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
