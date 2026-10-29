import SShape.Split.Safety.ControlAlgebra

-- @ref LLP 0002.003#33-the-proved-boundary-and-the-timed-boundary — separate unchanged control operands from relocated code-pointer payloads.
namespace SShape.Split.Safety
open Validator Showcase.FragmentV1 Lower.FragmentV1 FragmentV1Machine Arm64
set_option maxRecDepth 1000000
set_option maxHeartbeats 1000000
set_option backward.isDefEq.respectTransparency false
attribute [local irreducible] Local.data Certificate.proposal STune.bundle bundle

def controlOnly : Instr → Bool
  | .branch .. | .branchCond .. | .compareBranch .. | .testBranch .. | .branchReg .. => true
  | _ => false

theorem control_carry (i j q : Nat) (bound : i < 4419) (next : j ∈ Local.next i)
    (control : controlOnly (Certificate.source i) = true) (member : q ∈ Local.live j) : q ∈ Local.live i := by
  rcases (Local.edge i j bound next).2 q member with writes | carried
  · have ordinary := (Local.live_valid j q (Local.edge i j bound next).1 member).2
    generalize actual : Certificate.source i = instruction at control writes
    cases instruction <;> simp only [controlOnly] at control <;> first | contradiction | skip
    all_goals
      simp only [Local.defs,STune.Checker.effects,SPromote.Static.effects,SPromote.Static.normalize,
        SPromote.Static.ordered,SPromote.Static.Effects.definitions] at writes
      first
      | (split at writes <;> simp_all)
      | simp_all
  · exact carried

theorem control_values (run : Run) (i j : Nat) (source target : FragmentV1Machine.State)
    (bound : i < 4419) (next : j ∈ Local.next i) (related : Related run i source target)
    (control : controlOnly (Certificate.source i) = true) :
    EqualLive (Local.live j) (Arm64.exec (Certificate.source i) source.machine)
      (Arm64.exec (Checker.relocated i) target.machine) := by
  have carried := equal_restrict (Local.live i) (Local.live j) source.machine target.machine related.values
    (fun q member => control_carry i j q bound next control member)
  generalize actual : Certificate.source i = instruction at control ⊢
  unfold Checker.relocated
  rw [actual]
  cases instruction <;> simp only [controlOnly] at control <;> first | contradiction | skip
  case branch link off =>
    cases link with
    | false => exact carried
    | true =>
      constructor
      · intro q member
        have ordinary := (Local.live_valid j q.val (Local.edge i j bound next).1 member).2
        change (source.machine.writeX 30 (source.machine.pc+4)).x q = (target.machine.writeX 30 (target.machine.pc+4)).x q
        rw [SPromote.SummarySound.register_write_frame _ 30 _ false q ordinary,
          SPromote.SummarySound.register_write_frame _ 30 _ false q ordinary]
        exact carried.1 q member
      · exact carried.2
  all_goals exact carried

theorem control_register_live (i : Nat) (bound : i < 4419) (register : Reg)
    (ordinary : register.toNat < 30)
    (actual : (∃ width nz off, Certificate.source i = .compareBranch width nz register off) ∨
      ∃ nz bit off, Certificate.source i = .testBranch nz register bit off) :
    ∀ q ∈ SPromote.Static.register register, q ∈ Local.live i := by
  intro q member
  have value : q = register.toNat := by
    simpa only [SPromote.Static.register,show register.toNat < 31 by omega,↓reduceIte,List.mem_singleton] using member
  subst q
  apply Local.uses_live i register.toNat bound
  rcases actual with ⟨width,nz,off,actual⟩ | ⟨nz,bit,off,actual⟩
  all_goals
    rw [actual]
    simp [Local.uses,STune.Checker.effects,SPromote.Static.effects,SPromote.Static.normalize,
      SPromote.Static.ordered,SPromote.Static.insert,SPromote.Static.register,
      show register.toNat < 31 by omega,show register.toNat ≠ 30 by omega,show register.toNat < 34 by omega]

end SShape.Split.Safety
