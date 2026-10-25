import Validator.Lower.Utf8Image

/-!
[inferred] No memory separation premise is needed: this image has no stores.
The source may overlap the image, and scratch, flags, and SP are arbitrary.
-- @ref LLP 0002.003#113-s1-the-crux — aligned first return and explicit regions.
-/
namespace Validator.Lower.Utf8Lower
open Showcase.Utf8Program (Args)

def imageRegion (base : Addr) : Region := ⟨base, 4 * words.length⟩
def codeRegion (base : Addr) : Region := ⟨base, 4 * instructions.length⟩

/-- [observed] List-derived bounds retain the frozen 976-byte image and 784-byte code. -/
theorem region_sizes (base : Addr) :
    (imageRegion base).bytes = 976 ∧ (codeRegion base).bytes = 784 := by
  simp [imageRegion, codeRegion, sizes.1, sizes.2]
def sourceRegion (a : Args) : Region := ⟨a.src, a.n + 64⟩

def Placed (m : Mem) (base : Addr) : Prop :=
  ∀ j (hj : j < words.length), m.readLE (base + BitVec.ofNat 64 (4*j)) 4 = words[j]

structure Entry (readable : Addr → Prop) (a : Args) (base ret : Addr)
    (s : Arm64.State) : Prop where
  data : Showcase.Utf8Program.Contract readable a
  placed : Placed s.mem base
  codeAligned : base.toNat % 4 = 0
  codeNoWrap : (imageRegion base).NoWrap
  pc : s.pc = base
  returnAligned : ret.toNat % 4 = 0
  returnAddress : s.x 30 = ret
  returnOutside : ¬(imageRegion base).Contains ret
  src : s.x 0 = a.src
  length : s.x 1 = BitVec.ofNat 64 a.n

/-- [inferred] The caller's readable window covers every byte in the source region. -/
theorem source_contains_readable (readable : Addr → Prop) (a : Args)
    (h : Showcase.Utf8Program.Contract readable a) (addr : Addr)
    (ha : (sourceRegion a).Contains addr) : readable addr := by
  have hb : a.src.toNat ≤ addr.toNat ∧ addr.toNat < a.src.toNat + (a.n + 64) := ha
  have hj : addr.toNat - a.src.toNat < a.n + 64 := by omega
  have he : a.src + BitVec.ofNat 64 (addr.toNat - a.src.toNat) = addr := by
    apply BitVec.eq_of_toNat_eq
    rw [Lower.add_toNat a.src _ (by have := addr.isLt; omega)]
    omega
  exact he ▸ h.sourceReadable _ hj

theorem placed_decode (m : Mem) (base : Addr) (hp : Placed m base)
    (j : Nat) (hj : j < instructions.length) :
    Arm64.decode (m.readLE (base + BitVec.ofNat 64 (4*j)) 4) = some instructions[j] := by
  have hs := sizes
  rw [hp j (by omega)]
  have h := congrArg (fun xs => xs[j]?) decodes
  simpa [List.getElem?_map, List.getElem?_take, show j < 196 by omega,
    List.getElem?_eq_getElem (show j < words.length by omega),
    List.getElem?_eq_getElem hj] using h

#print axioms placed_decode
end Validator.Lower.Utf8Lower
