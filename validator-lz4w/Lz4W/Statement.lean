import Lz4W.Footprint
import Lz4Spec.Spec

/-! [inferred] Frozen headline for the exact hand-written LZ4 image.
This file declares a proposition, not a theorem that the words already satisfy.
Like Utf8Lower.encoded_refines_spec it quantifies arbitrary entry scratch,
records an exact run, return, ABI, legal PCs and access safety. Unlike UTF-8 it
has no source padding, allows overlapping history copies and stores, compares every
output byte, and frames memory outside capacity rather than all memory.
-- @ref LLP 0002.003.003#2-the-word-shaped-prototype — word theorem boundary.
-- @ref LLP 0002.003.003#3-the-specification-and-its-review — strict decode is the sole answer oracle.
-/
namespace Lz4W
open Validator

structure Args where
  src : Addr
  n : Nat
  dst : Addr
  cap : Nat

def ptr (base : Addr) (offset : Nat) : Addr := base + BitVec.ofNat 64 offset

def Contains (base : Addr) (size : Nat) (p : Addr) : Prop :=
  base.toNat ≤ p.toNat ∧ p.toNat < base.toNat + size

def Disjoint (a : Addr) (n : Nat) (b : Addr) (m : Nat) : Prop :=
  ∀ p, Contains a n p → ¬ Contains b m p

/-- [inferred] One-past pointers must be representable: the words store them
in x1/x3 and use unsigned comparisons. No byte beyond either end is granted. -/
def NoWrap (base : Addr) (size : Nat) : Prop := base.toNat + size < 2 ^ 64

def bytes (m : Mem) (base : Addr) (n : Nat) : ByteArray :=
  ⟨Array.ofFn fun i : Fin n => UInt8.ofNat (m (ptr base i.val)).toNat⟩

@[simp] theorem bytes_size (m : Mem) (base : Addr) (n : Nat) :
    (bytes m base n).size = n := by simp [bytes, ByteArray.size]

def Placed (base : Addr) (m : Mem) : Prop :=
  ∀ j : Fin Image.words.length, m.readLE (ptr base (4 * j.val)) 4 = Image.words[j]

/-- [inferred] Mem is total; AccessSafe states the exact buffer access claim.
No initialized destination, padding, slack, or size-limit premise is assumed.
Oversized calls must execute the image's resource-limit refusal. -/
structure Entry (a : Args)
    (base ret : Addr) (s : Arm64.State) : Prop where
  srcNoWrap : NoWrap a.src a.n
  dstNoWrap : NoWrap a.dst a.cap
  imageNoWrap : NoWrap base 1000
  dataDisjoint : Disjoint a.src a.n a.dst a.cap
  outputImageDisjoint : Disjoint a.dst a.cap base 1000
  placed : Placed base s.mem
  codeAligned : base.toNat % 4 = 0
  returnAligned : ret.toNat % 4 = 0
  returnOutside : ¬ Contains base 1000 ret
  pc : s.pc = base
  src : s.x 0 = a.src
  length : s.x 1 = BitVec.ofNat 64 a.n
  dst : s.x 2 = a.dst
  capacity : s.x 3 = BitVec.ofNat 64 a.cap
  returnAddress : s.x 30 = ret

/-- [inferred] Conservative instruction budget, including malformed input and
exact-capacity byte tails. A slice must pay for every step from this budget. -/
def stepBound (a : Args) : Nat := 1024 * (a.n + a.cap + 1)

/-- [observed] Even the longest oversized entry refusal (seven words) fits. -/
theorem entry_refusal_budget (a : Args) : 7 ≤ stepBound a := by
  unfold stepBound
  omega

