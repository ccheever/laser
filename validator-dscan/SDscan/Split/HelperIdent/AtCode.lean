import SDscan.Split.HelperIdent.Body
import SDscan.Split.HelperIdent.TypeEntry

/-! [observed] Exact unchanged byte-at helper, quoted independently of its
interpretation. [inferred] Its private homes may differ between invocations.
-- @ref LLP 0002.003#34-producers — pin the actual byte-at callee used by scalar lookahead.
-/
namespace SDscan.Split.HelperIdent
open Validator Arm64 Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

local instance : Inhabited Instr := ⟨.branch false 0⟩

def atCode : Array Instr := helper_code% 0 1267 15

def atHead : List Instr := atCode.toList.take 6
def atRead : List Instr := (atCode.toList.drop 6).take 3
def atZero : List Instr := [(atCode.toList)[9]!]
def atTail : List Instr := atCode.toList.drop 10

def atPath (inside : Bool) : List Instr := atHead ++ (if inside then atRead else atZero) ++ atTail

theorem at_source_pin : ∀ j : Fin 15,
    SShape.Certificate.target (1267+j.val) = atCode[j.val]! := by decide +kernel

theorem at_target_pin : ∀ j : Fin 15,
    localImage.intentions[1267+j.val]? = some atCode[j.val]! := by decide +kernel

def atIndex (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+2224) 8
def atCapacity (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+2280) 8
def atSource (s : Arm64.State) : Addr := s.mem.readLE (s.x 6+2272) 8
def atResult (s : Arm64.State) : Addr :=
  if (atIndex s).toNat < (atCapacity s).toNat then
    (s.mem.readLE (atSource s+atIndex s) 1).setWidth 64 else 0

end SDscan.Split.HelperIdent
