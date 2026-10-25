import Validator.Lower.FragmentV1.RecipeSyntax
import Validator.Lower.FragmentV1.ControlContext

/-!
[observed] Original BindingRel accepts a noncanonical private bool byte, while
B2's readHome loads it without boolean normalization. Reachable canonical
homes solve this, but that invariant is absent from arbitrary StateRel.
-- @ref LLP 0002.003#32-the-fragment-a-designed-systems-sub-dialect — scalar home bits must match their runtime representation.
-/
namespace Validator.Lower.FragmentV1.HomeObstructions
open Showcase.FragmentV1 FragmentV1Machine Recipe
set_option backward.isDefEq.respectTransparency false

def home : Home := ⟨"b",.bool,0,false,none⟩
def layout : FunctionFrame := ⟨"f",80,16,[home],[],[],[],8⟩
def frame : Frame := ⟨"f",[⟨⟨"b",.bool,"b"⟩,0,0⟩],[],[]⟩

def raw (a : EntryInput) : Arm64.State := {
  x := fun r => if r = 6 then a.frames else 0, mem := fun _ => 2 }

def machine (a : EntryInput) : FragmentV1Machine.State :=
  ⟨raw a, fun _ => true, ⟨raw a,a,[]⟩⟩

def ir : Config := ⟨⟨fun _ => some (.bool true),1,fun _ => 2,fun _ => true,[]⟩,frame,[],[]⟩

theorem original_binding (image : Image) (a : EntryInput) :
    BindingRel image a ir (machine a) frame layout true := by
  intro binding hb
  have he : binding = ⟨⟨"b",.bool,"b"⟩,0,0⟩ := List.mem_singleton.mp hb
  subst binding
  refine ⟨home, by simp [layout], rfl, rfl, ?_, ?_⟩
  · simp [home]
  · intro value hv
    have he : value = .bool true := (Option.some.inj hv).symm
    subst value
    refine ⟨rfl, ?_⟩
    change SlotInitialized (machine a) (homeAddress a layout home) ∧
      Ty.read .bool (raw a).mem (homeAddress a layout home) = .bool true
    constructor
    · intro j hj
      change true = true
      rfl
    · rfl

def read : List Arm64.Instr := compactMemoryAt true .b 0 6 80

theorem read_is_B_recipe : ActionCode (Certificate.readHome layout home 0) read := by
  change ActionCode (Certificate.memoryAt true .b 0 6 80) read
  exact action_memoryAt true .b 0 6 80

theorem read_noncanonical (a : EntryInput) :
    (Lower.execList read (raw a)).x 0 = 2 := by
  rw [read, compactMemoryAt_load _ _ _ _ _ (by decide) (by decide)]
  have hh : (raw a).mem.readLE ((raw a).x 6+80) 1 = (2#8) := by
    change (0#0 ++ (2#8)) = (2#8)
    exact BitVec.append_of_zero_width _ _ rfl
  rw [show Arm64.Size.b.bytes = 1 by rfl]
  exact (congrArg (BitVec.setWidth 64) hh).trans (by decide)

def boolNotCode : List Arm64.Instr :=
  read ++ compactConstant 1 1 ++ [logical .eor 0 0 1]

theorem actual_boolNot (a : EntryInput) : (Lower.execList boolNotCode (raw a)).x 0 = 3 := by
  simp [boolNotCode, Recipe.logical_correct, show Arm64.Logic.eor ≠ .ands by decide,
    compactConstant_value, compactConstant_other, read_noncanonical]

theorem source_boolNot : Showcase.FragmentV1.eval frame ir.state (.boolNot (.local "b")) =
    .ok (.bool false) := by rfl

#print axioms original_binding
#print axioms actual_boolNot
#print axioms source_boolNot
end Validator.Lower.FragmentV1.HomeObstructions
