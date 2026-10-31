import SDscan.Split.Line.Scan

/-! [inferred] Actual local PC traces distinguish the hit branch from the
zero-mask backedge; none of the prefix's zero holes is a visit.
-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — instruction coverage follows the evolving PC.
-/
namespace SDscan.Split.Line
open Validator Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
set_option Elab.async false

def Follows (base : Addr) : List Nat → Arm64.State → Prop
  | [],_ => True
  | offset::rest,state => state.pc = base+BitVec.ofNat 64 (4*offset) ∧
    Follows base rest (exec (instruction offset) state)

theorem follows_append (base : Addr) (left right : List Nat) (state : Arm64.State) :
    Follows base (left++right) state ↔ Follows base left state ∧
      Follows base right (calculate (left.map instruction) state) := by
  induction left generalizing state with
  | nil => simp [Follows,calculate]
  | cons first rest ih => simp only [List.cons_append,Follows,List.map_cons,calculate,ih,and_assoc]

def gatherVisits : List Nat := [2,3,4,5,6]
def missVisits : List Nat := gatherVisits ++ [7,8,9]
def hitVisits : List Nat := gatherVisits ++ [7,10,11,12,13,14,15]

theorem gather_visit_code : gatherVisits.map instruction = gather := rfl
theorem miss_visit_code : missVisits.map instruction = miss := rfl
theorem hit_visit_code : hitVisits.map instruction = hit := rfl

theorem gather_follows (base : Addr) (state : Arm64.State) (pc : state.pc = base+8) :
    Follows base gatherVisits state := by
  simp +decide [gatherVisits,Follows,instruction,gapCode,pc,BitVec.add_assoc]

theorem miss_follows (base : Addr) (state : Arm64.State) (pc : state.pc = base+8)
    (constant : state.v 1 = Showcase.splat 10) (empty : mask state.mem (address state) = 0) :
    Follows base missVisits state := by
  rw [missVisits,follows_append,gather_visit_code]
  refine ⟨gather_follows base state pc,?_⟩
  rw [gather_result state constant]
  simp only [address] at empty
  simp +decide [Follows,instruction,gapCode,gathered,address,pc,empty,
    Arm64.State.read,Arm64.State.readX,Arm64.State.writeX,Arm64.Width.bits,BitVec.add_assoc]

theorem hit_follows (base : Addr) (state : Arm64.State) (pc : state.pc = base+8)
    (constant : state.v 1 = Showcase.splat 10) (nonzero : mask state.mem (address state) ≠ 0) :
    Follows base hitVisits state := by
  rw [hitVisits,follows_append,gather_visit_code]
  refine ⟨gather_follows base state pc,?_⟩
  rw [gather_result state constant]
  simp only [address] at nonzero
  simp +decide [Follows,instruction,gapCode,gathered,address,pc,nonzero,
    Arm64.State.read,Arm64.State.readX,Arm64.State.writeX,Arm64.Width.bits,BitVec.add_assoc]
  constructor
  · exact nonzero
  · repeat' split
    all_goals bv_omega

def loopVisits : Nat → List Nat
  | 0 => hitVisits
  | blocks+1 => missVisits ++ loopVisits blocks

theorem loop_visit_code (blocks : Nat) : (loopVisits blocks).map instruction = loopCode blocks := by
  induction blocks with
  | zero => rfl
  | succ blocks ih => simp only [loopVisits,List.map_append,miss_visit_code,ih,loopCode]

theorem loop_visits_bound (blocks : Nat) : ∀ offset ∈ loopVisits blocks, offset < 16 := by
  induction blocks with
  | zero => intro offset member; simp [loopVisits,hitVisits,gatherVisits] at member; omega
  | succ blocks ih =>
    intro offset member
    rcases List.mem_append.mp member with first | rest
    · simp [missVisits,gatherVisits] at first; omega
    · exact ih offset rest

#print axioms hit_follows
end SDscan.Split.Line
