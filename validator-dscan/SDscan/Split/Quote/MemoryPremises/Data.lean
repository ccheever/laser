import SDscan.Split.Quote.Trim.Result

/-! [inferred] After numeric source reasoning, only public memory provenance
remains: read bytes are common, and public stores avoid protected private homes.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — expose the remaining source-only memory obligations explicitly.
-/
namespace SDscan.Split.Quote.MemoryPremises
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option autoImplicit false
set_option Elab.async false

def extraHomes : List Nat := [0x4a00]++Trim.numericHomes
def protectedHomes : List Nat := (FramePointer.protectedSlots++[0x4aa0])++extraHomes

def callbackCheck (i : Nat) : Bool := match Dead.code i,FramePointer.frame16 i with
  | .memory _ _ _ base (.offset off),some start => if base == 16 then decide ((start+off).toNat ∉ extraHomes) else true
  | _,_ => true

theorem callbacks_checked : (List.range 4359).all callbackCheck = true := by decide +kernel
theorem extra_bounds : ∀ offset ∈ extraHomes, offset%8 = 0 ∧ offset+8 ≤ 25904 := by decide +kernel

def Stores (run : Run 2) : Prop := ∀ state i,
  SourceReachable run state → i < 4359 → state.machine.pc = run.a.imageBase+BitVec.ofNat 64 (4*i) →
  frameStore (Dead.code i) = false → FramePointer.callback i = false →
  ∀ address bytes, (address,bytes) ∈ Arm64.Conformance.stores (Dead.code i) state.machine →
    SPromote.Scope.Outside run.a.frames protectedHomes address bytes

abbrev Reads := FramePointer.PublicReadInvariant

end SDscan.Split.Quote.MemoryPremises
