import SClean.Split.Safety.CleanupControlState
import SClean.Split.Safety.ControlOperands
import SClean.Split.Safety.ControlRawEffects

/-!
[inferred] Actual control operands are included in each checked live set.
This derives real comparison/test predicate equality from interpreted terms.
-- @ref LLP 0002.003#34-producers — consume control demand before selecting a relocated successor.
-/
namespace SClean.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Position.source Demand.proposal

theorem comparison_input (row : Demand.Row) (width : Arm64.Width) (nonzero : Bool) (register : Fin 31) (offset : Addr)
    (nonlink : register.val ≠ 30)
    (checked : DemandSound.CheckedEffects row (.compareBranch width nonzero (Recipe.reg register) offset)) :
    register.val ∈ row.live := by
  have raw := comparison_raw_effects row width nonzero register offset nonlink
  have computed := checked.effect
  rw [raw] at computed
  have uses := congrArg SPromote.Static.Effects.uses (Option.some.inj computed)
  change [register.val] = row.uses at uses
  exact checked.uses register.val (by rw [←uses]; exact List.mem_cons_self)

theorem test_input (row : Demand.Row) (nonzero : Bool) (register : Fin 31) (bit : Nat) (offset : Addr)
    (nonlink : register.val ≠ 30)
    (checked : DemandSound.CheckedEffects row (.testBranch nonzero (Recipe.reg register) bit offset)) :
    register.val ∈ row.live := by
  have raw := test_raw_effects row nonzero register bit offset nonlink
  have computed := checked.effect
  rw [raw] at computed
  have uses := congrArg SPromote.Static.Effects.uses (Option.some.inj computed)
  change [register.val] = row.uses at uses
  exact checked.uses register.val (by rw [←uses]; exact List.mem_cons_self)

theorem condition_input (row : Demand.Row) (condition : BitVec 4) (offset : Addr)
    (checked : DemandSound.CheckedEffects row (.branchCond condition offset)) : 32 ∈ row.live := by
  have computed := checked.effect
  change some (SPromote.Static.Effects.mk [32] []) = some (SPromote.Static.Effects.mk row.uses row.definitions) at computed
  have uses := congrArg SPromote.Static.Effects.uses (Option.some.inj computed)
  change [32] = row.uses at uses
  exact checked.uses 32 (by rw [←uses]; exact List.mem_cons_self)

theorem adr_carry (row : Demand.Row) (offset : Addr)
    (checked : DemandSound.CheckedEffects row (.adr false 1 offset)) :
    ∀ q ∈ row.out, q ≠ 1 → q ∈ row.live := by
  have mapped := congrArg (Option.map SPromote.Static.Effects.definitions) checked.effect
  change some [1] = some row.definitions at mapped
  have definitions := Option.some.inj mapped
  intro q member different
  exact (checked.carry q member).resolve_left (by rw [←definitions]; simpa only [List.mem_singleton] using different)

theorem relative_destination (base : Addr) (source : Arm64.State) (index next : Nat) (offset : Addr)
    (nextBound : next < 8985) (pc : source.pc = base+BitVec.ofNat 64 (4*index))
    (nextPC : source.pc+offset = base+BitVec.ofNat 64 (4*next)) :
    (BitVec.ofNat 64 (4*index)+offset).toNat = 4*next := by
  have bits : BitVec.ofNat 64 (4*index)+offset = BitVec.ofNat 64 (4*next) := by
    rw [pc] at nextPC
    bv_omega
  rw [bits,BitVec.toNat_ofNat,Nat.mod_eq_of_lt (by omega)]

end SClean.Split.Safety
