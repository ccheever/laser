import Layout.Bounds
import Layout.Progress
import Layout.UseObstructions
import Layout.StaticUseGuards

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] kernel-check the narrower bounds discipline and retain the remaining alias counterexample.
namespace Layout.BoundsTests
open Validator Arm64 AddressUse
open AddressUse.Obstructions

set_option maxRecDepth 100000
set_option maxHeartbeats 0

def aliasBounds : Bounds.Certificate := {
  templates := #[⟨.entry,.copy⟩], rows := #[0,0,0,0,0,0,0,0] }
def aliasProgress : Progress.Certificate := {
  next := #[1,0,0,0], rank := #[4,3,2,1] }

theorem alias_bounds_checked : Bounds.check aliasOld aliasCert aliasBounds = true := by decide +kernel
theorem alias_demands_checked : Bounds.checkDemands aliasOld aliasCert aliasUses aliasBounds = true := by decide +kernel
theorem alias_progress_checked : Progress.check aliasOld aliasCert aliasProgress = true := by decide +kernel

theorem alias_all_finite_checks :
    Layout.check aliasOld aliasNew aliasCert &&
      checkUsesFast aliasOld aliasNew aliasCert aliasUses &&
      Bounds.check aliasOld aliasCert aliasBounds &&
      Bounds.checkDemands aliasOld aliasCert aliasUses aliasBounds &&
      Progress.check aliasOld aliasCert aliasProgress = true := by decide +kernel

theorem alias_public_load_rejected :
    checkStaticGuard {bytes := 16, slots := [0,8]}
      (.memory true .x 0 1 (.offset 0)) .load = false := by decide +kernel

/-- The range annotations claim an ADR product state without its establishing
guard/prefix. Checking every incoming edge rejects this invented invariant. -/
def unguardedBounds : Bounds.Certificate := {
  templates := #[⟨.entry,.copy⟩,⟨.product,.copy⟩,⟨.pointer,.copy⟩,⟨.address,.copy⟩]
  rows := #[0,1,2,3,0] }

theorem reject_unguarded_range : Bounds.check rangeOld rangeCert unguardedBounds = false := by decide +kernel
theorem demand_needs_address :
    Bounds.checkDemands rangeOld rangeCert rangeUses
      {templates := #[⟨.entry,.copy⟩], rows := #[0,0,0,0,0]} = false := by decide +kernel
theorem reject_wrong_bound :
    Bounds.checkTransfer .copy .constant (.moveWide .x64 .movz 1 308 0) true .copy 0 0 = false := by decide +kernel
theorem reject_degenerate_branch :
    Bounds.checkTransfer .condition .bounded (.compareBranch .x64 false 0 4) true .copy 0 0 = false := by decide +kernel
theorem reject_wrong_pointer_add :
    Bounds.checkTransfer .pointer .address (.addSub .x64 false false 0 0 (.shifted 0 .lsl 0)) true .copy 0 0 = false := by decide +kernel

end Layout.BoundsTests
