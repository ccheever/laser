import SShape.Split.Values.SourceCases.G0
import SShape.Split.Values.SourceCases.G1
import SShape.Split.Values.SourceCases.G2
import SShape.Split.Values.SourceCases.G3
import SShape.Split.Values.MacroInfo

-- @ref LLP 0002.003#34-producers — assemble the checked source CFG paths without expanding actual traces inside the kernel.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Arm64.exec

theorem source_summary (number band : Nat) (numberBound : number < 4) (bandBound : band < 9)
    (state : Arm64.State) (base : Addr)
    (pc : state.pc = base+BitVec.ofNat 64 (4*macroStart number))
    (guard : Guard (state.x (macroSrc number)) band) :
    PCs base (macroStop number) (plan number band) state ∧
      (Lower.execList (instructions (plan number band)) state).x (macroDst number) = classValue number band := by
  match number with
  | 0 =>
    match band with
    | 0 =>
      rw [←p00_eq]
      exact source_00 state base pc guard
    | 1 =>
      rw [←p01_eq]
      exact source_01 state base pc guard
    | 2 =>
      rw [←p02_eq]
      exact source_02 state base pc guard
    | 3 =>
      rw [←p03_eq]
      exact source_03 state base pc guard
    | 4 =>
      rw [←p04_eq]
      exact source_04 state base pc guard
    | 5 =>
      rw [←p05_eq]
      exact source_05 state base pc guard
    | 6 =>
      rw [←p06_eq]
      exact source_06 state base pc guard
    | 7 =>
      rw [←p07_eq]
      exact source_07 state base pc guard
    | 8 =>
      rw [←p08_eq]
      exact source_08 state base pc guard
    | b+9 => omega
  | 1 =>
    match band with
    | 0 =>
      rw [←p10_eq]
      exact source_10 state base pc guard
    | 1 =>
      rw [←p11_eq]
      exact source_11 state base pc guard
    | 2 =>
      rw [←p12_eq]
      exact source_12 state base pc guard
    | 3 =>
      rw [←p13_eq]
      exact source_13 state base pc guard
    | 4 =>
      rw [←p14_eq]
      exact source_14 state base pc guard
    | 5 =>
      rw [←p15_eq]
      exact source_15 state base pc guard
    | 6 =>
      rw [←p16_eq]
      exact source_16 state base pc guard
    | 7 =>
      rw [←p17_eq]
      exact source_17 state base pc guard
    | 8 =>
      rw [←p18_eq]
      exact source_18 state base pc guard
    | b+9 => omega
  | 2 =>
    match band with
    | 0 =>
      rw [←p20_eq]
      exact source_20 state base pc guard
    | 1 =>
      rw [←p21_eq]
      exact source_21 state base pc guard
    | 2 =>
      rw [←p22_eq]
      exact source_22 state base pc guard
    | 3 =>
      rw [←p23_eq]
      exact source_23 state base pc guard
    | 4 =>
      rw [←p24_eq]
      exact source_24 state base pc guard
    | 5 =>
      rw [←p25_eq]
      exact source_25 state base pc guard
    | 6 =>
      rw [←p26_eq]
      exact source_26 state base pc guard
    | 7 =>
      rw [←p27_eq]
      exact source_27 state base pc guard
    | 8 =>
      rw [←p28_eq]
      exact source_28 state base pc guard
    | b+9 => omega
  | 3 =>
    match band with
    | 0 =>
      rw [←p30_eq]
      exact source_30 state base pc guard
    | 1 =>
      rw [←p31_eq]
      exact source_31 state base pc guard
    | 2 =>
      rw [←p32_eq]
      exact source_32 state base pc guard
    | 3 =>
      rw [←p33_eq]
      exact source_33 state base pc guard
    | 4 =>
      rw [←p34_eq]
      exact source_34 state base pc guard
    | 5 =>
      rw [←p35_eq]
      exact source_35 state base pc guard
    | 6 =>
      rw [←p36_eq]
      exact source_36 state base pc guard
    | 7 =>
      rw [←p37_eq]
      exact source_37 state base pc guard
    | 8 =>
      rw [←p38_eq]
      exact source_38 state base pc guard
    | b+9 => omega
  | n+4 => omega

#print axioms source_summary
end SShape.Split.Values
