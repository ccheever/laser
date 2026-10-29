import SShape.Split.Values.SiteFacts

-- @ref LLP 0002.003#34-producers — pin the finite scalar/memory/control instruction classes of the proved source image.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def valueClass (instruction : Instr) : Bool := SPromote.PureSound.supported instruction ||
  SClean.RegisterControl.supported instruction || match instruction with
  | .memory .. | .branch true _ | .adr false _ _ => true
  | _ => false

def classChunk (chunk : Nat) : Bool := (List.range (min 512 (4419-512*chunk))).all
  (fun j => valueClass (Certificate.source (512*chunk+j)))
theorem class_0 : classChunk 0 = true := by decide +kernel
theorem class_1 : classChunk 1 = true := by decide +kernel
theorem class_2 : classChunk 2 = true := by decide +kernel
theorem class_3 : classChunk 3 = true := by decide +kernel
theorem class_4 : classChunk 4 = true := by decide +kernel
theorem class_5 : classChunk 5 = true := by decide +kernel
theorem class_6 : classChunk 6 = true := by decide +kernel
theorem class_7 : classChunk 7 = true := by decide +kernel
theorem class_8 : classChunk 8 = true := by decide +kernel
attribute [local irreducible] Certificate.source
 theorem class_checked (index : Nat) (bound : index < 4419) : valueClass (Certificate.source index) = true := by
  have chunk (c : Nat) (small : c < 9) : classChunk c = true := by
    match c with
    | 0 => exact class_0 | 1 => exact class_1 | 2 => exact class_2
    | 3 => exact class_3 | 4 => exact class_4 | 5 => exact class_5
    | 6 => exact class_6 | 7 => exact class_7 | 8 => exact class_8
    | c+9 => omega
  have item := List.all_eq_true.mp (chunk (index/512) (by omega)) (index%512)
    (List.mem_range.mpr (show index%512 < min 512 (4419-512*(index/512)) by omega))
  have restore : 512*(index/512)+index%512 = index := by omega
  simpa only [restore] using item
end SShape.Split.Values
