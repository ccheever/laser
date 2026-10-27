import Layout.Control
import Layout.Simulation

-- @ref LLP 0002.003#31-the-theorem-and-its-trusted-base — [inferred] inserted control steps preserve ghosts and the entry snapshot as well as NZCV.
namespace Layout.Paths
open Validator Arm64
abbrev MState := Showcase.FragmentV1.FragmentV1Machine.State
open Showcase.FragmentV1

theorem ghost_step (s : MState) (i : Instr)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some i)
    (noStores : Conformance.stores i s.machine = []) :
    FragmentV1Machine.step s = some {s with machine := exec i s.machine} := by
  simp [FragmentV1Machine.step,Arm64.step,decoded,FragmentV1Machine.written,noStores]

theorem deleted_jump (s : MState) (off : BitVec 64)
    (decoded : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branch false off)) :
    FragmentV1Machine.run 1 s = some {s with machine := {s.machine with pc := s.machine.pc+off}} := by
  simp only [FragmentV1Machine.run]
  rw [ghost_step s (.branch false off) decoded rfl]
  rfl

/-- New fallthrough executes the inserted B; the complete state expression
shows that initialized-byte ghosts, entry snapshot and NZCV all survive. -/
theorem inserted_fallthrough (s : MState) (c : BitVec 4) (off jump : BitVec 64)
    (first : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branchCond c off))
    (untaken : condition s.machine.flags c = false)
    (second : decode (s.machine.mem.readLE (s.machine.pc+4) 4) = some (.branch false jump)) :
    FragmentV1Machine.run 2 s = some {s with machine := {s.machine with pc := s.machine.pc+4+jump}} := by
  let middle : MState := {s with machine := {s.machine with pc := s.machine.pc+4}}
  have hfirst : FragmentV1Machine.step s = some middle := by
    rw [ghost_step s (.branchCond c off) first rfl]
    simp [exec,untaken,middle]
  have hsecond : FragmentV1Machine.step middle =
      some {s with machine := {s.machine with pc := s.machine.pc+4+jump}} := by
    rw [ghost_step middle (.branch false jump) second rfl]
    rfl
  simp [FragmentV1Machine.run,hfirst,hsecond]

/-- The taken arm skips the inserted B, so its new execution costs one step. -/
theorem inserted_taken (s : MState) (c : BitVec 4) (off : BitVec 64)
    (first : decode (s.machine.mem.readLE s.machine.pc 4) = some (.branchCond c off))
    (taken : condition s.machine.flags c = true) :
    FragmentV1Machine.run 1 s = some {s with machine := {s.machine with pc := s.machine.pc+off}} := by
  simp only [FragmentV1Machine.run]
  rw [ghost_step s (.branchCond c off) first rfl]
  simp [exec,taken]

/-- The original fallthrough and taken destinations are swapped after
complementing. A caller supplies its actual PC relation, independent of flags. -/
theorem complemented_targets (rel : Addr → Addr → Prop) (s t : Arm64.State)
    (c : BitVec 4) (off off' : BitVec 64) (valid : c.toNat < 14)
    (flags : s.flags = t.flags)
    (taken : rel (s.pc+off) (t.pc+4))
    (untaken : rel (s.pc+4) (t.pc+off')) :
    rel (exec (.branchCond c off) s).pc (exec (.branchCond (c ^^^ 1) off') t).pc := by
  rw [complemented_branch t c off' valid]
  simp only [exec,← flags]
  cases h : condition s.flags c
  · simpa [h] using untaken
  · simpa [h] using taken

end Layout.Paths
