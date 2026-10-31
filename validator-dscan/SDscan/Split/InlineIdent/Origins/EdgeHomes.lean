import SDscan.Split.InlineIdent.Origins.Edge
import SDscan.Split.InlineIdent.Origins.HomeView

/-! [inferred] Branch refinements change only register and flag-derived facts.
-- @ref LLP 0002.003#34-producers — retain memory facts along a proved actual edge.
-/
namespace SDscan.Split.InlineIdent
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 10000
set_option maxHeartbeats 1000000
set_option Elab.async false

theorem origin_set_operand_homes (facts : OriginState) (operand : OriginOperand) (value : OriginFact) :
    (originSetOperand facts operand value).homes = facts.homes := by cases operand <;> rfl

theorem origin_refine_le_homes (facts : OriginState) (left right : Option OriginOperand)
    (leftFact rightFact : OriginFact) (strict : Bool) :
    (originRefineLe facts left right leftFact rightFact strict).homes = facts.homes := by
  cases left <;> cases right <;> simp only [originRefineLe,origin_set_operand_homes]

theorem origin_condition_homes (cond : BitVec 4) (taken : Bool) (facts : OriginState) :
    (originCondition cond taken facts).homes = facts.homes := by
  unfold originCondition
  split
  · dsimp only
    repeat' (first | exact origin_refine_le_homes .. | rfl | split)
  · rfl

theorem origin_edge_homes (instruction : Instr) (taken : Bool) (facts : OriginState) :
    (originEdge instruction taken facts).homes = facts.homes := by
  unfold originEdge
  split
  · repeat' (first | (simp only [origin_set_operand_homes,origin_condition_homes]; done) | split)
  · repeat' (first | (simp only [origin_set_operand_homes,origin_condition_homes]; done) | split)
  · rfl

theorem origin_cond_edge_holds (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (cond : BitVec 4) (offset : Addr) (taken : Bool)
    (condition : Arm64.condition s.machine.flags cond = taken) :
    (originEdge (.branchCond cond offset) taken facts).Holds a host s := by
  apply origin_holds_of_core a host _ s
    (origin_cond_edge_core a host facts s.machine (origin_core_of_holds a host facts s holds) cond offset taken condition)
  intro home information member
  rw [origin_edge_homes] at member
  exact holds.2.2.1 home information member

theorem origin_compare_edge_holds (a : EntryInput) (host : Addr) (facts : OriginState) (s : FragmentV1Machine.State)
    (holds : facts.Holds a host s) (nonzero : Bool) (r : Reg) (offset : Addr) (taken : Bool)
    (condition : ((s.machine.readX r != 0) == nonzero) = taken) :
    (originEdge (.compareBranch .x64 nonzero r offset) taken facts).Holds a host s := by
  apply origin_holds_of_core a host _ s
    (origin_compare_edge_core a host facts s.machine (origin_core_of_holds a host facts s holds) nonzero r offset taken condition)
  intro home information member
  rw [origin_edge_homes] at member
  exact holds.2.2.1 home information member

#print axioms origin_compare_edge_holds
end SDscan.Split.InlineIdent
