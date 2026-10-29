import SShape.Split.Memory.MacroData
import SShape.Split.Memory.RegionFrame

-- @ref LLP 0002.003#34-producers — check pure-region code, live interfaces, frames, and the exact source-trace emission.
namespace SShape.Split.Memory.MacroData
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 0
set_option Elab.async false

def clobbers (m : Data) : List Nat := if m.dst == 0 then [0,17,32] else [5,7,17,32]
def inputReg (m : Data) : Fin 31 := ⟨m.src%31,Nat.mod_lt _ (by decide)⟩
def outputReg (m : Data) : Fin 31 := ⟨m.dst%31,Nat.mod_lt _ (by decide)⟩

def regionCheck (m : Data) : Bool :=
  decide (m.start < m.stop ∧ m.stop < 4419 ∧ m.src < 31 ∧ m.dst < 31 ∧
    m.targetStart = Certificate.point m.start ∧ Certificate.point m.stop = m.targetStart+m.target.length ∧
    m.src ∈ (Demand.row m.start).live ∧ (Demand.row m.start).defs = clobbers m ∧
    m.stop ∈ (Demand.row m.start).next ∧ 32 ∉ (Demand.row m.stop).live ∧
    30 ∉ clobbers m ∧ m.paths.size = 9) &&
  (Demand.row m.stop).live.all (fun q => decide (q = m.dst ∨ q ∉ clobbers m)) &&
  m.source.all (RegionFrame.check (clobbers m)) && m.target.all (RegionFrame.check (clobbers m)) &&
  m.target.all SPromote.PureSound.supported &&
  m.paths.all (fun path => decide (path.flatMap Certificate.emitted = m.target))

theorem region0 : regionCheck macro0 = true := by decide +kernel
theorem region1 : regionCheck macro1 = true := by decide +kernel
theorem region2 : regionCheck macro2 = true := by decide +kernel
theorem region3 : regionCheck macro3 = true := by decide +kernel

def caseIndex (x : Addr) : Nat :=
  if x.toNat < 48 then 0 else if x.toNat < 58 then 1 else if x.toNat < 65 then 2
  else if x.toNat < 91 then 3 else if x.toNat < 95 then 4 else if x.toNat < 96 then 5
  else if x.toNat < 97 then 6 else if x.toNat < 123 then 7 else 8

theorem interval_cover (x : Addr) : caseIndex x < 9 ∧ Interval (caseIndex x) x := by
  have max := x.isLt
  by_cases h0 : x.toNat < 48
  · simp [caseIndex,h0,Interval,lower,upper,samples,BitVec.ule_eq_decide]
    all_goals omega
  ·
    by_cases h1 : x.toNat < 58
    · simp [caseIndex,h0,h1,Interval,lower,upper,samples,BitVec.ule_eq_decide]
      all_goals omega
    ·
      by_cases h2 : x.toNat < 65
      · simp [caseIndex,h0,h1,h2,Interval,lower,upper,samples,BitVec.ule_eq_decide]
        all_goals omega
      ·
        by_cases h3 : x.toNat < 91
        · simp [caseIndex,h0,h1,h2,h3,Interval,lower,upper,samples,BitVec.ule_eq_decide]
          all_goals omega
        ·
          by_cases h4 : x.toNat < 95
          · simp [caseIndex,h0,h1,h2,h3,h4,Interval,lower,upper,samples,BitVec.ule_eq_decide]
            all_goals omega
          ·
            by_cases h5 : x.toNat < 96
            · simp [caseIndex,h0,h1,h2,h3,h4,h5,Interval,lower,upper,samples,BitVec.ule_eq_decide]
              all_goals omega
            ·
              by_cases h6 : x.toNat < 97
              · simp [caseIndex,h0,h1,h2,h3,h4,h5,h6,Interval,lower,upper,samples,BitVec.ule_eq_decide]
                all_goals omega
              ·
                by_cases h7 : x.toNat < 123
                · simp [caseIndex,h0,h1,h2,h3,h4,h5,h6,h7,Interval,lower,upper,samples,BitVec.ule_eq_decide]
                  all_goals omega
                · simp [caseIndex,h0,h1,h2,h3,h4,h5,h6,h7,Interval,lower,upper,samples,BitVec.ule_eq_decide]
                  all_goals omega

end SShape.Split.Memory.MacroData
