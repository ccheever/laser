import Layout.Checker

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] prove control rewrites on the pinned executable semantics.
namespace Layout
open Validator Arm64

/-- AL/NV (14/15) are both true in the pinned model and cannot be complemented.
The structural checker excludes them explicitly. -/
theorem condition_complement (f : Flags) (c : BitVec 4) (valid : c.toNat < 14) :
    condition f (c ^^^ 1) = !(condition f c) := by
  have finite : ∀ (n z carry v : Bool) (k : Fin 14),
      condition ⟨n,z,carry,v⟩ (BitVec.ofNat 4 k.val ^^^ 1) =
        !(condition ⟨n,z,carry,v⟩ (BitVec.ofNat 4 k.val)) := by decide
  simpa using finite f.n f.z f.c f.v ⟨c.toNat,valid⟩

theorem complemented_branch (s : Arm64.State) (c : BitVec 4) (off : BitVec 64)
    (valid : c.toNat < 14) :
    exec (.branchCond (c ^^^ 1) off) s =
      {s with pc := if condition s.flags c then s.pc+4 else s.pc+off} := by
  simp only [exec, condition_complement s.flags c valid]
  cases condition s.flags c <;> rfl

theorem complemented_compare (s : Arm64.State) (w : Width) (nz : Bool)
    (rt : Reg) (off : BitVec 64) :
    exec (.compareBranch w (!nz) rt off) s =
      {s with pc := if (s.read w rt != 0) == nz then s.pc+4 else s.pc+off} := by
  cases h : (s.read w rt != 0) <;> cases nz <;> simp only [exec, h] <;> rfl

theorem complemented_test (s : Arm64.State) (nz : Bool) (rt : Reg)
    (bit : Nat) (off : BitVec 64) :
    exec (.testBranch (!nz) rt bit off) s =
      {s with pc := if (s.readX rt).getLsbD bit == nz then s.pc+4 else s.pc+off} := by
  cases h : (s.readX rt).getLsbD bit <;> cases nz <;> simp [exec, h]

/-- Equality of the whole remaining state retains NZCV, registers and memory. -/
theorem unconditional_jump (s : Arm64.State) (off : BitVec 64) :
    exec (.branch false off) s = {s with pc := s.pc+off} := rfl

theorem call_link (s : Arm64.State) (off : BitVec 64) :
    exec (.branch true off) s = {s.writeX 30 (s.pc+4) with pc := s.pc+off} := rfl

theorem step_of_decode (s : Arm64.State) (i : Instr)
    (h : decode (s.mem.readLE s.pc 4) = some i) :
    Arm64.step s = some (exec i s) := by simp [Arm64.step, h]

end Layout
