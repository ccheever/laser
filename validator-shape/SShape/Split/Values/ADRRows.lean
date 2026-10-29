import SShape.Split.Values.ScalarRows
import SShape.Split.Values.Relatives

-- @ref LLP 0002.003#34-producers — retain the common absolute pool address when relocating ADR instructions.
namespace SShape.Split.Values
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Certificate.source Certificate.point Certificate.proposal demands

theorem adr_value (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419) (rd : Reg) (offset : Addr)
    (actual : Certificate.source index = .adr false rd offset) :
    source.machine.pc+offset = target.machine.pc+Certificate.displacement index offset := by
  have pool := adr_pool index bound rd offset actual
  rw [pair.sourcePC,pair.targetPC,Sound.relative]
  unfold Certificate.bytePoint
  rw [if_neg (by omega),BitVec.ofNat_toNat,BitVec.setWidth_eq]
  bv_omega

theorem adr_row (run : SShape.Run) (index : Nat) (source target : FragmentV1Machine.State)
    (pair : MachinePair run index source target) (bound : index < 4419)
    (equal : LiveEq (ordinaryLive index) source.machine target.machine)
    (after : List Nat) (carried : Carry index after) (rd : Reg) (offset : Addr)
    (actual : Certificate.source index = .adr false rd offset) :
    DataAfter run (Word.exec (.adr false rd offset) source)
      (Word.exec (.adr false rd (Certificate.displacement index offset)) target) ∧
    LiveEq after (Word.exec (.adr false rd offset) source).machine
      (Word.exec (.adr false rd (Certificate.displacement index offset)) target).machine := by
  have form := (site_facts index bound).form
  rw [actual] at form
  have parts : rd.toNat < 31 ∧ rd.toNat ≠ 6 ∧ rd.toNat ≠ 30 := of_decide_eq_true form
  have definitions := fixed_defs index bound
  rw [actual] at definitions
  have defs : (demand index).defs = SPromote.Static.register rd := of_decide_eq_true definitions
  have value := adr_value run index source target pair bound rd offset actual
  refine ⟨?_,?_⟩
  · apply frame_fields run index source target _ _ pair (no_store_frame _ source rfl) (no_store_frame _ target rfl)
    change Links.Tagged run.a.imageBase (run.target.machine.x 30)
      ((source.machine.writeX rd (source.machine.pc+offset)).x 30)
      ((target.machine.writeX rd (target.machine.pc+Certificate.displacement index offset)).x 30)
    rw [SPromote.SummarySound.register_write_frame source.machine rd _ false 30 (by omega),
      SPromote.SummarySound.register_write_frame target.machine rd _ false 30 (by omega)]
    exact pair.link
  · change LiveEq after {source.machine.writeX rd (source.machine.pc+offset) with pc := source.machine.pc+4}
      {target.machine.writeX rd (target.machine.pc+Certificate.displacement index offset) with pc := target.machine.pc+4}
    apply live_write _ _ source.machine target.machine rd _ _ false false equal
    · intro q member different
      apply carried q member
      rw [defs]
      simp [SPromote.Static.register,parts.1,different]
    · exact fun _ _ => value

end SShape.Split.Values
