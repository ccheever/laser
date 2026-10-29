import SShape.Split.Values.Scan.Facts

-- @ref LLP 0002.003#34-producers — select matching actual scan paths using the live bounds and proved byte equality.
namespace SShape.Split.Values.Scan
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64 MacroPaths
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.point Arm64.exec

 theorem summaries (run : SShape.Run) (source target : FragmentV1Machine.State)
    (pair : MachinePair run 76 source target) (equal : LiveEq (ordinaryLive 76) source.machine target.machine)
    (bytes : decide ((source.machine.x 9).toNat ≤ (source.machine.x 13).toNat) = false →
      byte source.machine = byte target.machine) :
    ∃ mode, mode < 3 ∧ PCs run.a.imageBase (stopIndex mode) (sourcePlan mode) source.machine ∧
      PCs run.a.imageBase (Certificate.point (stopIndex mode)) (targetPlan mode) target.machine ∧
      (Lower.execList (instructions (sourcePlan mode)) source.machine).x 13 =
        (Lower.execList (instructions (targetPlan mode)) target.machine).x 13 := by
  have cursor := equal.register 13 input13
  have length := equal.register 9 input9
  have targetPC : target.machine.pc = run.a.imageBase+304 := by rw [pair.targetPC,point76]; rfl
  have sourcePC : source.machine.pc = run.a.imageBase+304 := pair.sourcePC
  cases guard : decide ((source.machine.x 9).toNat ≤ (source.machine.x 13).toNat) with
  | true =>
    have targetGuard : decide ((target.machine.x 9).toNat ≤ (target.machine.x 13).toNat) = true := by rw [←length,←cursor]; exact guard
    have left := sourceOutside source.machine run.a.imageBase sourcePC guard
    have right := targetOutside target.machine run.a.imageBase targetPC targetGuard
    refine ⟨0,by decide,left.1,?_,?_⟩
    · simpa only [stopIndex,targetPlan,point91] using right.1
    · exact left.2.trans (cursor.trans right.2.symm)
  | false =>
    have targetGuard : decide ((target.machine.x 9).toNat ≤ (target.machine.x 13).toNat) = false := by rw [←length,←cursor]; exact guard
    have sameByte := bytes guard
    cases newline : (byte source.machine == 10) with
    | true =>
      have targetByte : (byte target.machine == 10) = true := by rw [←sameByte]; exact newline
      have left := sourceStop source.machine run.a.imageBase sourcePC guard newline
      have right := targetStop target.machine run.a.imageBase targetPC targetGuard targetByte
      refine ⟨1,by decide,left.1,?_,left.2.trans (cursor.trans right.2.symm)⟩
      simpa only [stopIndex,targetPlan,point91] using right.1
    | false =>
      have targetByte : (byte target.machine == 10) = false := by rw [←sameByte]; exact newline
      have left := sourceMore source.machine run.a.imageBase sourcePC guard newline
      have right := targetMore target.machine run.a.imageBase targetPC targetGuard targetByte
      refine ⟨2,by decide,left.1,?_,?_⟩
      · simpa only [stopIndex,targetPlan,point76] using right.1
      · exact left.2.trans ((congrArg (fun value : Addr => value+1) cursor).trans right.2.symm)

end SShape.Split.Values.Scan
