import SShape.Split.Memory.Macro0Cases
import SShape.Split.Memory.Macro1Cases
import SShape.Split.Memory.Macro2Cases
import SShape.Split.Memory.Macro3Cases
import SShape.Split.Memory.MacroSound

-- @ref LLP 0002.003#34-producers — close all four actual pure-region interfaces for arbitrary 64-bit operands.
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option Elab.async false
set_option backward.isDefEq.respectTransparency false

structure Verified (m : Data) : Prop where
  pinned : pin m = true
  checked : regionCheck m = true
  control : ∀ k, k < 9 → ∀ source : FragmentV1Machine.State, ∀ base : Addr,
    source.machine.pc = base+BitVec.ofNat 64 (4*m.start) →
    Interval k (source.machine.x (inputReg m)) →
    At m base (indices m k) source ∧
      (Word.execute (trace m k) source).machine.pc = base+BitVec.ofNat 64 (4*m.stop)
  payload : ∀ k, k < 9 → ∀ source target : FragmentV1Machine.State,
    Interval k (source.machine.x (inputReg m)) →
    source.machine.x (inputReg m) = target.machine.x (inputReg m) →
    (Word.execute (trace m k) source).machine.x (outputReg m) =
      (Word.execute m.target target).machine.x (outputReg m)

theorem verified0 : Verified macro0 := by
  refine ⟨pin0,region0,?_,?_⟩
  · intro k bound source base pc range
    match k with
    | 0 => exact control00 source base pc range
    | 1 => exact control01 source base pc range
    | 2 => exact control02 source base pc range
    | 3 => exact control03 source base pc range
    | 4 => exact control04 source base pc range
    | 5 => exact control05 source base pc range
    | 6 => exact control06 source base pc range
    | 7 => exact control07 source base pc range
    | 8 => exact control08 source base pc range
    | rest+9 => omega
  · intro k bound source target range input
    match k with
    | 0 => exact payload00 source target range input
    | 1 => exact payload01 source target range input
    | 2 => exact payload02 source target range input
    | 3 => exact payload03 source target range input
    | 4 => exact payload04 source target range input
    | 5 => exact payload05 source target range input
    | 6 => exact payload06 source target range input
    | 7 => exact payload07 source target range input
    | 8 => exact payload08 source target range input
    | rest+9 => omega

theorem verified1 : Verified macro1 := by
  refine ⟨pin1,region1,?_,?_⟩
  · intro k bound source base pc range
    match k with
    | 0 => exact control10 source base pc range
    | 1 => exact control11 source base pc range
    | 2 => exact control12 source base pc range
    | 3 => exact control13 source base pc range
    | 4 => exact control14 source base pc range
    | 5 => exact control15 source base pc range
    | 6 => exact control16 source base pc range
    | 7 => exact control17 source base pc range
    | 8 => exact control18 source base pc range
    | rest+9 => omega
  · intro k bound source target range input
    match k with
    | 0 => exact payload10 source target range input
    | 1 => exact payload11 source target range input
    | 2 => exact payload12 source target range input
    | 3 => exact payload13 source target range input
    | 4 => exact payload14 source target range input
    | 5 => exact payload15 source target range input
    | 6 => exact payload16 source target range input
    | 7 => exact payload17 source target range input
    | 8 => exact payload18 source target range input
    | rest+9 => omega

theorem verified2 : Verified macro2 := by
  refine ⟨pin2,region2,?_,?_⟩
  · intro k bound source base pc range
    match k with
    | 0 => exact control20 source base pc range
    | 1 => exact control21 source base pc range
    | 2 => exact control22 source base pc range
    | 3 => exact control23 source base pc range
    | 4 => exact control24 source base pc range
    | 5 => exact control25 source base pc range
    | 6 => exact control26 source base pc range
    | 7 => exact control27 source base pc range
    | 8 => exact control28 source base pc range
    | rest+9 => omega
  · intro k bound source target range input
    match k with
    | 0 => exact payload20 source target range input
    | 1 => exact payload21 source target range input
    | 2 => exact payload22 source target range input
    | 3 => exact payload23 source target range input
    | 4 => exact payload24 source target range input
    | 5 => exact payload25 source target range input
    | 6 => exact payload26 source target range input
    | 7 => exact payload27 source target range input
    | 8 => exact payload28 source target range input
    | rest+9 => omega

theorem verified3 : Verified macro3 := by
  refine ⟨pin3,region3,?_,?_⟩
  · intro k bound source base pc range
    match k with
    | 0 => exact control30 source base pc range
    | 1 => exact control31 source base pc range
    | 2 => exact control32 source base pc range
    | 3 => exact control33 source base pc range
    | 4 => exact control34 source base pc range
    | 5 => exact control35 source base pc range
    | 6 => exact control36 source base pc range
    | 7 => exact control37 source base pc range
    | 8 => exact control38 source base pc range
    | rest+9 => omega
  · intro k bound source target range input
    match k with
    | 0 => exact payload30 source target range input
    | 1 => exact payload31 source target range input
    | 2 => exact payload32 source target range input
    | 3 => exact payload33 source target range input
    | 4 => exact payload34 source target range input
    | 5 => exact payload35 source target range input
    | 6 => exact payload36 source target range input
    | 7 => exact payload37 source target range input
    | 8 => exact payload38 source target range input
    | rest+9 => omega

end SShape.Split.Memory.MacroData
