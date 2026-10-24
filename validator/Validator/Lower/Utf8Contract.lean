import Validator.Lower.Utf8Image

/-!
[inferred] No memory separation premise is needed: this image has no stores.
The source may overlap the image, and scratch, flags, and SP are arbitrary.
-- @ref LLP 0002.003#113-s1-the-crux — aligned first return and explicit regions.
-/
namespace Validator.Lower.Utf8Lower
open Showcase.Utf8Program (Args)

def imageRegion (base : Addr) : Region := ⟨base, 976⟩
def codeRegion (base : Addr) : Region := ⟨base, 784⟩
def literalRegion (base : Addr) : Region := ⟨base + 784, 192⟩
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
