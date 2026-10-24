import Validator.Lower.IdentImage
import Validator.Lower.Simulation
import Validator.Showcase.IdentStep

/-!
[inferred] Private fragment ABI, not a claim that this image is a C-ABI function.
The native harness supplies the adapter. The stack is unused: no image instruction
reads SP or addresses memory through it. Stack storage is reserved/disjoint below.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — explicit entry assumptions.
-/
namespace Validator.Lower

structure Region where
  base : Addr
  bytes : Nat

def Region.NoWrap (r : Region) : Prop := r.base.toNat + r.bytes < 2^64
def Region.Disjoint (r s : Region) : Prop :=
  r.base.toNat + r.bytes ≤ s.base.toNat ∨ s.base.toNat + s.bytes ≤ r.base.toNat

def imageRegion (code : Addr) : Region := ⟨code, 4 * IdentImage.words.length⟩
def sourceRegion (args : Showcase.Spec.Args) : Region := ⟨args.src, args.n + 64⟩
def outputRegion (args : Showcase.Spec.Args) : Region := ⟨args.out, 16⟩

/-- [inferred] Placement refers to bytes in the same total memory used for data. -/
def Placed (m : Mem) (code : Addr) : Prop := ∀ j (h : j < IdentImage.words.length),
  m.readLE (code + BitVec.ofNat 64 (4*j)) 4 = IdentImage.words[j]

structure Entry (args : Showcase.Spec.Args) (code ret : Addr) (stack : Region)
    (s : Arm64.State) : Prop where
  data : Showcase.Spec.Contract s.mem args
  placed : Placed s.mem code
  codeAligned : code.toNat % 4 = 0
  codeNoWrap : (imageRegion code).NoWrap
  codeSource : (imageRegion code).Disjoint (sourceRegion args)
  codeOutput : (imageRegion code).Disjoint (outputRegion args)
  stackNoWrap : stack.NoWrap
  stackCode : stack.Disjoint (imageRegion code)
  stackSource : stack.Disjoint (sourceRegion args)
  stackOutput : stack.Disjoint (outputRegion args)
  stackPointer : s.sp = stack.base + BitVec.ofNat 64 stack.bytes
  pc : s.pc = code
  returnAddress : s.x 30 = ret
  returnOutside : ret.toNat < code.toNat ∨ code.toNat + 4*IdentImage.words.length ≤ ret.toNat
  src : s.x 0 = args.src
  cursor : s.x 1 = BitVec.ofNat 64 args.p
  out : s.x 2 = args.out
  line : s.x 3 = args.line.setWidth 64
  lineStart : s.x 4 = BitVec.ofNat 64 args.lineStart

/-- [inferred] Result observation is the same projection as the fragment. -/
def observe (s : Arm64.State) : Showcase.Spec.Result := Showcase.IdentStep.observe (view s)

end Validator.Lower
