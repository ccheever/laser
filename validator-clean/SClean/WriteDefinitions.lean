import SClean.PureDemand

/-!
[inferred] The scalar compiler's written locations agree with the declared
instruction definitions; SP is stated separately because Static summaries
reserve it rather than numbering it as an ordinary register.
-- @ref LLP 0002.003#34-producers — connect semantic carry conditions to the checked demand certificate.
-/
namespace SClean.WriteDefinitions
open Validator Showcase.FragmentV1 Lower.FragmentV1 Arm64 Interpretation Expressions ActionDemand
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false

theorem subset (destination : Reg) (stack : Bool) (value flagsTerm : Term) (flags : Bool) (q : Nat) (notStack : q ≠ 33)
    (written : ActionDemand.writes ⟨destination,stack,value,if flags then some flagsTerm else none⟩ q) :
    q ∈ SPromote.Static.destination destination flags := by
  unfold ActionDemand.writes at written
  by_cases physical : destination.toNat < 31
  · cases flags <;> simp_all [SPromote.Static.destination,SPromote.Static.register,or_comm] <;> omega
  · cases flags <;> simp_all [SPromote.Static.destination,SPromote.Static.register,or_comm] <;> omega

theorem definitions (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (summary : SPromote.Static.Effects) (compiled : Scalar.compile instruction values = some action)
    (checked : SPromote.Static.effects instruction = some summary) (q : Nat) (notStack : q ≠ 33)
    (written : ActionDemand.writes action q) : q ∈ summary.definitions := by
  cases instruction <;> simp only [Scalar.compile] at compiled
  all_goals first | contradiction | skip
  all_goals cases compiled
  all_goals simp only [SPromote.Static.effects,Bind.bind,Option.bind,Pure.pure] at checked
  all_goals rw [←Option.some.inj checked]
  all_goals simp only [SPromote.SummarySound.mem_normalize_definitions]
  all_goals first
    | exact subset _ _ _ _ _ q notStack written
    | (change ActionDemand.writes ⟨_,_,_,if false then some Expressions.zero else none⟩ q at written
       exact subset _ _ _ _ false q notStack written)

theorem destination_writes (destination : Reg) (stack : Bool) (value flagsTerm : Term) (flags : Bool) (q : Nat)
    (member : q ∈ SPromote.Static.destination destination flags) :
    ActionDemand.writes ⟨destination,stack,value,if flags then some flagsTerm else none⟩ q := by
  unfold ActionDemand.writes
  by_cases physical : destination.toNat < 31
  · cases flags <;> simp_all [SPromote.Static.destination,SPromote.Static.register,or_comm] <;> omega
  · cases flags <;> simp_all [SPromote.Static.destination,SPromote.Static.register,or_comm] <;> omega

theorem complete (instruction : Instr) (values : Nat → Term) (action : Scalar.Action)
    (summary : SPromote.Static.Effects) (compiled : Scalar.compile instruction values = some action)
    (checked : SPromote.Static.effects instruction = some summary) (q : Nat) (member : q ∈ summary.definitions) :
    ActionDemand.writes action q := by
  cases instruction <;> simp only [Scalar.compile] at compiled
  all_goals first | contradiction | skip
  all_goals cases compiled
  all_goals simp only [SPromote.Static.effects,Bind.bind,Option.bind,Pure.pure] at checked
  all_goals rw [←Option.some.inj checked] at member
  all_goals simp only [SPromote.SummarySound.mem_normalize_definitions] at member
  all_goals first
    | exact destination_writes _ _ _ _ _ q member
    | (change ActionDemand.writes ⟨_,_,_,if false then some Expressions.zero else none⟩ q
       exact destination_writes _ _ _ _ false q member)

#print axioms definitions
end SClean.WriteDefinitions