/-- [observed] Removing the resource-limit premises does not truncate ABI sizes. -/
theorem entry_sizes_faithful {a : Args} {base ret : Addr} {s : Arm64.State}
    (h : Entry a base ret s) :
    (BitVec.ofNat 64 a.n).toNat = a.n ∧ (BitVec.ofNat 64 a.cap).toNat = a.cap := by
  have hn := h.srcNoWrap
  have hc := h.dstNoWrap
  unfold NoWrap at hn hc
  simp only [BitVec.toNat_ofNat]
  exact ⟨Nat.mod_eq_of_lt (by omega), Nat.mod_eq_of_lt (by omega)⟩

def ABIFrame (s t : Arm64.State) : Prop :=
  t.sp = s.sp ∧ (∀ r : Fin 31, 18 ≤ r.val → t.x r = s.x r) ∧
    (∀ r : Fin 32, 8 ≤ r.val → r.val < 16 → t.v r = s.v r)

def MemoryFrame (a : Args) (s t : Arm64.State) : Prop :=
  ∀ p, ¬ Contains a.dst a.cap p → t.mem p = s.mem p

def AccessSafe (a : Args) (i : Arm64.Instr) (s : Arm64.State) : Prop :=
  ∀ e ∈ accesses i s,
    if e.load then
      (∀ j, j < e.bytes → Contains a.src a.n (ptr e.addr j)) ∨
      (∀ j, j < e.bytes → Contains a.dst a.cap (ptr e.addr j))
    else ∀ j, j < e.bytes → Contains a.dst a.cap (ptr e.addr j)

/-- [inferred] The actual fetched instruction is in the image, has the static
register footprint, and all its data bytes are inside the exact buffers.
Fetches themselves are within the 1,000-byte image; there is no literal pool. -/
def SafeStep (a : Args) (base ret : Addr) (s : Arm64.State) : Prop :=
  s.pc ≠ ret ∧ ∃ j : Fin Image.words.length, s.pc = ptr base (4 * j.val) ∧
    ∃ i, Arm64.decode (s.mem.readLE s.pc 4) = some i ∧
      Image.instructions[j.val]? = some i ∧ NoForbidden i ∧ AccessSafe a i s

def SafeRun (a : Args) (base ret : Addr) (s : Arm64.State) (k : Nat) : Prop :=
  ∀ j, j < k → ∀ t, Arm64.run j s = some t → SafeStep a base ret t

/-- [inferred] The last executed instruction is RET x30, not merely an
accidental branch to the chosen return address. -/
def Returns (ret : Addr) (s t : Arm64.State) (k : Nat) : Prop :=
  0 < k ∧ t.pc = ret ∧ ∃ v, Arm64.run (k - 1) s = some v ∧
    Arm64.decode (v.mem.readLE v.pc 4) = some (.branchReg 30 true) ∧
    v.x 30 = ret ∧ Arm64.exec (.branchReg 30 true) v = t

def resultWord : Option ByteArray → BitVec 32
  | none => 0xffffffff
  | some out => BitVec.ofNat 32 out.size

/-- [inferred] w0 is exact, and writes to w0 zero-extend x0. Successful bytes
and length are specified; unused capacity and partial output on refusal are not. -/
def Observation (a : Args) (s t : Arm64.State) (answer : Option ByteArray) : Prop :=
  t.x 0 = (resultWord answer).setWidth 64 ∧
    ((t.x 0).setWidth 32 = 0xffffffff ↔ answer = none) ∧
    (∀ out, answer = some out → out.size ≤ a.cap ∧ bytes t.mem a.dst out.size = out) ∧
    MemoryFrame a s t ∧ ABIFrame s t

/-- [inferred] Frozen, unconditional target. All open implementation work must
be supplied to the conditional assembly as explicit hypotheses. -/
def Headline : Prop :=
  ∀ (a : Args) (base ret : Addr) (s : Arm64.State),
    Entry a base ret s →
    ∃ k t, k ≤ stepBound a ∧ Arm64.run k s = some t ∧ Returns ret s t k ∧
      Observation a s t (Lz4Spec.decode (bytes s.mem a.src a.n) a.cap) ∧
      SafeRun a base ret s k

end Lz4W
